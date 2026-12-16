#!/usr/bin/env bash
# Usage: check-fstab-mounts.sh <target dir>. Exit 1 unless every absolute fstab mount point exists in the target.
set -euo pipefail
target=${1:?usage: $0 <target dir>}
fstab=$target/etc/fstab
[ -r "$fstab" ] || { echo "cannot read $fstab" >&2; exit 2; }

bad=0
while read -r _ mp _; do
  case $mp in /*) [ -d "$target$mp" ] || { echo "fstab mount point missing in target: $mp" >&2; bad=1; } ;; esac
done < <(grep -v '^[[:space:]]*#' "$fstab")
exit "$bad"
