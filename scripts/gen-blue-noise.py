#!/usr/bin/env python3
"""Generates app/assets/blue_noise_64.bin: a 64x64 blue-noise threshold texture (4096 bytes, row
major), made here from scratch with the void-and-cluster method (R. Ulichney, 1993), Gaussian
sigma 1.5 on a torus, fixed seed. Rank r (0..4095) is stored as r >> 4, so every level 0..255
occurs 16 times. No third-party texture is used. Run: python3 scripts/gen-blue-noise.py"""

import math
import pathlib
import random

N = 64
SIG = 1.5
R = 6
K = [
    [math.exp(-(dx * dx + dy * dy) / (2 * SIG * SIG)) for dx in range(-R, R + 1)]
    for dy in range(-R, R + 1)
]
energy = [0.0] * (N * N)


def splat(i, s):
    y, x = divmod(i, N)
    for dy in range(-R, R + 1):
        row = ((y + dy) % N) * N
        k = K[dy + R]
        for dx in range(-R, R + 1):
            energy[row + (x + dx) % N] += s * k[dx + R]


rng = random.Random(1993)
ones = set(rng.sample(range(N * N), N * N // 10))
for i in ones:
    splat(i, 1.0)


def tightest():
    return max(ones, key=lambda i: (energy[i], -i))


def largest_void():
    return min((i for i in range(N * N) if i not in ones), key=lambda i: (energy[i], i))


while True:
    c = tightest()
    ones.discard(c)
    splat(c, -1.0)
    v = largest_void()
    ones.add(v)
    splat(v, 1.0)
    if v == c:
        break

rank = [0] * (N * N)
base = set(ones)
n1 = len(ones)
r = n1
while ones:
    r -= 1
    c = tightest()
    ones.discard(c)
    splat(c, -1.0)
    rank[c] = r
ones = set(base)
energy[:] = [0.0] * (N * N)
for i in ones:
    splat(i, 1.0)
r = n1
while len(ones) < N * N:
    v = largest_void()
    rank[v] = r
    r += 1
    ones.add(v)
    splat(v, 1.0)
out = bytes(x >> 4 for x in rank)
p = pathlib.Path(__file__).resolve().parent.parent / "app/assets/blue_noise_64.bin"
p.write_bytes(out)
print(p, len(out))
