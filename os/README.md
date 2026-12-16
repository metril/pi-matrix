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
  that cert (+ `board/rauc/release-cert.pem` if present). `--release` needs `--keys` or `RAUC_KEY`/`RAUC_CERT`,
  trusts only that cert, and fails unless that cert is byte-identical to the committed
  `board/rauc/release-cert.pem` (so a dev key can never ship as release). `scripts/gen-key.sh <dir> <cn>` makes a RSA 4096 key and cert (100 years).
- `--broken` makes `pi-matrix.service` run `/bin/false`, to test the A/B rollback.
- `PIM_MAKE_TARGETS="linux-configure"` builds only some Buildroot targets.
- App changes are picked up on every run (the `pi-matrix` package is cleaned first).

Pins: Buildroot 2025.02.20 (sha256 in `os/Dockerfile`), kernel `raspberrypi/linux` rpi-6.18.y at
the commit in `configs/pi_matrix_rpi4_defconfig`, U-Boot `rpi_arm64`.

The app's glibc comes from `app/Dockerfile` (Debian trixie, 2.41). The `pi-matrix` package fails the
build if `MAX_GLIBC` is newer than the image's glibc (2.41 in Buildroot 2025.02). If it ever is, build
the app on `debian:bookworm` instead (change the base in `app/Dockerfile`).

## Outputs (`os/output/images/`)

- `pi-matrix-rpi4-<version>.img.xz`: the card image (`<version>` is `git describe --tags --always --dirty`).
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

- `pi-matrix-update [url]` streams a bundle (default: latest GitHub release `pi-matrix-rpi4.raucb`)
  into the inactive slot and reboots.
- `rauc-post-install` writes `/var/lib/pi-matrix-os/update-pending` (the new slot's name).
- `rauc-mark-good.service` runs `mark-good` after boot: app and fan services active and `/api/v1/health`
  OK within 300 s; the first boot of a new slot also needs an uplink. Pass: `rauc status mark-good`.
  Fail on that first boot: `mark-bad` and reboot into the old slot (U-Boot tries also run out after 3 boots).

## Tests

```
bats --jobs "$(nproc)" os/tests     # needs bats and GNU parallel
shellcheck -x os/build.sh os/board/*.sh os/scripts/*.sh os/board/rootfs-overlay/usr/libexec/pi-matrix/* os/board/rootfs-overlay/usr/bin/pi-matrix-update os/tests/uboot-sim.bash os/board/uboot/boot.ush
```

## CI (`.github/workflows/os.yml`)

Runs on pushes to `main`, PRs, `v*` tags and manual dispatch, only when `os/**`, `app/**` or the
workflow change. Jobs: `os-test` (shellcheck, bats, `mkimage`, no private keys), `image` (full build,
uploads artifact `pi-matrix-rpi4`), `release` (tags only; uploads `pi-matrix-rpi4.img.xz` and
`pi-matrix-rpi4.raucb` to the GitHub release), and the `os` aggregator.

- `os` is path-filtered, so do not add it to required checks (it would never report on PRs that
  skip it). `ci.yml` is unaffected.
- A cold image build took about 1h45 locally; the job limit is 340 min. `os/dl` and `os/ccache` are
  cached (ccache capped at 2G) so later runs are much faster.
- Non-tag builds sign with a throwaway key; tags build `--release` with the repo secrets.

### Release setup (one-time, user step)

1. On an offline machine: `os/scripts/gen-key.sh <dir> pi-matrix-release`. Keep `key.pem` offline.
2. Add repo secrets `RAUC_KEY_PEM` (contents of `key.pem`) and `RAUC_CERT_PEM` (contents of `cert.pem`).
3. Commit only the cert, as `os/board/rauc/release-cert.pem`. Then push a `v*` tag.
