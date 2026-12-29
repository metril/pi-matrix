# pi-matrix OS

Buildroot (BR2_EXTERNAL) tree that builds the Raspberry Pi 4 appliance image: RT kernel,
U-Boot with A/B slots, EROFS root, and the prebuilt app.

## Build

```
(cd app && docker build --target out -o dist .)   # prebuilt app, panel and strip libs linked in
os/build.sh --app app/dist [--keys <dir>] [--release] [--broken]
```

- Needs Docker. The builder image runs as your uid. A clean build takes 30-60 min; `os/dl` and
  `os/ccache` make rebuilds much faster.
- `--keys <dir>` holds `key.pem` and `cert.pem` (RAUC signing). Without it a throwaway key and
  self-signed cert are created in `os/keys/dev` (git-ignored). Never commit keys. The image keyring is
  that cert (+ `board/rauc/release-cert.pem` if present). `--release` trusts only the committed `board/rauc/release-cert.pem` and signs with a throwaway key (the CI `sign` job re-signs with `rauc resign`); with `--keys` the cert must be byte-identical to it. `scripts/gen-key.sh <dir> <cn>` makes a RSA 4096 key and cert (100 years).
- `--broken` makes `pi-matrix.service` run `/bin/false`, to test the A/B rollback.
- `PIM_MAKE_TARGETS="linux-configure"` builds only some Buildroot targets.
- App changes are picked up on every run (the `pi-matrix` package is cleaned first).

Pins: Buildroot 2025.02.20 (sha256 in `os/Dockerfile`), kernel `raspberrypi/linux` rpi-6.18.y at
the commit in `configs/pi_matrix_rpi4_defconfig`, U-Boot `rpi_arm64`.

The app is built in `app/Dockerfile` (Debian trixie). The `pi-matrix` package fails the
build if `MAX_GLIBC` is newer than the image's glibc (2.41 in Buildroot 2025.02). If it ever is, build
the app on `debian:bookworm` instead (change the base in `app/Dockerfile`).

## Outputs (`os/output/images/`)

- `pi-matrix-rpi4-<version>.img.xz`: the card image (`<version>` is `os/VERSION`; `--release` builds, i.e. main in CI, use it as is, other builds get `-dev.<sha>[.dirty]`, a pre-release below it).
- `pi-matrix-rpi4.raucb`: signed verity update bundle (contains the EROFS root as `rootfs.img`; the kernel lives in the rootfs slot).

## Flash

```
xz -dc os/output/images/pi-matrix-rpi4-<version>.img.xz | sudo dd of=/dev/sdX bs=4M conv=fsync status=progress
```

Check the target device twice. Disk layout (GPT): `boot` vfat 64M, `rootfs-a`/`rootfs-b` 512M EROFS,
`bootstate` 8M raw U-Boot env, `data` ext4 256M.

## Boot flow

Pi firmware -> `u-boot.bin` -> `boot.scr` (`board/uboot/boot.ush`): reads `BOOT_ORDER`,
`BOOT_A_LEFT`, `BOOT_B_LEFT` from the `bootstate` partition, decrements the tries of the first slot
with tries left, loads `/boot/Image` from that slot's EROFS, and boots it with `root=PARTUUID=...`.
If no slot loads, both tries reset to 3 and the board resets.

## Updates (RAUC)

`board/rauc/system.conf` (slots `rootfs-a`/`rootfs-b`, U-Boot bootloader, verity bundles only). The
bootloader state is the `bootstate` partition, read by `fw_printenv`/`fw_setenv` through
`/etc/fw_env.config` (CRC32 + data, 0x4000 bytes, same blob as U-Boot's `env import/export -c`).

- `pi-matrix-update <bundle-url>` streams a bundle (the app passes `.../releases/download/vX.Y.Z/pi-matrix-rpi4-os-<OS version>.raucb`)
  into the inactive slot and reboots.
- `rauc-post-install` writes `/var/lib/pi-matrix-os/update-pending` (the new slot's name).
- `rauc-mark-good.service` runs `mark-good` after boot: app and fan services active and `/api/v1/health`
  OK within 300 s; the first boot of a new slot also needs an uplink. Pass: `rauc status mark-good`.
  Fail on that first boot: `mark-bad` and reboot into the old slot (U-Boot tries also run out after 3 boots).

## App updates

The app ships separately from the OS (no Buildroot build): the image carries a factory copy in
`/usr/local/bin`, and signed bundles from `vX.Y.Z` releases are installed under `/data/app`.

- Bundle `pi-matrix-app-aarch64.tar.gz`: `pi-matrix`, `pi-matrix-fans` and `manifest.json`
  `{"version", "min_os", "max_glibc"}`, plus a raw Ed25519 detached signature `*.tar.gz.sig`
  (`openssl pkeyutl -sign -rawin`). `min_os` comes from `app/MIN_OS`: raise it when an app needs a
  newer OS (units, glibc, `/etc` files). `max_glibc` is the highest glibc symbol the build needs.
- Install (in the app, `src/appbundle.rs`): download to `/data/app/.staging`, verify against
  `/etc/pi-matrix/app-signing.pub`, check `min_os` and `max_glibc`, unpack (only plain files, no path
  tricks), `previous` = old `current`, write `/data/app/pending`, repoint `current`, then restart fans and app.
  Without the public key app updates are off.
- `usr/libexec/pi-matrix/app-exec <bin>` is what the units run: `/data/app/current/<bin>` if executable, else `/usr/local/bin/<bin>`.
- Rollback: the app deletes `pending` after 15 s of serving. If it crashes five times in a minute,
  `pi-matrix-app-rollback.service` (OnFailure) runs `app-rollback`; a `pending` still there 120 s after start
  with `/health` failing is rolled back too. Rollback repoints `current` to `previous` (or removes it: factory build),
  records the bad version in `/data/app/failed` (not retried) and restarts the services.
- Signing key: `os/scripts/gen-app-key.sh key.pem` makes the Ed25519 pair and writes the public key to
  `board/rootfs-overlay/etc/pi-matrix/app-signing.pub`. Commit that file, store the private key as the
  repository secret `APP_SIGNING_KEY` (`gh secret set APP_SIGNING_KEY < key.pem`). `app.yml` fails on tags
  without the secret or if it does not match the committed public key. `os/build.sh` makes a throwaway
  key pair in `os/keys/dev` for dev builds without a committed public key (`--release` requires it).
- Legacy bridge: OS 0.1.x units fetch `releases/latest/download/pi-matrix-rpi4.raucb`, but OS releases are not
  marked `latest` (it is the newest app release), so they need the one manual `rauc install` below.
- `/usr/share/pi-matrix/app-version` (the Cargo version baked into the image) makes `app-exec` ignore a
  `/data/app/current` older than the image's own build.
- Two release streams: `vX.Y.Z` tags (`app.yml`) carry the app bundle, `os-vX.Y.Z` tags (`os.yml`) the OS (see
  OS release below). OS units from 0.1.x need one manual
  `rauc install https://github.com/metril/pi-matrix/releases/download/os-v0.3.0/pi-matrix-rpi4.raucb` first.

## Network

Ethernet and Wi-Fi stay connected together. The one with the lower default route metric carries
traffic; the other takes over when it is lost and hands back when it returns. System > Network and
time chooses the primary (Ethernet by default; metric 100 against 600).

The root helper writes the choice as a NetworkManager drop-in to
`/var/lib/pi-matrix-os/nm-primary.conf` and `/run/NetworkManager/conf.d/`, reloads NetworkManager
and runs `nmcli device modify` on the connected devices, so neither connection is taken down (IPv6
addresses are renewed for a few seconds). A failed change restores the previous one. At boot
`os-init` reads only the value from the persisted file and generates the drop-in; if it is
invalid it writes none. An OS rollback to a release before 0.7.6 ignores it (Ethernet first).

There is no internet check: NetworkManager's connectivity check is off (a stored setting that had it
on is rewritten at boot), and systemd-resolved has no public fallback DNS servers. The unit reaches
the internet only for internet NTP, fetching images, and updates.

Each connection has its own address; use `<hostname>.local`. There is no source routing: replies to
a client outside the unit's subnets leave by the primary, so from another subnet or VLAN only the
address of the connection in use is sure to work.

## Setup hotspot

With no uplink for 60 s the unit opens the `setup-ap` Wi-Fi; an uplink closes it. With a saved
Wi-Fi it is closed again after 10 min to retry, once no station is connected. Nothing polls:
`pi-matrix-setup-ap.service` evaluates once whenever `/run/pi-matrix-os/setup-ap.dirty` appears
(`pi-matrix-setup-ap.path`). The NetworkManager dispatcher, `pi-matrix-net-events@route` and
`@station` (`ip monitor`, `iw event`), a udev rule for a late `wlan0` and two one-shot timers
create it. `/run/pi-matrix-os/setup-ap.json` is `root:pi-matrix` 0640.

## Tests

```
bats --jobs "$(nproc)" os/tests     # needs bats and GNU parallel
shellcheck -x os/build.sh os/board/*.sh os/scripts/*.sh os/board/rootfs-overlay/usr/libexec/pi-matrix/* os/board/rootfs-overlay/usr/bin/pi-matrix-update os/tests/uboot-sim.bash os/board/uboot/boot.ush
```

## CI (`.github/workflows/os.yml`)

Runs on pushes to `main`, `os-v*` tags, PRs and manual dispatch, branches only when `os/**` or the
workflow change. Jobs: `os-test` (shellcheck, bats, `mkimage`, no private keys), `image` (full build on
main and manual dispatch, not on PRs: run the workflow by hand on a branch to get a -dev image before merging;
uploads artifact `pi-matrix-rpi4` with `SHA256SUMS`, 30 days on main, 3 elsewhere; main builds use `--release`: version = `os/VERSION`, release cert only, throwaway signature) and the `os` aggregator.
An `os-v*` tag push runs `os-test`, `gate`, `promote` and `sign` instead of `image` (see below).

## OS release (`.github/workflows/os.yml`, tag `os-vX.Y.Z`)

Bump `os/VERSION` (the `os-version` check in `ci.yml` fails a PR that changes `os/`, the helper sources or the build recipe (`os.yml`, `os-key.sh`, `os-paths.sh`)
without a bump), merge to main, wait for main's `os` run, then tag that commit `os-vX.Y.Z` (X.Y.Z = `os/VERSION`).
Jobs on the tag:

1. `gate`: the SHA is on main and every main check for it is green (waits for running ones).
2. `promote`: tag == `os-v<os/VERSION>` and main's successful `os.yml` push run for this exact SHA has a live
   `pi-matrix-rpi4` artifact (30 days; otherwise re-run that run on main and re-push the tag).
3. `sign` (environment `release`): checks `SHA256SUMS`, image name and bundle version, re-signs the bundle with the
   release key, and publishes `pi-matrix-rpi4.raucb` (the legacy asset name the helper allowlists) and
   `pi-matrix-rpi4-<version>.img.xz` as release `os-vX.Y.Z` with `--latest=false`.

The factory app inside the image may be older than the latest app release; the unit updates the app itself.
An app release is refused while `app/MIN_OS` is newer than the newest published `os-v*` release.

Units pick the OS from the newest published `os-v*` release (the updater reads up to 3 pages of 100 releases);
OS bundles attached to the v0.1.70 to v0.1.7x app releases (`pi-matrix-rpi4-os-<version>.raucb`) still count.

- `os` is path-filtered, so do not add it to required checks (it would never report on PRs that
  skip it). `ci.yml` is unaffected.
- A cold image build took about 1h45 locally; the job limit is 340 min. `os/dl` and `os/ccache` are
  cached (ccache capped at 2G) so later runs are much faster.
- CI builds sign with a throwaway key; `sign` re-signs a main build with the repo secrets.

### Release setup (one-time, user step)

1. On an offline machine: `os/scripts/gen-key.sh <dir> pi-matrix-release`. Keep `key.pem` offline.
2. Add repo secrets `RAUC_KEY_PEM` (contents of `key.pem`) and `RAUC_CERT_PEM` (contents of `cert.pem`).
3. Commit only the cert, as `os/board/rauc/release-cert.pem`. Then push a `v*` tag.
