#!/usr/bin/env python3
"""Builds app/assets/cjk12.bin from Fusion Pixel Font 12px proportional BDFs (OFL-1.1).

Usage: scripts/gen-cjk-font.py BDF_DIR [OUT]
  BDF_DIR holds fusion-pixel-12px-proportional-{ja,zh_hans,ko}.bdf, from
  https://github.com/TakWolf/fusion-pixel-font/releases (12px-proportional-bdf zip).
Subset: ASCII, Latin-1/Ext-A, Greek, Cyrillic, symbols, kana, CJK punctuation, fullwidth forms,
JIS X 0208 (ja glyphs), GB2312 level 1 + 2 hanzi missing from JIS (zh_hans glyphs), KS X 1001
Hangul (ko glyphs).
Blob = zlib(level 9) of: u32le N, then N x (u32le cp, u8 width) sorted by cp, then glyph bitmaps in
that order; each glyph is 13 rows x width bits, row-major MSB-first, packed tight and padded to a
byte. Row 0 is 10 px above the baseline, row 12 is 2 px below it.
"""

import os
import struct
import sys
import zlib

ROWS = 13
TOP = 10  # rows above the baseline kept (y = TOP .. -2)


def parse(path):
    g, cur = {}, None
    with open(path) as f:
        for line in f:
            p = line.split()
            if not p:
                continue
            k = p[0]
            if k == "STARTCHAR":
                cur = {"rows": [], "bm": False}
            elif cur is None:
                continue
            elif k == "ENCODING":
                cur["cp"] = int(p[1])
            elif k == "DWIDTH":
                cur["dw"] = int(p[1])
            elif k == "BBX":
                cur["bbx"] = tuple(map(int, p[1:5]))
            elif k == "BITMAP":
                cur["bm"] = True
            elif k == "ENDCHAR":
                if cur["cp"] >= 0:
                    g[cur["cp"]] = cur
                cur = None
            elif cur["bm"]:
                n = len(k) * 4
                cur["rows"].append((int(k, 16), n))
    return g


def render(c):
    """13 rows of ints, width = advance."""
    w = c["dw"]
    bw, bh, bx, by = c["bbx"]
    rows = [0] * ROWS
    for i, (v, n) in enumerate(c["rows"]):
        y = by + bh - 1 - i  # baseline-relative y of this bitmap row
        r = TOP - y
        if not 0 <= r < ROWS:
            if v:
                return None  # taller than the line: the Glyph font covers it
            continue
        for b in range(min(bw, n)):
            if v >> (n - 1 - b) & 1:
                x = bx + b
                if not 0 <= x < w:
                    return None
                rows[r] |= 1 << (w - 1 - x)
    return w, rows


def codes(codec, rows):
    out = set()
    for hi in rows:
        for lo in range(0xA1, 0xFF):
            try:
                s = bytes([hi, lo]).decode(codec)
            except UnicodeDecodeError:
                continue
            if len(s) == 1:
                out.add(ord(s))
    return out


def main():
    d = sys.argv[1]
    out = (
        sys.argv[2]
        if len(sys.argv) > 2
        else os.path.join(os.path.dirname(__file__), "..", "app", "assets", "cjk12.bin")
    )
    f = {
        k: parse(os.path.join(d, f"fusion-pixel-12px-proportional-{k}.bdf"))
        for k in ("ja", "zh_hans", "ko")
    }
    rng = [
        (0x20, 0x7E),
        (0xA0, 0x17F),
        (0x391, 0x3C9),
        (0x401, 0x45F),
        (0x2010, 0x2027),
        (0x2030, 0x203B),
        (0x20AC, 0x20AC),
        (0x2190, 0x2193),
        (0x2460, 0x2473),
        (0x3000, 0x303F),
        (0x3041, 0x3096),
        (0x309B, 0x30FF),
        (0x31F0, 0x31FF),
        (0x3131, 0x3163),
        (0xFF01, 0xFF5E),
        (0xFF61, 0xFF9F),
        (0xFFE0, 0xFFE5),
    ]
    want = {c for a, b in rng for c in range(a, b + 1)}
    jis = codes("euc_jp", range(0xA1, 0xF5))
    gb = codes("gb2312", range(0xA1, 0xF8))
    ks = codes("euc_kr", range(0xB0, 0xC9))  # Hangul syllables only
    glyphs = {}

    def put(cp, src):
        c = f[src].get(cp)
        r = render(c) if c is not None else None
        if r is not None:
            glyphs[cp] = r

    for cp in sorted(want | jis):
        put(cp, "ja")
    for cp in sorted(gb - set(glyphs)):
        put(cp, "zh_hans")
    for cp in sorted(ks):
        put(cp, "ko")
    for cp in sorted(want):  # anything the ja font lacks, from the others
        if cp not in glyphs:
            put(cp, "zh_hans") if cp in f["zh_hans"] else put(cp, "ko")
    cps = sorted(glyphs)
    head = struct.pack("<I", len(cps)) + b"".join(
        struct.pack("<IB", cp, glyphs[cp][0]) for cp in cps
    )
    body = bytearray()
    for cp in cps:
        w, rows = glyphs[cp]
        bits = "".join(format(r, f"0{w}b") if w else "" for r in rows)
        bits += "0" * (-len(bits) % 8)
        body += int(bits, 2).to_bytes(len(bits) // 8, "big") if bits else b""
    raw = head + bytes(body)
    blob = zlib.compress(raw, 9)
    with open(out, "wb") as o:
        o.write(blob)
    print(f"{len(cps)} glyphs, raw {len(raw)} B, compressed {len(blob)} B -> {out}")


main()
