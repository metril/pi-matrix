#!/usr/bin/env bats
bats_require_minimum_version 1.5.0

F=$BATS_TEST_DIRNAME/../board/rootfs-overlay/etc/systemd/dnssd/pi-matrix.dnssd

@test "dnssd advertises the pi-matrix service" {
  grep -qx '\[Service\]' "$F"
  grep -qx 'Type=_pi-matrix._tcp' "$F"
  grep -qx 'Port=8080' "$F"
  grep -qx 'Name=%H' "$F"
  grep -qx 'TxtText=api=1' "$F"
}
