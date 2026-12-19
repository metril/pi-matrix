#!/usr/bin/env bats

# Fake system under PIM_ROOT; rauc/systemctl/curl/ip/sleep are stubs that log to STUB_LOG.
# STUB_FAIL=curl makes the health check fail; STUB_IP4 file with a route gives an uplink.
setup() {
  T=$BATS_TEST_DIRNAME
  L=$T/../board/rootfs-overlay/usr/libexec/pi-matrix
  export PIM_ROOT=$BATS_TEST_TMPDIR/root STUB_LOG=$BATS_TEST_TMPDIR/log
  export PATH=$T/stubs:$PATH
  : >"$STUB_LOG"
  M=$PIM_ROOT/var/lib/pi-matrix-os/update-pending
  mkdir -p "$PIM_ROOT/proc" "${M%/*}"
  echo "console=tty1 root=PARTUUID=x ro rauc.slot=A quiet" >"$PIM_ROOT/proc/cmdline"
  echo "1000.00 2000.00" >"$PIM_ROOT/proc/uptime"
  echo "default via 192.0.2.1 dev eth0" >"$BATS_TEST_TMPDIR/route"
}

run_mg() { run "$L/mark-good"; }
logged() { grep -c "^$1" "$STUB_LOG" || true; }

@test "offline_without_marker_marks_good" {
  run_mg
  [ "$status" -eq 0 ]
  grep -q '^rauc status mark-good' "$STUB_LOG"
  [ "$(logged 'systemctl is-active')" -eq 1 ]
  grep -q '^curl .*http://127.0.0.1:8080/api/v1/health' "$STUB_LOG"
}

@test "pending_does_not_need_uplink" {
  echo A >"$M"   # no default route: the app being healthy is the gate
  run_mg
  [ "$status" -eq 0 ]
  grep -q '^rauc status mark-good' "$STUB_LOG"
  [ "$(logged 'rauc status mark-bad')" -eq 0 ]
  [ ! -e "$M" ]
}

@test "pending_fail_marks_bad_and_reboots" {
  echo A >"$M"
  STUB_FAIL=curl run_mg
  grep -q '^rauc status mark-bad booted' "$STUB_LOG"
  grep -q '^systemctl reboot' "$STUB_LOG"
  [ "$(logged 'rauc status mark-good')" -eq 0 ]
  [ "$(logged sleep)" -ge 2 ]
}

@test "non_pending_unhealthy_still_marks_good_never_reboots" {
  STUB_FAIL=curl run_mg
  [ "$status" -eq 0 ]
  [ "$(logged 'rauc status mark-good')" -eq 1 ]
  [ "$(logged 'rauc status mark-bad')" -eq 0 ]
  [ "$(logged 'systemctl reboot')" -eq 0 ]
}

@test "fans_service_state_is_not_checked" {
  run_mg
  ! grep -q 'pi-matrix-fans' "$STUB_LOG"
}

@test "marker_for_other_slot_removed" {
  echo B >"$M"
  run_mg
  [ ! -e "$M" ]
  grep -q '^rauc status mark-good' "$STUB_LOG"
}

@test "deadline_uses_uptime_not_wall_clock" {
  # wall clock frozen at 1 (as after an NTP step); the deadline must still fire from uptime
  printf '#!/bin/sh\necho 1\n' >"$BATS_TEST_TMPDIR/date"; chmod +x "$BATS_TEST_TMPDIR/date"
  echo A >"$M"
  STUB_FAIL=curl PATH=$BATS_TEST_TMPDIR:$PATH run_mg
  grep -q '^rauc status mark-bad booted' "$STUB_LOG"
}

@test "mark_good_failure_keeps_marker" {
  echo A >"$M"
  STUB_IP4=$BATS_TEST_TMPDIR/route STUB_FAIL=rauc run_mg
  [ "$status" -ne 0 ]
  [ -e "$M" ]
  [ "$(logged 'rauc status mark-good')" -eq 5 ]
  [ "$(logged 'systemctl reboot')" -eq 0 ]
}

@test "release_build_needs_committed_release_cert" {
  [ ! -e "$T/../board/rauc/release-cert.pem" ] || skip "release cert committed"
  mkdir -p "$BATS_TEST_TMPDIR/app/systemd" "$BATS_TEST_TMPDIR/k"
  for f in pi-matrix pi-matrix-fans MAX_GLIBC VERSION systemd/pi-matrix.service systemd/pi-matrix-fans.service; do touch "$BATS_TEST_TMPDIR/app/$f"; done
  echo x >"$BATS_TEST_TMPDIR/k/key.pem"; echo y >"$BATS_TEST_TMPDIR/k/cert.pem"
  run "$T/../build.sh" --app "$BATS_TEST_TMPDIR/app" --keys "$BATS_TEST_TMPDIR/k" --release
  [ "$status" -ne 0 ]
  [[ "$output" == *"release-cert.pem"* ]]
}

@test "post_install_writes_marker" {
  RAUC_TARGET_SLOTS="1" RAUC_SLOT_BOOTNAME_1=B run "$L/rauc-post-install"
  [ "$status" -eq 0 ]
  [ "$(cat "$M")" = B ]
}

@test "post_install_without_bootname_fails" {
  RAUC_TARGET_SLOTS="1" run "$L/rauc-post-install"
  [ "$status" -ne 0 ]
  [ ! -e "$M" ]
}

# fw_printenv/fw_setenv (what RAUC uses) must read and write the blob U-Boot's env import/export uses:
# crc32 + data, no flag byte, 0x4000 bytes in total.
@test "fw_env_blob_matches_uboot_format" {
  H=$T/../output/host/bin
  [ -x "$H/fw_printenv" ] && [ -x "$H/mkenvimage" ] || skip "host uboot-tools not built"
  printf 'BOOT_ORDER=A B\nBOOT_A_LEFT=3\nBOOT_B_LEFT=3\n' >"$BATS_TEST_TMPDIR/env.txt"
  "$H/mkenvimage" -s 0x4000 -o "$BATS_TEST_TMPDIR/blob" "$BATS_TEST_TMPDIR/env.txt"
  echo "$BATS_TEST_TMPDIR/blob 0x0000 0x4000" >"$BATS_TEST_TMPDIR/fw.cfg"
  [ "$("$H/fw_printenv" -c "$BATS_TEST_TMPDIR/fw.cfg" -n BOOT_ORDER)" = "A B" ]
  "$H/fw_setenv" -c "$BATS_TEST_TMPDIR/fw.cfg" BOOT_ORDER "B A"
  [ "$("$H/fw_printenv" -c "$BATS_TEST_TMPDIR/fw.cfg" -n BOOT_ORDER)" = "B A" ]
  [ "$(stat -c %s "$BATS_TEST_TMPDIR/blob")" -eq 16384 ]
  [ "$(head -c 24 "$BATS_TEST_TMPDIR/blob" | tail -c 20 | tr -d '\0')" != "" ]
  # same CRC32 as the data area, little endian, directly followed by the data
  exp=$(tail -c +5 "$BATS_TEST_TMPDIR/blob" | gzip -c | tail -c 8 | head -c 4 | od -An -tx1 | tr -d ' \n')
  [ "$(head -c 4 "$BATS_TEST_TMPDIR/blob" | od -An -tx1 | tr -d ' \n')" = "$exp" ]
}
