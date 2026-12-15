#!/usr/bin/env bash
# Buildroot post-image hook. $1 = images dir.
set -euo pipefail
images=$1
here=$(cd "$(dirname "$0")" && pwd)
: "${PIM_VERSION:?PIM_VERSION not set}"

# U-Boot env partition: 8M of zeros (bad CRC -> defaults on first boot).
dd if=/dev/zero of="$images/bootstate.img" bs=1M count=8 status=none

work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
mkdir "$work/root" "$work/gen"
rm -f "$images/pi-matrix-rpi4.img"
genimage --rootpath "$work/root" --tmppath "$work/gen" \
  --inputpath "$images" --outputpath "$images" --config "$here/genimage.cfg"

xz -T0 -f -c "$images/pi-matrix-rpi4.img" >"$images/pi-matrix-rpi4-$PIM_VERSION.img.xz"

# RAUC bundle: filled in by the signing task. Not an error until then.
echo "post-image: RAUC bundle step not implemented yet, skipping"
