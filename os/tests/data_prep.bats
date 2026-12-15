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
  [ "$status" -ne 0 ]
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
  prep
  [ "$status" -eq 0 ]
  grep -q '^sfdisk --relocate gpt-bak-std ' "$STUB_LOG"
  grep -q '^sfdisk --no-reread -N 5 ' "$STUB_LOG"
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
