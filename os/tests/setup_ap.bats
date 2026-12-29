#!/usr/bin/env bats
bats_require_minimum_version 1.5.0

setup() {
  T=$BATS_TEST_DIRNAME
  export PIM_ROOT=$BATS_TEST_TMPDIR/root STUB_LOG=$BATS_TEST_TMPDIR/log
  S=$BATS_TEST_TMPDIR/s; B=$BATS_TEST_TMPDIR/bin
  mkdir -p "$S" "$B" "$PIM_ROOT/proc/device-tree" "$PIM_ROOT/sys/class/net/wlan0"
  export S
  PIM_GROUP=$(id -g); export PIM_GROUP
  export PATH=$B:$T/stubs:$PATH
  : >"$STUB_LOG"
  printf '10000000ABCDEF12\0' >"$PIM_ROOT/proc/device-tree/serial-number"
  # Stateful nmcli/iw: $S/ap (AP active), $S/wifi (saved profile), $S/psk, $S/station.
  cat >"$B/nmcli" <<'STUB'
#!/bin/sh
echo "nmcli $*" >>"$STUB_LOG"
case "$*" in
  *DEVICE,NAME*) [ -e "$S/ap" ] && echo wlan0:setup-ap ;;
  *"-f NAME connection show --active"*) [ -e "$S/ap" ] && echo setup-ap ;;
  *"-f NAME connection show"*) [ -e "$S/wifi" ] && echo wifi; echo setup-ap ;;
  *"-s -g"*) cat "$S/psk" 2>/dev/null ;;
  *"connection up setup-ap"*) : >"$S/ap" ;;
  *"connection down setup-ap"*) rm -f "$S/ap" ;;
esac
exit 0
STUB
  cat >"$B/iw" <<'STUB'
#!/bin/sh
echo "iw $*" >>"$STUB_LOG"
cat "$S/station" 2>/dev/null
exit 0
STUB
  chmod +x "$B/nmcli" "$B/iw"
  J=$PIM_ROOT/run/pi-matrix-os/setup-ap.json
  DIRTY=$PIM_ROOT/run/pi-matrix-os/setup-ap.dirty
  GRACE=pi-matrix-setup-ap-grace.timer
  RETRY=pi-matrix-setup-ap-retry.timer
  SCRIPT=$T/../board/rootfs-overlay/usr/libexec/pi-matrix/setup-ap
}

# one event-driven evaluation at time $1; TL holds the timer calls of that evaluation only
tick() {
  TL=$BATS_TEST_TMPDIR/tick
  n=$(wc -l <"$STUB_LOG")
  PIM_NOW=$1 run "$SCRIPT"; [ "$status" -eq 0 ]
  tail -n +$((n + 1)) "$STUB_LOG" | grep '^systemctl ' >"$TL" || true
}
armed() { grep -qx "systemctl --no-block restart $1" "$TL"; }
stopped() { grep '^systemctl --no-block stop ' "$TL" | grep -q "$1"; }
uplink() { echo 'default via 192.0.2.1 dev eth0' >"$BATS_TEST_TMPDIR/ip4"; export STUB_IP4=$BATS_TEST_TMPDIR/ip4; }

@test "no_ap_before_60s" {
  tick 1000; tick 1030; tick 1059
  run ! grep -q 'connection up setup-ap' "$STUB_LOG"
  [ ! -e "$J" ]
}

@test "ap_up_after_60s_and_json_written" {
  tick 1000; tick 1060
  K=$PIM_ROOT/run/NetworkManager/system-connections/setup-ap.nmconnection
  grep -q "connection load $K" "$STUB_LOG"
  grep -qx 'ssid=pi-matrix-ef12' "$K"
  grep -qx 'method=shared' "$K"
  grep -qx 'address1=10.42.0.1/24' "$K"
  [ "$(stat -c %a "$K")" = 600 ]
  # the PSK is only in the keyfile and the json, never on a command line
  psk=$(jq -r .psk "$J")
  grep -qx "psk=$psk" "$K"
  ! grep -q "$psk" "$STUB_LOG"
  grep -q 'connection up setup-ap' "$STUB_LOG"
  [ "$(jq -r .ssid "$J")" = pi-matrix-ef12 ]
  jq -re .psk "$J" | grep -Eqx '[a-hjkmnp-z2-9]{10}'
  [ "$(stat -c %a "$J")" = 640 ]
  [ "$(stat -c %g "$J")" = "$PIM_GROUP" ]
  [ ! -e "$J.tmp" ]
}

@test "uplink_takes_ap_down" {
  tick 1000; tick 1060
  [ -s "$J" ]
  uplink
  tick 1065
  grep -q 'connection down setup-ap' "$STUB_LOG"
  [ ! -e "$J" ]
}

@test "json_removed_when_uplink_returns_after_app_took_ap_down" {
  tick 1000; tick 1060
  rm -f "$S/ap"; uplink
  tick 1065
  [ ! -e "$J" ]
}

@test "ap_retry_window_with_saved_wifi" {
  : >"$S/wifi"
  tick 1000; tick 1060
  tick 1659
  [ -e "$S/ap" ]
  tick 1660   # AP up for 10 min, no station
  [ ! -e "$S/ap" ]
  [ ! -e "$J" ]
  grep -q 'connection up wifi' "$STUB_LOG"
  tick 1700   # inside the 60 s window
  [ ! -e "$S/ap" ]
  tick 1720   # window over
  [ -e "$S/ap" ]
  [ -s "$J" ]
}

@test "no_retry_while_station_connected" {
  : >"$S/wifi"
  tick 1000; tick 1060
  echo 'Station aa:bb:cc:dd:ee:ff (on wlan0)' >"$S/station"
  tick 2000; tick 3000
  [ -e "$S/ap" ]
  [ -s "$J" ]
}

@test "no_retry_without_saved_wifi" {
  tick 1000; tick 1060; tick 3000
  [ -e "$S/ap" ]
}

@test "ap_up_externally_json_restored" {
  : >"$S/ap"; echo hunter2xyz >"$S/psk"
  tick 1000
  [ "$(jq -r .psk "$J")" = hunter2xyz ]
  [ "$(jq -r .ssid "$J")" = pi-matrix-ef12 ]
  grep -q 'nmcli -s -g 802-11-wireless-security.psk connection show setup-ap' "$STUB_LOG"
}

@test "wifi_new_counts_as_saved_wifi" {
  sed -i 's/echo wifi;/echo wifi-new;/' "$B/nmcli"
  : >"$S/wifi"
  tick 1000; tick 1060; tick 1660
  [ ! -e "$S/ap" ]
}

@test "no_wlan_no_attempt" {
  rmdir "$PIM_ROOT/sys/class/net/wlan0"
  tick 1000; tick 1060; tick 1100
  run ! grep -q 'connection add' "$STUB_LOG"
}

@test "failed_up_backs_off_60s" {
  # shellcheck disable=SC2016
  sed -i 's|\*"connection up setup-ap"\*) : >"\$S/ap" ;;|*"connection up setup-ap"*) exit 1 ;;|' "$B/nmcli"
  tick 1000; tick 1060
  [ "$(grep -c 'connection load' "$STUB_LOG")" = 1 ]
  tick 1065; tick 1119
  [ "$(grep -c 'connection load' "$STUB_LOG")" = 1 ]
  tick 1120
  [ "$(grep -c 'connection load' "$STUB_LOG")" = 2 ]
}

@test "boot_offline_arms_grace_timer_once" {
  tick 5
  armed "$GRACE"
  tick 20   # another event: the running timer is not reset
  run ! armed "$GRACE"
  grep -qx "systemctl --no-block start $GRACE" "$TL"
}

@test "uplink_cancels_timers" {
  tick 1000
  uplink
  tick 1010
  stopped "$GRACE"
  stopped "$RETRY"
}

@test "going_offline_later_rearms_grace" {
  uplink; tick 1000
  unset STUB_IP4; tick 2000
  armed "$GRACE"
  run ! grep -q 'connection up setup-ap' "$STUB_LOG"
  tick 2060
  grep -q 'connection up setup-ap' "$STUB_LOG"
}

@test "ap_up_arms_retry_timer" {
  tick 1000; tick 1060
  armed "$RETRY"
  stopped "$GRACE"
  tick 1100
  run ! armed "$RETRY"
}

@test "retry_runs_as_soon_as_station_leaves" {
  : >"$S/wifi"
  tick 1000; tick 1060
  echo 'Station aa:bb:cc:dd:ee:ff (on wlan0)' >"$S/station"
  tick 1660   # timer fired, deferred
  [ -e "$S/ap" ]
  rm "$S/station"
  tick 1700   # station-left event
  [ ! -e "$S/ap" ]
  armed "$GRACE"
}

@test "failed_start_rearms_grace" {
  sed -i 's|\*"connection up setup-ap"\*) : >"\$S/ap" ;;|*"connection up setup-ap"*) exit 1 ;;|' "$B/nmcli"
  tick 1000; tick 1060
  armed "$GRACE"
}

@test "late_wlan_brings_ap_up_on_its_event" {
  rmdir "$PIM_ROOT/sys/class/net/wlan0"
  tick 1000; tick 1060
  [ ! -e "$S/ap" ]
  mkdir "$PIM_ROOT/sys/class/net/wlan0"
  tick 1090
  [ -e "$S/ap" ]
}

@test "evaluation_consumes_the_dirty_marker" {
  mkdir -p "${DIRTY%/*}"; : >"$DIRTY"
  tick 1000
  [ ! -e "$DIRTY" ]
}

@test "event_during_evaluation_stays_marked" {
  # an event arriving while the script runs (here: from inside nmcli) must survive it
  sed -i '2i : >"$PIM_ROOT/run/pi-matrix-os/setup-ap.dirty"' "$B/nmcli"
  tick 1000
  [ -e "$DIRTY" ]
}

@test "failed_ap_down_keeps_json_and_is_retried" {
  tick 1000; tick 1060
  uplink
  cp "$B/nmcli" "$B/nmcli.ok"
  sed -i 's|\*"connection down setup-ap"\*) rm -f "\$S/ap" ;;|*"connection down setup-ap"*) exit 1 ;;|' "$B/nmcli"
  tick 1070
  [ -s "$J" ]
  armed "$GRACE"
  stopped "$RETRY"
  cp "$B/nmcli.ok" "$B/nmcli"
  tick 1130 # the grace timer fired, uplink still there
  [ ! -e "$S/ap" ]
  [ ! -e "$J" ]
}

@test "nmcli_error_is_not_read_as_ap_inactive" {
  tick 1000; tick 1060
  cp "$B/nmcli" "$B/nmcli.ok"
  printf '#!/bin/sh\necho "nmcli $*" >>"$STUB_LOG"\nexit 8\n' >"$B/nmcli"
  loads=$(grep -c "connection load" "$STUB_LOG")
  uplink
  tick 1070
  [ -s "$J" ]
  armed "$GRACE"
  unset STUB_IP4
  tick 2000 # offline: no second start, no state change
  [ "$(grep -c 'connection load' "$STUB_LOG")" = "$loads" ]
  [ -s "$J" ]
  armed "$GRACE"
  cp "$B/nmcli.ok" "$B/nmcli"
  uplink
  tick 2060
  [ ! -e "$S/ap" ]
  [ ! -e "$J" ]
}
