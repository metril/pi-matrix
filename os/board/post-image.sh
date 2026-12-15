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

# RAUC bundle: verity format, signed, then checked against the image keyring.
: "${RAUC_KEY:?RAUC_KEY not set}" "${RAUC_CERT:?RAUC_CERT not set}" "${RAUC_KEYRING:?RAUC_KEYRING not set}"
mkdir "$work/bundle"
cp "$images/rootfs.erofs" "$work/bundle/rootfs.erofs"
sed "s/@VERSION@/$PIM_VERSION/" "$here/rauc/manifest.raucm.in" >"$work/bundle/manifest.raucm"
rm -f "$images/pi-matrix-rpi4.raucb"
rauc bundle --cert "$RAUC_CERT" --key "$RAUC_KEY" "$work/bundle" "$images/pi-matrix-rpi4.raucb"
rauc info --keyring "$RAUC_KEYRING" "$images/pi-matrix-rpi4.raucb" >/dev/null
echo "post-image: wrote $images/pi-matrix-rpi4.raucb"
