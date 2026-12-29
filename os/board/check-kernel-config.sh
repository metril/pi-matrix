#!/usr/bin/env bash
# Usage: check-kernel-config.sh <.config>. Exit 1, naming each wrong option.
set -euo pipefail
cfg=${1:?usage: $0 <.config>}
[ -r "$cfg" ] || { echo "cannot read $cfg" >&2; exit 2; }

bad=()
for o in PREEMPT_RT NO_HZ_FULL RCU_NOCB_CPU CPU_ISOLATION BCM2835_WDT SENSORS_RASPBERRYPI_HWMON BLK_DEV_NBD EROFS_FS EROFS_FS_ZIP IPV6 NETFILTER NF_CONNTRACK NF_TABLES NF_TABLES_INET NFT_CT; do
  grep -qx "CONFIG_$o=y" "$cfg" || bad+=("CONFIG_$o (want =y)")
done
# Absent or "is not set" are both fine; anything else is wrong.
if grep -q '^CONFIG_MODULE_COMPRESS=' "$cfg"; then bad+=("CONFIG_MODULE_COMPRESS (want not set)"); fi
if grep -q '^CONFIG_SND_BCM2835=' "$cfg"; then bad+=("CONFIG_SND_BCM2835 (want not set)"); fi
if grep -q "^CONFIG_CMDLINE=." "$cfg" && ! grep -qx 'CONFIG_CMDLINE=""' "$cfg"; then bad+=("CONFIG_CMDLINE (want empty)"); fi

if [ "${#bad[@]}" -gt 0 ]; then
  printf 'kernel config: wrong option: %s\n' "${bad[@]}" >&2
  exit 1
fi
