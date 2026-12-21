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
- Legacy bridge: OS 0.1.x units fetch `releases/latest/download/pi-matrix-rpi4.raucb`, and `latest` is now an
  app release, so the `os-assets` job of `app.yml` also attaches the release's OS bundle as
  `pi-matrix-rpi4.raucb`. Remove this once no 0.1.x units remain.
- `/usr/share/pi-matrix/app-version` (the Cargo version baked into the image) makes `app-exec` ignore a
  `/data/app/current` older than the image's own build.
- One release stream: `vX.Y.Z` tags (`app.yml`) carry the app bundle and the OS assets (see Release below).
  HACS offers the newest release, so OS releases must not be separate. OS units from 0.1.x need one manual
  `rauc install https://github.com/metril/pi-matrix/releases/download/os-v0.3.0/pi-matrix-rpi4.raucb` first
  (legacy tag, still published).

## Tests

```
bats --jobs "$(nproc)" os/tests     # needs bats and GNU parallel
shellcheck -x os/build.sh os/board/*.sh os/scripts/*.sh os/board/rootfs-overlay/usr/libexec/pi-matrix/* os/board/rootfs-overlay/usr/bin/pi-matrix-update os/tests/uboot-sim.bash os/board/uboot/boot.ush
```

## CI (`.github/workflows/os.yml`)

Runs on pushes to `main`, PRs and manual dispatch, only when `os/**` or the
workflow change. Jobs: `os-test` (shellcheck, bats, `mkimage`, no private keys), `image` (full build on
main and PRs; uploads artifact `pi-matrix-rpi4` with `SHA256SUMS`, 30 days on main, 3 on PRs; main builds
use `--release`: version = `os/VERSION`, release cert only, throwaway signature) and the `os` aggregator.
There are no OS release tags.

## OS release (`.github/workflows/app.yml`, job `os-assets`)

Bump `os/VERSION` (the `os-version` check in `ci.yml` fails a PR that changes `os/`, the helper sources or the build recipe (`os.yml`, `os-key.sh`, `os-paths.sh`)
without a bump), merge to main, wait for main's `os` run, then tag `vX.Y.Z` (the app release). `gate` waits for
every main check at the tag SHA. The OS key is `.github/scripts/os-key.sh`: sha256 over the git tree of `os/` and
the helper sources and recipe files listed in `.github/scripts/os-paths.sh` (also in the path filter of `os.yml`).
`os-assets` (environment `release`, `.github/scripts/os-find.sh`):

1. Reads `os/VERSION` and the OS key at the tag SHA.
2. Looks for main's `os.yml` run with the same key. A queued or running one is waited for (up to 120 min, every
   2 min). A successful one with a live artifact (30 days) is checked (`SHA256SUMS`, image name, bundle manifest
   version) and the bundle is re-signed with the release key.
3. Otherwise reuses the assets of an earlier published `v*` release that has `pi-matrix-rpi4-os-<version>.raucb` and
   an `os.json` whose `tree` equals the key (older releases have none, so never match); checked against its
   `os.json` and the release cert.
4. Otherwise fails: run `os.yml` on main (workflow_dispatch), then re-run the release.
5. Attaches `pi-matrix-rpi4-os-<version>.raucb`, `pi-matrix-rpi4-os-<version>.img.xz`, `os.json` and the
   legacy `pi-matrix-rpi4.raucb`, then publishes the release (it is a draft until then, created by `sign`).

The factory app inside the image may be older than the release; the unit updates the app itself.
Units on an OS older than 0.7.2 cannot install app-release bundles (old helper): install once by hand.

Units pick the OS from the newest release carrying a `pi-matrix-rpi4-os-<version>.raucb` asset
(legacy `os-v*` releases still count).

- `os` is path-filtered, so do not add it to required checks (it would never report on PRs that
  skip it). `ci.yml` is unaffected.
- A cold image build took about 1h45 locally; the job limit is 340 min. `os/dl` and `os/ccache` are
  cached (ccache capped at 2G) so later runs are much faster.
- CI builds sign with a throwaway key; `os-assets` re-signs a main build with the repo secrets.

### Release setup (one-time, user step)

1. On an offline machine: `os/scripts/gen-key.sh <dir> pi-matrix-release`. Keep `key.pem` offline.
2. Add repo secrets `RAUC_KEY_PEM` (contents of `key.pem`) and `RAUC_CERT_PEM` (contents of `cert.pem`).
3. Commit only the cert, as `os/board/rauc/release-cert.pem`. Then push a `v*` tag.
