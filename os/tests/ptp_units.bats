#!/usr/bin/env bats

setup() {
  S=$BATS_TEST_DIRNAME/../board/rootfs-overlay/usr/lib/systemd/system
  P=$BATS_TEST_DIRNAME/../board/rootfs-overlay/usr/lib/systemd/system-preset/80-pi-matrix.preset
}

@test "linuxptp_in_defconfig" { grep -qx 'BR2_PACKAGE_LINUXPTP=y' "$BATS_TEST_DIRNAME/../configs/pi_matrix_rpi4_defconfig"; }

@test "ptp_unit_contract" {
  f=$S/pi-matrix-ptp.service
  grep -qx 'EnvironmentFile=/run/pi-matrix/ptp.env' "$f"
  grep -qx 'ExecStart=/usr/sbin/ptp4l -S -s -f /run/pi-matrix/ptp4l.conf -i ${PIM_PTP_IFACE} ${PIM_PTP_TRANSPORT}' "$f"
  grep -qx 'Restart=on-failure' "$f"
  grep -q '^After=chrony.service network-online.target' "$f"
}

@test "ptp_unit_never_enabled" {
  ! grep -q '^\[Install\]' "$S/pi-matrix-ptp.service"
  grep -qx 'disable pi-matrix-ptp.service' "$P"
  grep -qx 'disable ptp4l.service' "$P"
}

@test "chrony_dropin_uses_env_args" {
  f=$S/chrony.service.d/10-pi-matrix.conf
  grep -qx 'EnvironmentFile=-/run/pi-matrix/chrony.env' "$f"
  grep -qx 'ExecStartPre=/usr/libexec/pi-matrix/chrony-sources' "$f"
  [ "$(grep -n '^ExecStart=' "$f" | cut -d: -f2-)" = "ExecStart=
ExecStart=/usr/sbin/chronyd -n \$PIM_CHRONY_ARGS" ]
}
