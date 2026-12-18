#!/usr/bin/env python3
"""Builds app/assets/emoji12.bin: Twemoji (CC-BY 4.0) downscaled to 12x12 for the LED panel.

Usage: uv run --no-project --with pillow scripts/gen-emoji.py TWEMOJI_72_DIR [OUT]
  TWEMOJI_72_DIR holds <hex codepoint>.png from https://github.com/jdecked/twemoji (assets/72x72).
  The emoji are the single-codepoint ones listed in scripts/emoji-list.txt.
Each image is area-averaged (premultiplied) to 12x12, alpha-thresholded (no outline) and mapped to
one shared 63-colour palette. Blob = zlib(level 9) of: u8 palette size P, P x RGB, u16le N,
N x u32le codepoint (sorted), N x 144 palette indices (0 = transparent, i = palette[i-1]).
"""

import os
import struct
import sys
import zlib
from pathlib import Path

from PIL import Image

here = os.path.dirname(os.path.abspath(__file__))
d = sys.argv[1]
out = (
    sys.argv[2]
    if len(sys.argv) > 2
    else os.path.join(here, "..", "app", "assets", "emoji12.bin")
)
cps = sorted(
    {ord(c) for c in Path(here, "emoji-list.txt").read_text(encoding="utf-8").strip()}
)
imgs = []
for cp in cps:
    im = Image.open(os.path.join(d, f"{cp:x}.png")).convert("RGBA")
    im = im.convert("RGBa").resize((12, 12), Image.BOX).convert("RGBA")
    imgs.append(im)
# One mosaic of every opaque pixel -> shared palette.
px = [p[:3] for im in imgs for p in im.getdata() if p[3] >= 128]
mos = Image.new("RGB", (len(px), 1))
mos.putdata(px)
q = mos.quantize(colors=63, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
pal = q.getpalette()[: 63 * 3]
used = max(q.getdata()) + 1
pal = pal[: used * 3]
it = iter(q.getdata())
body = bytearray()
for im in imgs:
    for p in im.getdata():
        body.append(next(it) + 1 if p[3] >= 128 else 0)
raw = (
    bytes([used])
    + bytes(pal)
    + struct.pack("<H", len(cps))
    + b"".join(struct.pack("<I", c) for c in cps)
    + bytes(body)
)
blob = zlib.compress(raw, 9)
Path(out).write_bytes(blob)
print(f"{len(cps)} emoji, {used} colours, raw {len(raw)} B, compressed {len(blob)} B")
