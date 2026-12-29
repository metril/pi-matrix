#!/usr/bin/env bats
bats_require_minimum_version 1.5.0

setup() {
  T=$BATS_TEST_DIRNAME
  export PIM_ROOT=$BATS_TEST_TMPDIR/root STUB_LOG=$BATS_TEST_TMPDIR/log
  export PATH=$T/stubs:$PATH
  : >"$STUB_LOG"
  mkdir -p "$PIM_ROOT/proc/device-tree" "$PIM_ROOT/var/lib/pi-matrix-os"
  printf '10000000ABCDEF12\0' >"$PIM_ROOT/proc/device-tree/serial-number"
  LIB=$T/../board/rootfs-overlay/usr/libexec/pi-matrix
}

init() { run "$LIB/os-init"; }

@test "hostname_default_from_serial" {
  init
  [ "$status" -eq 0 ]
  grep -qx 'hostname pi-matrix-ef12' "$STUB_LOG"
  [ -d "$PIM_ROOT/var/lib/pi-matrix-os/ssh" ]
}

@test "hostname_from_file" {
  echo wall >"$PIM_ROOT/var/lib/pi-matrix-os/hostname"
  init
  grep -qx 'hostname wall' "$STUB_LOG"
}

@test "country_applied" {
  init
  run ! grep -q '^iw' "$STUB_LOG"
  echo DE >"$PIM_ROOT/var/lib/pi-matrix-os/country"
  init
  grep -qx 'iw reg set DE' "$STUB_LOG"
  [ "$(cat "$PIM_ROOT/run/modprobe.d/pi-matrix-regdom.conf")" = 'options cfg80211 ieee80211_regdom=DE' ]
}

up() { bash -c '. "$1"; has_uplink' _ "$LIB/lib.sh"; }

@test "has_uplink_true_and_false" {
  run up
  [ "$status" -ne 0 ]
  echo 'default via 192.0.2.1 dev eth0 proto dhcp' >"$BATS_TEST_TMPDIR/v4"
  STUB_IP4=$BATS_TEST_TMPDIR/v4 run up
  [ "$status" -eq 0 ]
  echo 'default via fe80::1 dev eth0 proto ra' >"$BATS_TEST_TMPDIR/v6"
  STUB_IP6=$BATS_TEST_TMPDIR/v6 run up
  [ "$status" -eq 0 ]
}

@test "has_uplink_ignores_setup_ap" {
  echo 'default via 10.42.0.1 dev wlan0 metric 600' >"$BATS_TEST_TMPDIR/v4"
  echo 'wlan0:setup-ap' >"$BATS_TEST_TMPDIR/nm"
  STUB_IP4=$BATS_TEST_TMPDIR/v4 STUB_NMCLI=$BATS_TEST_TMPDIR/nm run up
  [ "$status" -ne 0 ]
  printf 'default via 192.0.2.1 dev eth0\n' >>"$BATS_TEST_TMPDIR/v4"
  STUB_IP4=$BATS_TEST_TMPDIR/v4 STUB_NMCLI=$BATS_TEST_TMPDIR/nm run up
  [ "$status" -eq 0 ]
}

prio() { # write the persisted file from printf arguments, then run os-init
  conf=$PIM_ROOT/run/NetworkManager/conf.d/50-pi-matrix-primary.conf
  # shellcheck disable=SC2059
  printf "$@" >"$PIM_ROOT/var/lib/pi-matrix-os/nm-primary.conf"
  init
  [ "$status" -eq 0 ]
  grep -qx 'hostname pi-matrix-ef12' "$STUB_LOG" # the boot carries on
}

@test "connection_priority_is_regenerated_without_internet_check" {
  stored=$PIM_ROOT/var/lib/pi-matrix-os/nm-primary.conf
  for p in ethernet wifi; do
    for c in false true; do
      prio '# pi-matrix: primary=%s internet_check=%s\n[main]\nplugins=nonsense\n' "$p" "$c"
      cmp "$conf" "$T/fixtures/nm-primary/$p-false.conf"
      run ! grep -q 'nmcheck\|uri=\|enabled=true' "$conf"
      [ "$(head -n1 "$stored")" = "# pi-matrix: primary=$p internet_check=false" ]
      rm "$conf"
    done
  done
}

@test "stored_internet_check_true_is_rewritten" {
  cp "$T/fixtures/nm-primary/wifi-true.conf" "$PIM_ROOT/var/lib/pi-matrix-os/nm-primary.conf"
  init
  cmp "$PIM_ROOT/var/lib/pi-matrix-os/nm-primary.conf" "$T/fixtures/nm-primary/wifi-false.conf"
}

@test "connectivity_check_disabled_in_static_config" {
  grep -A1 -x '\[connectivity\]' "$T/../board/rootfs-overlay/etc/NetworkManager/conf.d/pi-matrix.conf" | grep -qx 'enabled=false'
  run ! grep -rq 'nmcheck' "$T/../board/rootfs-overlay"
}

@test "run_dir_created_for_the_app_to_watch" {
  init
  [ "$status" -eq 0 ]
  [ "$(stat -c %a "$PIM_ROOT/run/pi-matrix-os")" = 755 ]
}

@test "resolved_has_no_public_fallback_dns" {
  grep -qx 'FallbackDNS=' "$T/../board/rootfs-overlay/etc/systemd/resolved.conf.d/fallback.conf"
}

@test "connection_priority_garbage_writes_nothing" {
  for bad in '\000\001\377 junk' '[main' '# pi-matrix: primary=usb internet_check=false\n' \
    '# pi-matrix: primary=wifi internet_check=yes\n' \
    '# pi-matrix: primary=wifi internet_check=true extra\n' \
    '\n# pi-matrix: primary=wifi internet_check=true\n'; do
    prio "$bad"
    [ ! -e "$conf" ]
    [ -z "$(ls -A "${conf%/*}" 2>/dev/null)" ]
  done
}

@test "connection_priority_truncated_writes_nothing" {
  prio '# pi-matrix: primary=wifi internet_check=tr'
  [ ! -e "$conf" ]
  prio '# pi-matrix: primary=wi'
  [ ! -e "$conf" ]
}

@test "connection_priority_empty_or_absent_writes_nothing" {
  prio ''
  [ ! -e "$conf" ]
  rm "$PIM_ROOT/var/lib/pi-matrix-os/nm-primary.conf"
  init
  [ "$status" -eq 0 ]
  [ ! -e "$conf" ]
}

@test "penalised_routes_are_still_an_uplink" {
  printf 'default via 192.0.2.1 dev eth0 metric 20100\ndefault via 198.51.100.1 dev wlan0 metric 20600\n' >"$BATS_TEST_TMPDIR/v4"
  STUB_IP4=$BATS_TEST_TMPDIR/v4 run up
  [ "$status" -eq 0 ]
}
