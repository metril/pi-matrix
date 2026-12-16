#!/usr/bin/env bats

setup() {
  B=$BATS_TEST_DIRNAME/../board
  T=$BATS_TEST_TMPDIR/target
  mkdir -p "$T/etc"
  cp "$B/rootfs-overlay/etc/fstab" "$T/etc/fstab"
}

@test "fstab_guard_passes_when_mount_points_exist" {
  mkdir -p "$T/data" "$T/var"
  run "$B/check-fstab-mounts.sh" "$T"
  [ "$status" -eq 0 ]
}

@test "fstab_guard_fails_naming_missing_mount_point" {
  mkdir -p "$T/var"
  run "$B/check-fstab-mounts.sh" "$T"
  [ "$status" -eq 1 ]
  [[ $output == *"/data"* ]]
}

@test "fstab_guard_ignores_comments_and_non_absolute" {
  printf '# /nope x\nproc proc proc defaults 0 0\ntmpfs none swap sw 0 0\n' >"$T/etc/fstab"
  run "$B/check-fstab-mounts.sh" "$T"
  [ "$status" -eq 0 ]
}

@test "shipped_fstab_mount_points_are_created_by_post_build" {
  grep -q 'mkdir -p "\$target/data"' "$B/post-build.sh"
  grep -q 'check-fstab-mounts.sh' "$B/post-build.sh"
}

@test "e2fsck_conf_sets_broken_system_clock" {
  run grep -P '^\tbroken_system_clock = 1$' "$B/rootfs-overlay/etc/e2fsck.conf"
  [ "$status" -eq 0 ]
  grep -qx '\[options\]' "$B/rootfs-overlay/etc/e2fsck.conf"
}

mkdtb() { # $1 = compatible string list for the nodes
  {
    echo '/dts-v1/; / { soc {'
    for n in 7e201000 7e201400 7e201600 7e201800 7e201a00; do
      echo "serial@$n { compatible = $1; };"
    done
    echo '}; };'
  } >"$BATS_TEST_TMPDIR/t.dts"
  dtc -I dts -O dtb -o "$BATS_TEST_TMPDIR/t.dtb" "$BATS_TEST_TMPDIR/t.dts" 2>/dev/null
}

@test "dtb_guard_passes_with_fallback_compatible" {
  mkdtb '"arm,pl011-axi", "brcm,bcm2835-pl011", "arm,pl011", "arm,primecell"'
  run "$B/check-dtb-uart.sh" "$BATS_TEST_TMPDIR/t.dtb"
  [ "$status" -eq 0 ]
}

@test "dtb_guard_fails_without_fallback_compatible" {
  mkdtb '"arm,pl011-axi", "arm,pl011", "arm,primecell"'
  run "$B/check-dtb-uart.sh" "$BATS_TEST_TMPDIR/t.dtb"
  [ "$status" -eq 1 ]
  [[ $output == *"serial@7e201000"* ]]
}

@test "post_image_runs_dtb_guard" {
  grep -q 'check-dtb-uart.sh.*bcm2711-rpi-4-b.dtb' "$B/post-image.sh"
}

@test "rpi_firmware_hash_matches_dockerfile_commit" {
  c=$(sed -n 's/^ARG RPI_FIRMWARE_COMMIT=//p' "$BATS_TEST_DIRNAME/../Dockerfile")
  grep -q "rpi-firmware-$c.tar.gz" "$B/patches/rpi-firmware/rpi-firmware.hash"
}

@test "rauc_bundle_image_uses_extension_raw_slots_accept" {
  # RAUC 1.13 picks the image type from the file name; a raw slot rejects *.erofs.
  grep -qx 'filename=rootfs.img' "$B/rauc/manifest.raucm.in"
  grep -q 'type=raw' "$B/rauc/system.conf"
  grep -q '"$work/bundle/rootfs.img"' "$B/post-image.sh"
}
