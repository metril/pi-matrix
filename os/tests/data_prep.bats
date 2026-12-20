#!/usr/bin/env bats

# Fake system under PIM_ROOT: by-partlabel links, sysfs sector counts, stubbed commands.
setup() {
  T=$BATS_TEST_DIRNAME
  export PIM_ROOT=$BATS_TEST_TMPDIR/root STUB_LOG=$BATS_TEST_TMPDIR/log
  export PATH=$T/stubs:$PATH
  : >"$STUB_LOG"
  mkdir -p "$PIM_ROOT/dev/disk/by-partlabel" "$PIM_ROOT/run/pi-matrix-os/boot" \
    "$PIM_ROOT/sys/block/mmcblk0/mmcblk0p5" "$PIM_ROOT/sys/class/block" "$PIM_ROOT/var/lib/x"
  touch "$PIM_ROOT/dev/mmcblk0p5"
  ln -s ../../mmcblk0p5 "$PIM_ROOT/dev/disk/by-partlabel/data"
  ln -s ../../mmcblk0p5 "$PIM_ROOT/dev/disk/by-partlabel/boot"
  ln -s ../../block/mmcblk0/mmcblk0p5 "$PIM_ROOT/sys/class/block/mmcblk0p5"
  mkdir -p "$PIM_ROOT/sys/block/mmcblk0/mmcblk0p2" "$PIM_ROOT/sys/dev/block"
  touch "$PIM_ROOT/dev/mmcblk0p2"
  ln -s ../../mmcblk0p2 "$PIM_ROOT/dev/disk/by-partlabel/root"
  ln -s ../../block/mmcblk0/mmcblk0p2 "$PIM_ROOT/sys/class/block/mmcblk0p2"
  ln -s ../../block/mmcblk0/mmcblk0p2 "$PIM_ROOT/sys/dev/block/179:2"
  export STUB_MOUNTPOINT_D=179:2
  echo 5 >"$PIM_ROOT/sys/block/mmcblk0/mmcblk0p5/partition"
  disk 9000 1000 8000   # disk, start, size sectors: data fills the disk
}

disk() { echo "$1" >"$PIM_ROOT/sys/block/mmcblk0/size"; echo "$2" >"$PIM_ROOT/sys/block/mmcblk0/mmcblk0p5/start"; echo "$3" >"$PIM_ROOT/sys/block/mmcblk0/mmcblk0p5/size"; }
prep() { run "$T/../board/rootfs-overlay/usr/libexec/pi-matrix/data-prep"; }
logged() { grep -c "^$1" "$STUB_LOG" || true; }

@test "factory_reset_formats_then_deletes_flag" {
  disk 9000 1000 8000
  touch "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset"
  prep
  [ "$status" -eq 0 ]
  [ ! -e "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset" ]
  grep -q "^mkfs.ext4 -F -L data " "$STUB_LOG"
  [ "$(grep -n '^mkfs.ext4' "$STUB_LOG" | cut -d: -f1)" -lt "$(grep -n '^sync' "$STUB_LOG" | cut -d: -f1)" ]
}

@test "failed_mkfs_keeps_flag" {
  touch "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset"
  STUB_FAIL=mkfs.ext4 prep
  [ "$status" -eq 0 ]
  [ -e "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset" ]
}

@test "no_flag_no_format" {
  prep
  [ "$status" -eq 0 ]
  [ "$(logged mkfs.ext4)" -eq 0 ]
  grep -q '^e2fsck -p ' "$STUB_LOG"
}

@test "grow_only_when_space_left" {
  prep
  [ "$(logged sfdisk)" -eq 0 ]
  [ "$(logged resize2fs)" -eq 0 ]
  disk 11048 1000 8000   # exactly 1 MiB left: no grow
  prep
  [ "$(logged sfdisk)" -eq 0 ]
  disk 20000 1000 8000
  printf 'Block count: 100\nBlock size: 4096\n' >"$BATS_TEST_TMPDIR/d"
  STUB_DUMPE2FS=$BATS_TEST_TMPDIR/d prep
  [ "$status" -eq 0 ]
  [ "$(logged 'sfdisk --relocate')" -eq 0 ]   # backup GPT already at the end
  grep -q '^sfdisk --no-reread --no-tell-kernel -N 5 ' "$STUB_LOG"
  grep -q '^partx -u ' "$STUB_LOG"
  grep -q '^e2fsck -fy ' "$STUB_LOG"
  grep -q '^resize2fs ' "$STUB_LOG"
}

@test "seed_only_when_missing" {
  seed() { run "$T/../board/rootfs-overlay/usr/libexec/pi-matrix/var-seed"; }
  mkdir -p "$PIM_ROOT/data"
  seed
  [ "$status" -eq 0 ]
  [ -d "$PIM_ROOT/data/var/lib/x" ]
  rmdir "$PIM_ROOT/data/var/lib/x"
  seed
  [ ! -d "$PIM_ROOT/data/var/lib/x" ]
}

@test "fs_grown_after_power_cut_between_sfdisk_and_resize" {
  # partition already fills the disk, filesystem is still small
  printf 'Block count: 100\nBlock size: 4096\n' >"$BATS_TEST_TMPDIR/d"
  STUB_DUMPE2FS=$BATS_TEST_TMPDIR/d prep
  [ "$status" -eq 0 ]
  [ "$(logged sfdisk)" -eq 0 ]
  grep -q '^resize2fs ' "$STUB_LOG"
  # filesystem already fills the partition: nothing to do
  : >"$STUB_LOG"
  printf 'Block count: 1000\nBlock size: 4096\n' >"$BATS_TEST_TMPDIR/d"
  STUB_DUMPE2FS=$BATS_TEST_TMPDIR/d prep
  [ "$(logged resize2fs)" -eq 0 ]
}

@test "e2fsck_rc4_retries_with_fy_and_never_fails" {
  STUB_E2FSCK_RC=4 prep
  [ "$status" -eq 0 ]
  grep -q '^e2fsck -p ' "$STUB_LOG"
  grep -q '^e2fsck -fy ' "$STUB_LOG"
}

@test "boot_mount_failure_skips_reset_without_failing" {
  touch "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset"
  STUB_FAIL=mount prep
  [ "$status" -eq 0 ]
  [ "$(logged mkfs.ext4)" -eq 0 ]
  [ -e "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset" ]
}

@test "boot_unmounted_after_flag_check" {
  prep
  grep -q '^umount ' "$STUB_LOG"
}

@test "foreign_disk_is_never_reset_or_grown" {
  mkdir -p "$PIM_ROOT/sys/block/sda/sda1"
  echo 20000 >"$PIM_ROOT/sys/block/sda/size"; echo 1 >"$PIM_ROOT/sys/block/sda/sda1/partition"
  echo 100 >"$PIM_ROOT/sys/block/sda/sda1/start"; echo 100 >"$PIM_ROOT/sys/block/sda/sda1/size"
  touch "$PIM_ROOT/dev/sda1"
  ln -s ../../block/sda/sda1 "$PIM_ROOT/sys/class/block/sda1"
  ln -sfn ../../sda1 "$PIM_ROOT/dev/disk/by-partlabel/data"
  touch "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset"
  prep
  [ "$status" -eq 0 ]
  [ "$(logged mkfs.ext4)" -eq 0 ]
  [ "$(logged sfdisk)" -eq 0 ]
  [ -e "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset" ]
}

@test "partition_number_from_sysfs" {
  echo 7 >"$PIM_ROOT/sys/block/mmcblk0/mmcblk0p5/partition"
  disk 20000 1000 8000
  prep
  grep -q '^sfdisk --no-reread --no-tell-kernel -N 7 ' "$STUB_LOG"
}

@test "clone_card_on_another_disk_is_never_reset" {
  # root runs from another disk (a clone shares PARTUUIDs); data/boot links resolve to mmcblk0
  mkdir -p "$PIM_ROOT/sys/block/sdb/sdb1"
  ln -s ../../block/sdb/sdb1 "$PIM_ROOT/sys/dev/block/8:17"
  export STUB_MOUNTPOINT_D=8:17
  touch "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset"
  prep
  [ "$status" -eq 0 ]
  [ "$(logged mkfs.ext4)" -eq 0 ]
  [ "$(logged sfdisk)" -eq 0 ]
  [ -e "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset" ]
}

@test "undeletable_flag_formats_once" {
  [ "$(id -u)" -ne 0 ] || skip "root ignores directory permissions"
  b=$PIM_ROOT/run/pi-matrix-os/boot
  touch "$b/factory-reset"; chmod 555 "$b"
  prep
  [ "$status" -eq 0 ]
  [ "$(logged mkfs.ext4)" -eq 1 ]
  [ -s "$PIM_ROOT/run/pi-matrix-os/data-tmp/.factory-reset-done" ]
  prep
  [ "$(logged mkfs.ext4)" -eq 1 ]
  chmod 755 "$b"
}

@test "unrepairable_fs_is_reformatted" {
  STUB_E2FSCK_RC=4 prep
  [ "$status" -eq 0 ]
  grep -q '^mkfs.ext4 -F -L data ' "$STUB_LOG"
}

@test "grow_never_tells_kernel_and_restarts_device_units" {
  disk 20000 1000 8000
  printf 'The backup GPT table is not on the end of the device.\n' >"$BATS_TEST_TMPDIR/v"
  printf 'Block count: 100\nBlock size: 4096\n' >"$BATS_TEST_TMPDIR/d"
  STUB_SFDISK_VERIFY=$BATS_TEST_TMPDIR/v STUB_DUMPE2FS=$BATS_TEST_TMPDIR/d prep
  [ "$status" -eq 0 ]
  grep -q '^sfdisk --no-reread --no-tell-kernel --relocate gpt-bak-std ' "$STUB_LOG"
  grep -q '^sfdisk --no-reread --no-tell-kernel -N 5 ' "$STUB_LOG"
  lineof() { grep -n -m1 -e "$1" "$STUB_LOG" | cut -d: -f1; }
  [ "$(lineof '^sfdisk .*--relocate')" -lt "$(lineof '^sfdisk .* -N 5 ')" ]
  [ "$(lineof '^sfdisk .* -N 5 ')" -lt "$(lineof '^sfdisk -V')" ]
  [ "$(lineof '^sfdisk -V')" -lt "$(lineof '^partx -u')" ]
  [ "$(lineof '^partx -u')" -lt "$(lineof '^udevadm settle')" ]
  [ "$(lineof '^udevadm settle')" -lt "$(lineof '^systemctl start')" ]
  [ "$(lineof '^systemctl start')" -lt "$(lineof '^resize2fs')" ]
  grep -F 'systemctl start dev-disk-by\x2dpartlabel-data.device' "$STUB_LOG"
}

@test "mbr_is_restored_if_sfdisk_rewrites_it" {
  disk 20000 1000 8000
  head -c 4096 /dev/zero >"$PIM_ROOT/dev/mmcblk0"; printf 'HYBRID' | dd of="$PIM_ROOT/dev/mmcblk0" conv=notrunc 2>/dev/null
  STUB_SFDISK_CLOBBER=1 prep
  [ "$status" -eq 0 ]
  [ "$(head -c6 "$PIM_ROOT/dev/mmcblk0")" = HYBRID ]
}

@test "mbr_untouched_when_sfdisk_leaves_it" {
  disk 20000 1000 8000
  head -c 4096 /dev/zero >"$PIM_ROOT/dev/mmcblk0"; printf 'HYBRID' | dd of="$PIM_ROOT/dev/mmcblk0" conv=notrunc 2>/dev/null
  prep
  [ "$(head -c6 "$PIM_ROOT/dev/mmcblk0")" = HYBRID ]
  ! grep -q 'MBR changed' <<<"$output"
}

@test "boot_mounted_ro_and_never_remounted_without_flag" {
  prep
  grep -q '^mount -o ro .* '"$PIM_ROOT"'/run/pi-matrix-os/boot' "$STUB_LOG"
  [ "$(logged 'mount -o rw')" -eq 0 ]
  [ "$(logged 'mount -o remount,rw')" -eq 0 ]
}

@test "boot_remounted_rw_only_for_factory_reset" {
  touch "$PIM_ROOT/run/pi-matrix-os/boot/factory-reset"
  prep
  grep -q '^mount -o remount,rw' "$STUB_LOG"
}
