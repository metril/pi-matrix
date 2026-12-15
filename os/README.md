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
  self-signed cert are created in `os/keys/dev` (git-ignored). Never commit keys.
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
- `.raucb` update bundle: not produced yet (stubbed in `board/post-image.sh`).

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

## Tests

```
bats --jobs "$(nproc)" os/tests     # needs bats and GNU parallel
shellcheck -x os/build.sh os/board/*.sh os/tests/uboot-sim.bash os/board/uboot/boot.ush
```
