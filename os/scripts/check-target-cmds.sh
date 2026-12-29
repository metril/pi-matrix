#!/bin/sh
# Usage: check-target-cmds.sh <target-dir>. Fails if a command the overlay scripts run is missing from
# the image (Buildroot's busybox leaves many applets off). The list is explicit on purpose:
# tests/target_cmds.bats fails when a script starts using a command that is not listed here.
set -eu
target=${1:?usage: $0 <target-dir>}
CMDS="awk basename cat chgrp chmod chown chronyc cmp cp curl cut date dd dirname dropbear dropbearkey dumpe2fs
e2fsck grep head hostname ip iw jq ln mkdir mkfs.ext4 mount mountpoint mv nft nmcli partx ptp4l rauc readlink
resize2fs rm sed sfdisk sleep sort stat sync systemctl systemd-run tail tee timeout touch tr udevadm umount"
missing=
for c in $CMDS; do
  found=0
  for d in bin sbin usr/bin usr/sbin; do
    if [ -e "$target/$d/$c" ] || [ -L "$target/$d/$c" ]; then found=1; break; fi
  done
  [ "$found" = 1 ] || missing="$missing $c"
done
if [ -n "$missing" ]; then
  echo "check-target-cmds: missing from the image:$missing" >&2
  exit 1
fi
