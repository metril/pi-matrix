#!/usr/bin/env python3
"""Generates app/src/lw/gfx/fonts_ext.rs: non-ASCII glyphs for the Glyph (5x7, 9 rows) and Mote
(3x5, upper-case) fonts. Latin accents are composed from the ASCII glyphs in fonts_data.rs;
Greek, Cyrillic and symbols are hand drawn below. ASCII keys are never emitted (parity)."""

import os
import re
import unicodedata
from pathlib import Path

here = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(here, "..", "app", "src", "lw", "gfx", "fonts_data.rs")
OUT = os.path.join(here, "..", "app", "src", "lw", "gfx", "fonts_ext.rs")
src = Path(DATA).read_text()


def table(name, h):
    a = src.index(f"pub static {name}:")
    b = src.index("];", a)
    t = {}
    for c, w, d in re.findall(r"\('((?:\\\\|\\'|.))', (\d+), \"([01]+)\"\)", src[a:b]):
        w = int(w)
        t[c.replace("\\", "")] = [d[i * w : (i + 1) * w] for i in range(h)]
    return t


GH, MH = 9, 5
G = table("GLYPH", GH)
M = table("MOTE", MH)
G0, M0 = set(G), set(M)
ONE = lambda rows: [r.replace("#", "1").replace(".", "0") for r in rows]


def art(h, start, rows):
    rows = ONE(rows)
    w = len(rows[0])
    assert all(len(r) == w for r in rows), rows
    out = ["0" * w] * start + rows
    out += ["0" * w] * (h - len(out))
    assert len(out) == h, (rows, len(out))
    return out


def parse_dsl(text, h):
    res, cur = {}, None
    for ln in text.strip("\n").split("\n"):
        ln = ln.strip()
        if ln.startswith("@"):
            if cur:
                for ch in cur[0]:
                    res[ch] = art(h, cur[1], cur[2])
            p = ln[1:].split()
            cur = ("".join(p[1:]), int(p[0]), [])
        elif ln:
            cur[2].append(ln)
    for ch in cur[0]:
        res[ch] = art(h, cur[1], cur[2])
    return res


GLYPH_ART = r"""
@0 €
..##.
.#..#
####.
.#...
####.
.#..#
..##.
@0 £
..##.
.#..#
.#...
####.
.#...
.#...
#####
@0 ¥
#...#
.#.#.
#####
..#..
#####
..#..
..#..
@1 →
..#..
...#.
#####
...#.
..#..
@1 ←
..#..
.#...
#####
.#...
..#..
@0 ↑
..#..
.###.
#.#.#
..#..
..#..
..#..
..#..
@0 ↓
..#..
..#..
..#..
..#..
#.#.#
.###.
..#..
@2 •
.#.
###
.#.
@6 …
#.#.#
@3 –
####
@3 —
######
@0 “”
#.#
#.#
@0 ¡
#
.
#
#
#
#
#
@0 ¿
..#..
.....
..#..
..#..
.#...
#...#
.###.
@0 ¢
..#..
.####
#.#..
#.#..
#.#..
.####
..#..
@0 §
.###.
#....
.##..
.#.#.
..##.
....#
.###.
@0 ©
.#####.
#.###.#
#.#...#
#.#...#
#.#...#
#.###.#
.#####.
@0 ®
.#####.
#.###.#
#.#.#.#
#.##..#
#.#.#.#
#.....#
.#####.
@0 ª
.##
#.#
.##
...
###
@0 º
.#.
#.#
.#.
...
###
@2 «
..#.#
.#.#.
#.#..
.#.#.
..#.#
@2 »
#.#..
.#.#.
..#.#
.#.#.
#.#..
@1 ±
..#..
..#..
#####
..#..
..#..
.....
#####
@2 ×
#...#
.#.#.
..#..
.#.#.
#...#
@2 ÷
..#..
.....
#####
.....
..#..
@2 µ
#...#
#...#
#...#
#..##
####.
#....
#....
@0 ´
..#
.#.
@0 ¨
#.#
@0 ¯
####
@7 ¸
.#.
##.
@0 ß
.##..
#..#.
#..#.
#.##.
#..#.
#..#.
#.#..
@0 Ð Đ
.####.
.#...#
.#...#
####.#
.#...#
.#...#
.####.
@0 Æ
..#####
.#.#...
#..#...
#####..
#..#...
#..#...
#..####
@2 æ
.##.##.
...#..#
.######
#..#...
.###.##
@0 Œ
.######
#..#...
#..#...
#..###.
#..#...
#..#...
.######
@2 œ
.##.##.
#..#..#
#..####
#..#...
.##.###
@2 ĸ
#...#
#..#.
###..
#.#..
#..#.
@2 ı
#
#
#
#
#
@0 Þ
#....
####.
#...#
#...#
####.
#....
#....
@0 þ
#....
#....
#.##.
##..#
#...#
##..#
#.##.
#....
#....
@0 ð
..#..
.###.
...#.
.####
#...#
#...#
.###.
@0 ł
.#.
.#.
.##
##.
.#.
.#.
.#.
@0 Ŋ
#...#
##..#
#.#.#
#..##
#...#
#...#
#...#
....#
...#.
@0 Γ Г
#####
#....
#....
#....
#....
#....
#....
@0 ΔД
..#..
..#..
.#.#.
.#.#.
#...#
#...#
#####
@0 Θ
.###.
#...#
#...#
#####
#...#
#...#
.###.
@0 ΛЛ
..#..
.#.#.
.#.#.
#...#
#...#
#...#
#...#
@0 Ξ
#####
.....
.....
.###.
.....
.....
#####
@0 ΠП
#####
#...#
#...#
#...#
#...#
#...#
#...#
@0 Σ
#####
#....
.#...
..#..
.#...
#....
#####
@0 ΦФ
..#..
.###.
#.#.#
#.#.#
#.#.#
.###.
..#..
@0 Ψ
#.#.#
#.#.#
#.#.#
.###.
..#..
..#..
..#..
@0 Ω
.###.
#...#
#...#
#...#
.#.#.
.#.#.
##.##
@2 α
.##.#
#..##
#..#.
#..##
.##.#
@0 β
.##..
#..#.
#..#.
###..
#..#.
#..#.
###..
#....
#....
@2 γ
#...#
#...#
.#.#.
..#..
..#..
..#..
..#..
@0 δ
.####
...#.
..#..
.###.
#...#
#...#
.###.
@2 ε
.###.
#....
.##..
#....
.###.
@0 ζ
#####
...#.
..#..
.#...
#....
#....
#....
.###.
.....
@2 η
#.##.
##..#
#...#
#...#
#...#
....#
....#
@0 θ
.###.
#...#
#...#
#####
#...#
#...#
.###.
@2 ι
..#..
..#..
..#..
..#..
...##
@2 κк
#..#.
#.#..
##...
#.#..
#..#.
@0 λ
#....
.#...
.#...
..#..
.#.#.
#...#
#...#
@2 μ
#...#
#...#
#...#
#..##
####.
#....
#....
@2 ν
#...#
#...#
#...#
.#.#.
..#..
@0 ξ
.####
#....
#....
.###.
#....
#....
#....
.###.
.....
@2 π
#####
.#.#.
.#.#.
.#.#.
.#..#
@2 σ
.####
#...#
#...#
#...#
.###.
@2 ς
.####
#....
#....
#....
.###.
@2 τ
#####
..#..
..#..
..#..
...##
@2 υ
#...#
#...#
#...#
#...#
.###.
@2 φ
.###.
#.#.#
#.#.#
#.#.#
.###.
..#..
..#..
@2 χ
#...#
.#.#.
..#..
.#.#.
#...#
@0 ψ
..#..
#.#.#
#.#.#
#.#.#
#.#.#
.###.
..#..
..#..
..#..
@2 ω
#...#
#...#
#.#.#
#.#.#
.#.#.
@0 Б
#####
#....
#....
####.
#...#
#...#
####.
@0 Ж
#.#.#
#.#.#
.###.
..#..
.###.
#.#.#
#.#.#
@0 З
.###.
#...#
....#
..##.
....#
#...#
.###.
@0 И
#...#
#..##
#.#.#
#.#.#
##..#
#...#
#...#
@0 У
#...#
#...#
.#.#.
..#..
..#..
.#...
#....
@0 Ц
#..#.
#..#.
#..#.
#..#.
#..#.
#####
....#
@0 Ч
#...#
#...#
#...#
.####
....#
....#
....#
@0 Ш
#.#.#
#.#.#
#.#.#
#.#.#
#.#.#
#.#.#
#####
@0 Щ
#.#.#.
#.#.#.
#.#.#.
#.#.#.
#.#.#.
######
....##
@0 Ъ
##...
.#...
.#...
.###.
.#..#
.#..#
.###.
@0 Ы
#....#
#....#
#....#
###..#
#..#.#
#..#.#
###..#
@0 Ь
#....
#....
#....
####.
#...#
#...#
####.
@0 Э
.###.
#...#
....#
.####
....#
#...#
.###.
@0 Ю
#..##.
#.#..#
#.#..#
###..#
#.#..#
#.#..#
#..##.
@0 Я
.####
#...#
#...#
.####
..#.#
.#..#
#...#
@0 Є
.###.
#...#
#....
###..
#....
#...#
.###.
@0 Ґ
....#
#####
#....
#....
#....
#....
#....
@0 б
.####
#....
#....
####.
#...#
#...#
.###.
@2 в
####.
#...#
####.
#...#
####.
@2 г
#####
#....
#....
#....
#....
@2 д
..###
.#..#
.#..#
#####
#...#
@2 ж
#.#.#
.###.
..#..
.###.
#.#.#
@2 з
.###.
....#
..##.
....#
.###.
@2 и
#...#
#..##
#.#.#
##..#
#...#
@2 л
..###
.#..#
.#..#
#...#
#...#
@2 м
#...#
##.##
#.#.#
#...#
#...#
@2 н
#...#
#...#
#####
#...#
#...#
@2 п
#####
#...#
#...#
#...#
#...#
@2 т
#####
..#..
..#..
..#..
..#..
@0 ф
..#..
..#..
.###.
#.#.#
#.#.#
#.#.#
.###.
..#..
..#..
@2 ц
#..#.
#..#.
#..#.
#####
....#
@2 ч
#...#
#...#
.####
....#
....#
@2 ш
#.#.#
#.#.#
#.#.#
#.#.#
#####
@2 щ
#.#.#.
#.#.#.
#.#.#.
#.#.#.
######
.....#
@2 ъ
##...
.#...
.###.
.#..#
.###.
@2 ы
#....#
#....#
###..#
#..#.#
###..#
@2 ь
#....
#....
####.
#...#
####.
@2 э
.###.
....#
.####
....#
.###.
@2 ю
#.##.
#.#.#
###.#
#.#.#
#.##.
@2 я
.####
#...#
.####
.#..#
#...#
@2 є
.###.
#....
###..
#....
.###.
@2 ґ
....#
#####
#....
#....
#....
"""

MOTE_ART = r"""
@0 €
.##
###
##.
###
.##
@0 £
.##
.#.
###
.#.
###
@0 ¥
#.#
#.#
.#.
###
.#.
@0 →
..#..
...#.
#####
...#.
..#..
@0 ←
..#..
.#...
#####
.#...
..#..
@0 ↑
.#.
###
.#.
.#.
.#.
@0 ↓
.#.
.#.
.#.
###
.#.
@1 •
##
##
@4 …
#.#.#
@2 –
###
@2 —
#####
@0 ‘’
#
#
@0 “”
#.#
#.#
@0 ¡
#
.
#
#
#
@0 ¿
.#.
...
.#.
#..
.##
@0 ±
.#.
###
.#.
...
###
@1 ×
#.#
.#.
#.#
@0 ÷
.#.
...
###
...
.#.
@0 «
..#
.#.
#..
.#.
..#
@0 »
#..
.#.
..#
.#.
#..
@0 ª
.##
#.#
.##
...
###
@0 º
.#.
#.#
.#.
...
###
@0 ß
##.
#.#
##.
#.#
##.
@0 ĸ
#.#
##.
#..
##.
#.#
@0 ŉ
#.#
##.
@0 Æ
.####
#.#..
####.
#.#..
#.###
@0 Œ
.####
#.#..
#.##.
#.#..
.####
@0 Γ Г
###
#..
#..
#..
#..
@0 Δ
.#.
.#.
#.#
#.#
###
@0 Θ
###
#.#
###
#.#
###
@0 Λ
.#.
#.#
#.#
#.#
#.#
@0 Ξ
###
...
###
...
###
@0 Π П
###
#.#
#.#
#.#
#.#
@0 Σ
###
#..
.#.
#..
###
@0 Φ Ф
.#.
###
#.#
###
.#.
@0 Ψ
#.#
#.#
###
.#.
.#.
@0 Ω
.###.
#...#
#...#
.#.#.
##.##
@0 Б
###
#..
##.
#.#
##.
@0 Д
.##
#.#
#.#
###
#.#
@0 Ж
#.#.#
.###.
..#..
.###.
#.#.#
@0 З
##.
..#
.##
..#
##.
@0 И
#..#
#.##
##.#
#..#
#..#
@0 Л
.##
#.#
#.#
#.#
#.#
@0 У
#.#
#.#
.##
..#
##.
@0 Ц
#.#
#.#
#.#
###
..#
@0 Ч
#.#
#.#
###
..#
..#
@0 Ш
#.#.#
#.#.#
#.#.#
#.#.#
#####
@0 Щ
#.#.#
#.#.#
#.#.#
#####
....#
@0 Ъ
##..
.#..
.##.
.#.#
.##.
@0 Ы
#..#
#..#
##.#
#..#
##.#
@0 Ь
#..
#..
##.
#.#
##.
@0 Э
##.
..#
.##
..#
##.
@0 Ю
#.##.
#.#.#
###.#
#.#.#
#.##.
@0 Я
###
#.#
###
.##
#.#
@0 Є
##.
#..
##.
#..
##.
@0 Ґ
..#
###
#..
#..
#..
"""

HOMO = {  # Greek / Cyrillic capitals drawn like a Latin letter
    "ΑΆΆ": "A",
    "Β": "B",
    "ΕΈ": "E",
    "Ζ": "Z",
    "ΗΉ": "H",
    "ΙΊ": "I",
    "Κ": "K",
    "Μ": "M",
    "Ν": "N",
    "ΟΌ": "O",
    "Ρ": "P",
    "Τ": "T",
    "ΥΎ": "Y",
    "Χ": "X",
    "А": "A",
    "В": "B",
    "Е": "E",
    "К": "K",
    "М": "M",
    "Н": "H",
    "О": "O",
    "Р": "P",
    "С": "C",
    "Т": "T",
    "Х": "X",
    "І": "I",
    "Ј": "J",
    "Ѕ": "S",
    "ο": "o",
    "ρ": "p",
    "а": "a",
    "е": "e",
    "о": "o",
    "р": "p",
    "с": "c",
    "у": "y",
    "х": "x",
    "і": "i",
    "ј": "j",
    "ѕ": "s",
    "ν": "v",
}

# Combining marks -> accent kind
MARK = {
    0x300: "grave",
    0x301: "acute",
    0x302: "circ",
    0x303: "tilde",
    0x304: "macron",
    0x306: "breve",
    0x307: "dot",
    0x308: "diaer",
    0x30A: "ring",
    0x30B: "dacute",
    0x30C: "caron",
    0x327: "cedilla",
    0x328: "ogonek",
    0x326: "cedilla",
}
TOP2 = {  # lower-case, rows 0-1, 5 wide centred on col 2
    "acute": ["...#.", "..#.."],
    "grave": [".#...", "..#.."],
    "circ": ["..#..", ".#.#."],
    "caron": [".#.#.", "..#.."],
    "diaer": [".....", ".#.#."],
    "tilde": [".##.#", "#.##."],
    "ring": [".##..", ".##.."],
    "macron": [".....", ".###."],
    "breve": ["#...#", ".###."],
    "dot": [".....", "..#.."],
    "dacute": ["..#.#", ".#.#."],
}
TOP1 = {  # caps and tall lower-case, row 0 only
    "acute": "...#.",
    "grave": ".#...",
    "circ": "..#..",
    "caron": "#.#.#",
    "diaer": ".#.#.",
    "tilde": ".##.#",
    "ring": ".##..",
    "macron": ".###.",
    "breve": "#...#",
    "dot": "..#..",
    "dacute": "..#.#",
}
BELOW = {"cedilla": ["..#..", ".##.."], "ogonek": ["...#.", "..##."]}


def row_or(a, b):
    return "".join("1" if x == "1" or y == "1" else "0" for x, y in zip(a, b))


def overlay(rows, at, pat, w):
    """OR the 5-wide pattern (list of strings) into rows starting at row `at`, centred on width w."""
    rows = list(rows)
    shift = (w - 1) // 2 - 2
    for i, p in enumerate(pat):
        line = ["0"] * w
        for c, ch in enumerate(p):
            if ch == "#":
                k = c + shift
                if 0 <= k < w:
                    line[k] = "1"
        rows[at + i] = row_or(rows[at + i], "".join(line))
    return rows


def widen(rows, w, left=0):
    return ["0" * left + r + "0" * (w - left - len(r)) for r in rows]


def compress(rows):
    """Cap 7 rows -> 6 by dropping a duplicated row (keeps the baseline), then shift down one."""
    body = rows[:7]
    for r in (2, 4, 1, 5, 3):
        if body[r] == body[r - 1] or body[r] == body[r + 1]:
            break
    else:
        r = 2
    return ["0" * len(body[0])] + body[:r] + body[r + 1 :] + rows[7:]


def compose(base, marks, lower, tall):
    rows = list(G[base])
    w = len(rows[0])
    if base in "ij" and lower:
        rows = ["0" * w, "0" * w] + rows[2:]
        if base == "i":
            rows = rows[:2] + ["1" * w] + rows[3:]
            rows[2] = rows[3]
        if w < 3:
            rows = widen(rows, 3, 1)
            w = 3
        if base == "j":
            pass
    for m in marks:
        if m in BELOW:
            for i, p in enumerate(BELOW[m]):
                rows = overlay(rows, 7 + i, [p], w)
        elif lower and not tall:
            rows = overlay(rows, 0, TOP2[m], w)
        elif lower:
            rows = overlay(rows, 0, [TOP1[m]], w)
        else:
            rows = compress(rows)
            rows = overlay(rows, 0, [TOP1[m]], w)
    return rows


def setpx(rows, pts):
    rows = [list(r) for r in rows]
    for r, c in pts:
        rows[r][c] = "1"
    return ["".join(r) for r in rows]


def build_glyph():
    out = parse_dsl(GLYPH_ART, GH)
    # share a row set among several chars: first char of the group
    for k in list(out):
        pass
    for chars, b in HOMO.items():
        for ch in chars:
            if b in G:
                out.setdefault(ch, G[b])
    out["‘"] = out["’"] = G["'"]
    out["Ђ"] = out.get("Ђ", G["D"]) if False else G["D"]
    del out["Ђ"]
    out["đ"] = setpx(G["d"], [(1, 2), (1, 3), (1, 4)])
    out["Ħ"] = setpx(G["H"], [(1, 1), (1, 2), (1, 3)])
    out["ħ"] = setpx(G["h"], [(1, 1), (1, 2)])
    out["Ł"] = setpx(G["L"], [(2, 2), (3, 1)])
    out["Ŧ"] = setpx(G["T"], [(3, 1), (3, 3)])
    out["ŧ"] = setpx(G["t"], [(4, 0), (4, 2)])
    out["Ø"] = setpx(G["O"], [(4, 1), (3, 2), (2, 3)])
    out["ø"] = setpx(G["o"], [(5, 1), (4, 2), (3, 3)])
    out["Ŀ"] = setpx(G["L"], [(3, 3)])
    out["ŀ"] = widen(setpx(G["l"], []), 4)
    out["ŀ"] = setpx(out["ŀ"], [(4, 3)])
    out["ŋ"] = setpx(G["n"], [(7, 4), (8, 3)])
    out["ſ"] = setpx(G["f"], [])
    out["ſ"][2] = "0100"
    jn = lambda a, b: [x + "0" + y for x, y in zip(G[a], G[b])]
    out["Ĳ"], out["ĳ"] = jn("I", "J"), jn("i", "j")
    out["ŉ"] = widen(G["n"], 5)
    out["ť"] = setpx(widen(G["t"], 5), [(0, 4), (1, 4)])
    out["ď"] = setpx(widen(G["d"], 6), [(0, 5), (1, 5)])
    out["ľ"] = setpx(widen(G["l"], 5), [(0, 4), (1, 4)])
    out["ĺ"] = setpx(["0" * 3] + [r for r in G["l"][1:]], [(0, 2)])
    out["ĺ"][1] = "010"
    out["Ĺ"] = compose("L", ["acute"], False, False)
    out["ģ"] = compose("g", ["acute"], True, False)
    # accent composition for every precomposed char in the ranges
    cps = (
        list(range(0xC0, 0x100))
        + list(range(0x100, 0x180))
        + list(range(0x386, 0x3CF))
        + [0x401, 0x419, 0x439, 0x451, 0x407, 0x457]
    )
    miss = []
    for cp in cps:
        ch = chr(cp)
        if ch in out or cp in (0xD7, 0xF7):
            continue
        d = unicodedata.normalize("NFD", ch)
        base, marks = d[0], [MARK.get(ord(m)) for m in d[1:]]
        if not marks or None in marks:
            miss.append(ch)
            continue
        gb = {"Ά": "Α", "Έ": "Ε", "Ή": "Η", "Ί": "Ι", "Ό": "Ο", "Ύ": "Υ"}.get(
            base, base
        )
        if gb in HOMO.values() or base in "ΑΒΕΗΙΚΜΝΟΡΤΥΧАВЕКМНОРСТХІ" or gb not in G:
            b2 = None
            for chars, b in HOMO.items():
                if gb in chars:
                    b2 = b
            if b2 is None and gb in out:
                b2 = None
            if gb in G:
                pass
            elif b2:
                G[gb] = list(G[b2])
            elif gb in out:
                G[gb] = list(out[gb])
            else:
                miss.append(ch)
                continue
        elif gb not in G:
            miss.append(ch)
            continue
        lower = ch.islower()
        tall = lower and gb in "bdfhklt"
        out[ch] = compose(gb, marks, lower, tall)
    return out, miss


def build_mote(gout):
    out = parse_dsl(MOTE_ART, MH)
    for k in list(out):
        pass
    M["Ѕ"] = M["S"]
    for chars, b in HOMO.items():
        for ch in chars:
            if ch.isupper():
                out.setdefault(ch, M[b])
    for ch in sorted(gout):
        if ch in out or ch in "‘’" or not (ch.isalpha()):
            continue
        d = unicodedata.normalize("NFD", ch)
        b = d[0].upper()
        up = ch.upper()
        if len(up) != 1:
            up = ch
        if up != ch and up in out:
            continue
        if ch.islower() and len(ch.upper()) == 1 and ch.upper() != ch:
            key = ch.upper()
        else:
            key = ch
        if key in out:
            continue
        if b in M:
            out[key] = M[b]
        elif d[0] in out:
            out[key] = out[d[0]]
        elif b in out:
            out[key] = out[b]
    alias = {
        "Ø": "O",
        "Ð": "D",
        "Đ": "D",
        "Þ": "P",
        "Ł": "L",
        "Ħ": "H",
        "Ŧ": "T",
        "Ŋ": "N",
        "Ĳ": "I",
        "ß": None,
        "ΐ": "Ι",
        "ΰ": "Υ",
        "¢": "C",
        "§": "S",
        "©": "C",
        "®": "R",
        "Ŀ": "L",
        "Ђ": "D",
    }
    for k, v in alias.items():
        if v and k not in out:
            out[k] = M[v] if v in M else out[v]
    return out


def emit(name, h, t, base):
    o = f"pub static {name}: &[GlyphDef] = &[\n"
    for ch in sorted(t, key=ord):
        if ord(ch) < 128 or ch in base:
            continue
        rows = t[ch]
        assert len(rows) == h and len({len(r) for r in rows}) == 1, (ch, rows)
        w = len(rows[0])
        o += f"    ('\\u{{{ord(ch):x}}}', {w}, \"{''.join(rows)}\"),\n"
    return o + "];\n"


gout, miss = build_glyph()
mout = build_mote(gout)
print("no composition for:", "".join(miss))
text = "//! Generated by scripts/gen-font-ext.py (non-ASCII glyphs); do not edit.\n\nuse super::fonts_data::GlyphDef;\n\n"
text += emit("GLYPH_EXT", GH, gout, G0) + "\n" + emit("MOTE_EXT", MH, mout, M0)
Path(OUT).write_text(text)
print(len(gout), len(mout))
if os.environ.get("PREVIEW"):
    for ch in os.environ["PREVIEW"]:
        t = gout.get(ch)
        print(
            ch,
            "\n".join(r.replace("0", ".").replace("1", "#") for r in t) if t else None,
        )
