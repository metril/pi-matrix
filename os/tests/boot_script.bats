#!/usr/bin/env bats

setup() {
  T=$BATS_TEST_DIRNAME
  export SIM_DIR=$BATS_TEST_TMPDIR/sim
  # shellcheck disable=SC1091
  source "$T/uboot-sim.bash"
  sim_init
}

boot() { run bash -c 'source "$1"; source "$2"' _ "$T/uboot-sim.bash" "$T/../board/uboot/boot.ush"; }
booti_args() { cat "$SIM_DIR/booti.log"; }

@test "bad_crc_uses_defaults" {
  sim_bad_blob
  boot
  [ "$status" -eq 0 ]
  [ "$(booti_args)" = "0x00080000 - 0x2eff8e00" ]
  [ "$(sim_saved BOOT_A_LEFT)" = 2 ]
  [ "$(sim_saved BOOT_B_LEFT)" = 3 ]
  [ "$(sim_saved BOOT_ORDER)" = "A B" ]
}

@test "missing_bootstate_partition_still_boots" {
  SIM_NO_BOOTSTATE=1 boot
  [ "$(booti_args)" = "0x00080000 - 0x2eff8e00" ]
  [ ! -s "$SIM_DIR/export.log" ]
}

@test "order_b_a_boots_b" {
  sim_blob 'BOOT_ORDER=B A' BOOT_A_LEFT=3 BOOT_B_LEFT=3
  boot
  [ -s "$SIM_DIR/booti.log" ]
  [ "$(sim_saved BOOT_B_LEFT)" = 2 ]
  [ "$(sim_saved BOOT_A_LEFT)" = 3 ]
  [ "$(head -n1 "$SIM_DIR/load.log")" = "3 /boot/Image" ]
}

@test "zero_tries_skips_slot" {
  sim_blob 'BOOT_ORDER=A B' BOOT_A_LEFT=0 BOOT_B_LEFT=3
  boot
  [ -s "$SIM_DIR/booti.log" ]
  run grep -q '^2 ' "$SIM_DIR/load.log"
  [ "$status" -ne 0 ]
  [ "$(sim_saved BOOT_A_LEFT)" = 0 ]
  [ "$(sim_saved BOOT_B_LEFT)" = 2 ]
}

@test "empty_slot_skipped" {
  sim_blob 'BOOT_ORDER=A B' BOOT_A_LEFT=0 BOOT_B_LEFT=3
  export SIM_LOADABLE="2"
  boot
  [ ! -s "$SIM_DIR/booti.log" ]
  [ -s "$SIM_DIR/reset.log" ]
  [ "$(sim_saved BOOT_A_LEFT)" = 3 ]
  [ "$(sim_saved BOOT_B_LEFT)" = 3 ]
}

@test "only_ab_variables_are_saved" {
  boot
  [ "$(cat "$SIM_DIR/export.log")" = "BOOT_ORDER BOOT_A_LEFT BOOT_B_LEFT" ]
  [ "$(grep -c . "$SIM_DIR/bootstate")" -eq 4 ]
  [ ! -e "$SIM_DIR/error.log" ]
}

@test "bootargs_have_slot_partuuid_and_machine_id" {
  sim_blob 'BOOT_ORDER=B A' BOOT_A_LEFT=3 BOOT_B_LEFT=3
  run bash -c 'source "$1"; booti() { echo "$bootargs" >"$SIM_DIR/bootargs"; exit 0; }; source "$2"' _ \
    "$T/uboot-sim.bash" "$T/../board/uboot/boot.ush"
  args=$(cat "$SIM_DIR/bootargs")
  [[ "$args" == "console=tty1 quiet "* ]]
  [[ "$args" == *" root=PARTUUID=11111111-2222-3333-4444-555555555503 rootfstype=erofs ro rootwait "* ]]
  [[ "$args" == *" rauc.slot=B "* ]]
  [[ "$args" == *" systemd.machine_id=000000000000000010000000abcd1234" ]]
}

@test "env_import_only_takes_ab_variables" {
  sim_blob 'BOOT_ORDER=A B' BOOT_A_LEFT=3 BOOT_B_LEFT=3 kernel_addr_r=0xdead
  boot
  [ "$(booti_args)" = "0x00080000 - 0x2eff8e00" ]
}

@test "booti_failure_resets" {
  SIM_BOOTI_FAIL=1 boot
  [ -s "$SIM_DIR/booti.log" ]
  [ -s "$SIM_DIR/reset.log" ]
  [ "$(sim_saved BOOT_A_LEFT)" = 2 ]
}

@test "torn_copy1_falls_back_to_copy2" {
  sim_blob 'BOOT_ORDER=B A' BOOT_A_LEFT=3 BOOT_B_LEFT=2
  sim_tear 1
  boot
  [ "$(head -n1 "$SIM_DIR/load.log")" = "3 /boot/Image" ]
  [ "$(sim_saved BOOT_B_LEFT)" = 1 ]
  [ "$(sim_saved BOOT_ORDER)" = "B A" ]
}

@test "torn_copy2_is_ignored_and_rewritten" {
  sim_blob 'BOOT_ORDER=B A' BOOT_A_LEFT=3 BOOT_B_LEFT=3
  sim_tear 2
  boot
  [ "$(sim_saved BOOT_B_LEFT)" = 2 ]
  [ "$(sed -n 's/^BOOT_B_LEFT=//p' "$SIM_DIR/bootstate2")" = 2 ]
}

@test "both_copies_written_every_boot" {
  boot
  [ "$(sim_saved BOOT_A_LEFT)" = 2 ]
  cmp "$SIM_DIR/bootstate" "$SIM_DIR/bootstate2"
  [ ! -s "$SIM_DIR/error.log" ]
}

@test "boot_device_comes_from_devnum" {
  export devnum=1
  boot
  [ "$(booti_args)" = "0x00080000 - 0x2eff8e00" ]
  grep -q '^2 /boot/Image' "$SIM_DIR/load.log"
}
