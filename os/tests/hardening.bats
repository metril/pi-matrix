#!/usr/bin/env bats

setup() {
  T=$BATS_TEST_DIRNAME
  L=$T/../board/rootfs-overlay/usr/libexec/pi-matrix
  export PIM_ROOT=$BATS_TEST_TMPDIR/root
  mkdir -p "$PIM_ROOT/etc"
}

pre() { RAUC_MF_VERSION=$1 run "$L/rauc-pre-install"; }
# Manifest-only path (RAUC 1.13 handlers get RAUC_BUNDLE_MOUNT_POINT, not RAUC_MF_*).
pre_mf() {
  mkdir -p "$BATS_TEST_TMPDIR/b"
  printf '[bundle]\nversion=9.9.9\n\n[update]\ncompatible=pi-matrix-rpi4\nversion=%s\n\n[image.rootfs]\nfilename=rootfs.img\n' "$1" >"$BATS_TEST_TMPDIR/b/manifest.raucm"
  env -u RAUC_MF_VERSION RAUC_BUNDLE_MOUNT_POINT="$BATS_TEST_TMPDIR/b" "$L/rauc-pre-install" 2>&1
}

@test "downgrade_refused" {
  echo 'VERSION_ID=0.5.0' >"$PIM_ROOT/etc/os-release"
  pre 0.4.9
  [ "$status" -ne 0 ]
}

@test "same_and_newer_allowed" {
  echo 'VERSION_ID=0.5.0' >"$PIM_ROOT/etc/os-release"
  pre 0.5.0; [ "$status" -eq 0 ]
  pre 0.10.0; [ "$status" -eq 0 ]
}

@test "prerelease_below_release_refused" {
  echo 'VERSION_ID=0.5.0' >"$PIM_ROOT/etc/os-release"
  pre 0.5.0-rc1
  [ "$status" -ne 0 ]
}

@test "missing_bundle_version_refused" {
  echo 'VERSION_ID=0.5.0' >"$PIM_ROOT/etc/os-release"
  run env -u RAUC_MF_VERSION -u RAUC_BUNDLE_MOUNT_POINT "$L/rauc-pre-install"
  [ "$status" -ne 0 ]
  mkdir -p "$BATS_TEST_TMPDIR/e"; echo '[update]' >"$BATS_TEST_TMPDIR/e/manifest.raucm"
  run env -u RAUC_MF_VERSION RAUC_BUNDLE_MOUNT_POINT="$BATS_TEST_TMPDIR/e" "$L/rauc-pre-install"
  [ "$status" -ne 0 ]
}

@test "manifest_version_used_when_env_missing" {
  echo 'VERSION_ID=0.5.0' >"$PIM_ROOT/etc/os-release"
  run pre_mf 0.6.0; [ "$status" -eq 0 ]
  run pre_mf 0.5.0; [ "$status" -eq 0 ]
  run pre_mf 0.4.9; [ "$status" -ne 0 ]
}

@test "rauc_config_wires_pre_install" {
  grep -qx 'pre-install=/usr/libexec/pi-matrix/rauc-pre-install' "$T/../board/rauc/system.conf"
}

@test "nftables_ruleset_parses_and_covers_ports" {
  F=$T/../board/rootfs-overlay/etc/pi-matrix/nftables.conf
  for p in 80 48448 5353 319 320; do grep -q "$p" "$F"; done
  grep -q 'policy drop' "$F"
  command -v nft >/dev/null && unshare -Urn true 2>/dev/null || skip "no nft/unshare"
  unshare -Urn nft -c -f "$F"
}

@test "llmnr_off_and_firewall_enabled" {
  grep -qx 'LLMNR=no' "$T/../board/rootfs-overlay/etc/systemd/resolved.conf.d/llmnr.conf"
  grep -qx 'enable pi-matrix-firewall.service' "$T/../board/rootfs-overlay/usr/lib/systemd/system-preset/80-pi-matrix.preset"
}

@test "app_user_in_users_table_and_helper_package_mandatory" {
  grep -q '^pi-matrix -1 pi-matrix' "$T/../board/users.table"
  grep -q 'BR2_ROOTFS_USERS_TABLES=' "$T/../configs/pi_matrix_rpi4_defconfig"
  grep -q 'pi-matrix-helper' "$T/../package/pi-matrix/pi-matrix.mk"
}

@test "dev_build_version_allows_install" {
  echo 'VERSION_ID=3aa78d6' >"$PIM_ROOT/etc/os-release"
  pre 0.1.0
  [ "$status" -eq 0 ]
}

@test "v_prefixed_prerelease_is_prerelease" {
  echo 'VERSION_ID=v0.3.0' >"$PIM_ROOT/etc/os-release"
  pre v0.3.0-rc1
  [ "$status" -ne 0 ]
}

@test "hotspot_allows_captive_portal_and_igmp" {
  F=$T/../board/rootfs-overlay/etc/pi-matrix/nftables.conf
  grep -q 'tcp dport { 53, 80 }' "$F"
  grep -q 'igmp' "$F"
}

@test "lan_allows_https_and_hotspot_stays_http_only" {
  F=$T/../board/rootfs-overlay/etc/pi-matrix/nftables.conf
  grep -q '^    tcp dport { 80, 443, 48448 } accept' "$F"
  ! grep -E 'ip daddr 10\.42\.0\.1.*443' "$F"
}

@test "os_init_locks_data_app_ownership" {
  mkdir -p "$PIM_ROOT/data/app" "$BATS_TEST_TMPDIR/bin"
  grep -q 'chown -R root:root' "$L/os-init"
}

@test "busybox_timeout_enabled_and_checked" {
  grep -qx 'CONFIG_TIMEOUT=y' "$T/../board/busybox.fragment"
  grep -q 'BR2_PACKAGE_BUSYBOX_CONFIG_FRAGMENT_FILES=.*busybox.fragment' "$T/../configs/pi_matrix_rpi4_defconfig"
  grep -q 'check-target-cmds.sh' "$T/../board/post-build.sh"
}

@test "app_user_in_video_group_and_vcio_rule" {
  grep -q '^pi-matrix -1 pi-matrix -1 \* - /bin/false video ' "$T/../board/users.table"
  grep -q 'KERNEL=="vcio", GROUP="video"' "$T/../board/rootfs-overlay/usr/lib/udev/rules.d/60-pi-matrix-vcio.rules"
}

@test "os_init_does_not_touch_var_lib_pi_matrix" {
  ! grep -n 'chown.*var/lib/pi-matrix[^-]' "$L/os-init"
}

@test "rt_sysctl_shipped_and_tmpfiles_installed_by_package" {
  grep -qx 'kernel.sched_rt_runtime_us = 990000' "$T/../board/rootfs-overlay/usr/lib/sysctl.d/60-pi-matrix.conf"
  grep -q 'usr/lib/tmpfiles.d' "$T/../package/pi-matrix/pi-matrix.mk"
}

@test "fast_failover_sysctls_shipped" {
  f="$T/../board/rootfs-overlay/usr/lib/sysctl.d/61-pi-matrix-net.conf"
  for k in 'ipv4.conf.all.ignore_routes_with_linkdown = 1' 'ipv4.conf.*.ignore_routes_with_linkdown = 1' \
    'ipv6.conf.*.ignore_routes_with_linkdown = 1' 'ipv4.conf.all.arp_ignore = 1' 'ipv4.conf.all.arp_announce = 2'; do
    grep -qxF "net.$k" "$f"
  done
}
