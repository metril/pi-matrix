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

# U-Boot needs brcm,bcm2835-pl011 on the PL011 nodes (see linux patch 0001).
"$here/check-dtb-uart.sh" "$images/bcm2711-rpi-4-b.dtb"

# Pi 4 GPU firmware reads only the MBR: require a 0x0c entry at sector 2048 plus the 0xee protective one.
python3 - "$images/pi-matrix-rpi4.img" <<'PY'
import struct, sys
with open(sys.argv[1], "rb") as f:
    mbr = f.read(512)
ents = [(mbr[446 + 16 * i + 4], struct.unpack_from("<I", mbr, 446 + 16 * i + 8)[0]) for i in range(4)]
if mbr[510:512] != b"\x55\xaa" or (0x0c, 2048) not in ents or 0xee not in [t for t, _ in ents]:
    sys.exit("post-image: image MBR lacks a 0x0c entry at sector 2048 and/or a 0xee entry (hybrid MBR broken): %r" % ents)
PY

xz -T0 -f -c "$images/pi-matrix-rpi4.img" >"$images/pi-matrix-rpi4-$PIM_VERSION.img.xz"

# RAUC bundle: verity format, signed, then checked against the image keyring.
: "${RAUC_KEY:?RAUC_KEY not set}" "${RAUC_CERT:?RAUC_CERT not set}" "${RAUC_KEYRING:?RAUC_KEYRING not set}"
mkdir "$work/bundle"
# RAUC picks the image type from the extension; raw slots take *.img, not *.erofs.
cp "$images/rootfs.erofs" "$work/bundle/rootfs.img"
sed "s/@VERSION@/$PIM_VERSION/" "$here/rauc/manifest.raucm.in" >"$work/bundle/manifest.raucm"
rm -f "$images/pi-matrix-rpi4.raucb"
rauc bundle --cert "$RAUC_CERT" --key "$RAUC_KEY" "$work/bundle" "$images/pi-matrix-rpi4.raucb"
rauc info --keyring "${RAUC_VERIFY_KEYRING:-$RAUC_KEYRING}" "$images/pi-matrix-rpi4.raucb" >/dev/null
echo "post-image: wrote $images/pi-matrix-rpi4.raucb"
