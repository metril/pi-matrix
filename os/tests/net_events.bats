#!/usr/bin/env bats
# Event sources of the setup hotspot: they only leave the marker the path unit watches.
bats_require_minimum_version 1.5.0

setup() {
  T=$BATS_TEST_DIRNAME
  O=$T/../board/rootfs-overlay
  export PIM_ROOT=$BATS_TEST_TMPDIR/root
  B=$BATS_TEST_TMPDIR/bin
  export OUT=$BATS_TEST_TMPDIR/out SEEN=$BATS_TEST_TMPDIR/seen
  mkdir -p "$B" "$PIM_ROOT/run/pi-matrix-os/setup-ap.state"
  export PATH=$B:$PATH
  DIRTY=$PIM_ROOT/run/pi-matrix-os/setup-ap.dirty
  EV=$O/usr/libexec/pi-matrix/net-events
  # Fake monitor: clears the start-up mark, emits $OUT line by line.
  for c in ip iw; do
    cat >"$B/$c" <<'STUB'
#!/bin/sh
echo "${0##*/} $*" >"$SEEN"
rm -f "$PIM_ROOT/run/pi-matrix-os/setup-ap.dirty"
cat "$OUT"
STUB
    chmod +x "$B/$c"
  done
}

state() { echo "$1" >"$PIM_ROOT/run/pi-matrix-os/setup-ap.state/key"; }
ev() { rm -f "$DIRTY"; printf '%s\n' "$2" >"$OUT"; run "$EV" "$1"; [ "$status" -eq 0 ]; }

@test "removed_route_or_address_marks" {
  state 1/0
  ev route '[ROUTE]Deleted default via 192.0.2.1 dev eth0'
  [ -e "$DIRTY" ]
  ev route 'Deleted 2: eth0    inet 192.0.2.5/24 scope global eth0'
  [ -e "$DIRTY" ]
  grep -q 'ip -o monitor route address' "$SEEN"
}

@test "added_default_route_marks_only_while_offline" {
  state 1/0
  ev route 'default via fe80::1 dev eth0 proto ra'
  [ ! -e "$DIRTY" ]
  state 0/0
  ev route 'default via fe80::1 dev eth0 proto ra'
  [ -e "$DIRTY" ]
  ev route '192.0.2.0/24 dev eth0 scope link'
  [ ! -e "$DIRTY" ]
}

@test "station_leaving_marks" {
  ev station 'wlan0: new station aa:bb:cc:dd:ee:ff'
  [ ! -e "$DIRTY" ]
  ev station 'wlan0: del station aa:bb:cc:dd:ee:ff'
  [ -e "$DIRTY" ]
  grep -qx 'iw event' "$SEEN"
}

@test "dispatcher_marks_on_connection_changes_only" {
  D=$O/etc/NetworkManager/dispatcher.d/30-pi-matrix-setup-ap
  [ -x "$D" ]
  for a in up down dhcp4-change dhcp6-change reapply; do
    rm -f "$DIRTY"; run "$D" eth0 "$a"; [ "$status" -eq 0 ]; [ -e "$DIRTY" ]
  done
  rm -f "$DIRTY"; run "$D" eth0 pre-up; [ "$status" -eq 0 ]; [ ! -e "$DIRTY" ]
}

@test "units_wire_events_and_one_shot_timers" {
  U=$O/usr/lib/systemd/system
  grep -qx 'PathExists=/run/pi-matrix-os/setup-ap.dirty' "$U/pi-matrix-setup-ap.path"
  grep -qx 'Type=oneshot' "$U/pi-matrix-setup-ap.service"
  grep -qx 'StartLimitIntervalSec=0' "$U/pi-matrix-setup-ap.service"
  grep -qx 'OnActiveSec=60s' "$U/pi-matrix-setup-ap-grace.timer"
  grep -qx 'OnActiveSec=600s' "$U/pi-matrix-setup-ap-retry.timer"
  for t in grace retry; do
    grep -qx 'RemainAfterElapse=no' "$U/pi-matrix-setup-ap-$t.timer"
    sed -n '/^\[Unit\]/,/^\[Timer\]/p' "$U/pi-matrix-setup-ap-$t.timer" | grep -qx 'StartLimitIntervalSec=0'
  done
  run ! grep -rqE '^On(Unit|Calendar)' "$U"
  grep -qx 'enable pi-matrix-setup-ap.path' "$O/usr/lib/systemd/system-preset/"*
  grep -q 'KERNEL=="wlan0".*setup-ap.dirty' "$O/usr/lib/udev/rules.d/61-pi-matrix-wlan.rules"
  grep -qx 'BR2_PACKAGE_IPROUTE2=y' "$T/../configs/pi_matrix_rpi4_defconfig"
}
