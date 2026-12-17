#!/usr/bin/env bats

setup() {
  T=$BATS_TEST_DIRNAME
  D=$T/../board/rootfs-overlay/etc/NetworkManager/dispatcher.d/20-chrony-dhcp
  export PIM_ROOT=$BATS_TEST_TMPDIR/root STUB_LOG=$BATS_TEST_TMPDIR/log
  export PIM_LIB=$T/../board/rootfs-overlay/usr/libexec/pi-matrix/lib.sh
  export PATH=$T/stubs:$PATH
  : >"$STUB_LOG"
  S=$PIM_ROOT/var/lib/pi-matrix/settings.json
  F=$PIM_ROOT/run/chrony.d/dhcp-eth0.sources
  mkdir -p "${S%/*}"
}

@test "up_writes_servers_and_reloads" {
  DHCP4_NTP_SERVERS="192.0.2.1 192.0.2.2" CONNECTION_ID=wired run "$D" eth0 up
  [ "$status" -eq 0 ]
  [ "$(cat "$F")" = "server 192.0.2.1 iburst
server 192.0.2.2 iburst" ]
  grep -q '^chronyc reload sources' "$STUB_LOG"
}

@test "change_replaces_and_empty_removes" {
  DHCP4_NTP_SERVERS="192.0.2.1" "$D" eth0 up
  DHCP4_NTP_SERVERS="192.0.2.9" "$D" eth0 dhcp4-change
  [ "$(cat "$F")" = "server 192.0.2.9 iburst" ]
  DHCP4_NTP_SERVERS="" "$D" eth0 dhcp4-change
  [ ! -e "$F" ]
}

@test "down_removes" {
  DHCP4_NTP_SERVERS="192.0.2.1" "$D" eth0 up
  run "$D" eth0 down
  [ ! -e "$F" ]
  grep -q '^chronyc reload sources' "$STUB_LOG"
}

@test "setup_ap_skipped" {
  DHCP4_NTP_SERVERS="192.0.2.1" CONNECTION_ID=setup-ap run "$D" eth0 up
  [ ! -e "$F" ]
}

@test "dhcp_backups_false_writes_nothing" {
  echo '{"living_window":{"time":{"dhcp_backups":false}}}' >"$S"
  DHCP4_NTP_SERVERS="192.0.2.1" run "$D" eth0 up
  [ "$status" -eq 0 ]
  [ ! -e "$F" ]
}

@test "dhcp_backups_true_or_absent_writes" {
  echo '{"living_window":{"time":{"dhcp_backups":true}}}' >"$S"
  DHCP4_NTP_SERVERS="192.0.2.1" "$D" eth0 up
  [ -e "$F" ]
}

@test "dhcp_backups_absent_writes" {
  echo '{"living_window":{"time":{"primary":["a.example"]}}}' >"$S"
  DHCP4_NTP_SERVERS="192.0.2.1" "$D" eth0 up
  [ -e "$F" ]
}

@test "chronyc_failure_still_exits_0" {
  STUB_FAIL=chronyc DHCP4_NTP_SERVERS="192.0.2.1" run "$D" eth0 up
  [ "$status" -eq 0 ]
}
