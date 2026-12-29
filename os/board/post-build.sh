#!/usr/bin/env bash
# Buildroot post-build hook. $1 = target dir.
set -euo pipefail
target=$1
here=$(cd "$(dirname "$0")" && pwd)

cfg=$(find "$BUILD_DIR" -maxdepth 2 -path '*/linux-*/.config' | head -n1)
[ -n "$cfg" ] || { echo "post-build: kernel .config not found" >&2; exit 1; }
"$here/check-kernel-config.sh" "$cfg"

: "${PIM_VERSION:?PIM_VERSION not set}"
osr=$(readlink -f "$target/etc/os-release")
sed -i -e '/^\(NAME\|ID\|PRETTY_NAME\|VERSION\|VERSION_ID\)=/d' "$osr"
{
  echo 'NAME="Pi Matrix OS"'
  echo 'ID=pi-matrix-os'
  echo "VERSION_ID=$PIM_VERSION"
  echo "PRETTY_NAME=\"Pi Matrix OS $PIM_VERSION\""
} >>"$osr"

: "${RAUC_KEYRING:?RAUC_KEYRING not set}"
[ -s "$RAUC_KEYRING" ] || { echo "post-build: RAUC keyring missing or empty: $RAUC_KEYRING" >&2; exit 1; }
install -D -m 0644 "$RAUC_KEYRING" "$target/etc/rauc/keyring.pem"
install -D -m 0644 "$here/rauc/system.conf" "$target/etc/rauc/system.conf"

: "${PIM_APP_PUB:?PIM_APP_PUB not set}"
[ -s "$PIM_APP_PUB" ] || { echo "post-build: app public key missing or empty: $PIM_APP_PUB" >&2; exit 1; }
install -D -m 0644 "$PIM_APP_PUB" "$target/etc/pi-matrix/app-signing.pub"

# Lock root ('*' keeps key-only dropbear logins working), no console login, no baked hostname.
sed -i 's/^root:[^:]*:/root:*:/' "$target/etc/shadow"
rm -f "$target"/etc/systemd/system/getty.target.wants/getty@tty1.service \
  "$target/etc/hostname"

# Root is read-only EROFS: every fstab mount point must already exist.
mkdir -p "$target/data"
"$here/check-fstab-mounts.sh" "$target"

# The module index must work, or no driver module (Wi-Fi) ever loads.
"$here/check-modules.sh" "$target"

# Every command the overlay scripts run must exist in the image (busybox applets, e2fsprogs, ...).
"$here/../scripts/check-target-cmds.sh" "$target"
