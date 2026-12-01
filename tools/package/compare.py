#!/usr/bin/env python3
"""Score frame dumps against the golden images by the rule of
rust/crates/mds-app/tests/frame_dump.rs (LIMITS, overlay and score copied from there).

Usage: compare.py [--mme] <dump dir> <golden dir> <stem> <frame>...
Prints one line per frame as the test does and exits 1 when a frame fails the rule.
"""

import struct
import sys
import zlib
from pathlib import Path

W, H = 640, 360
TOLERANCE, MIN_CLOSE, MAX_DIFF = 4, 0.9999, 48


def read_png(path):
    """8-bit RGBA, not interlaced: the PNGs mds-app and the C++ app write."""
    data = Path(path).read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"{path}: not a PNG"
    pos, idat, ihdr = 8, b"", None
    while pos < len(data):
        n, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            ihdr = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat += body
        pos += 12 + n
    w, h, depth, color, _, _, interlace = ihdr
    assert (w, h, depth, color, interlace) == (W, H, 8, 6, 0), f"{path}: {ihdr}"
    raw, stride, bpp = zlib.decompress(idat), W * 4, 4
    out, prev = bytearray(), bytearray(stride)
    for y in range(H):
        f, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = line[i - bpp] if i >= bpp else 0
            b, c = prev[i], prev[i - bpp] if i >= bpp else 0
            if f == 1:
                line[i] = (line[i] + a) & 255
            elif f == 2:
                line[i] = (line[i] + b) & 255
            elif f == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        out += line
        prev = line
    return out


def overlay(x, y):
    """The ground line and the bone axis the C++ app draws besides the models."""
    return 320 <= y <= 321 or (x == 320 and y <= 273)


def score(px, gold):
    n = close = mx = total = 0
    for i in range(W * H):
        if overlay(i % W, i // W):
            continue
        d = max(abs(px[i * 4 + c] - gold[i * 4 + c]) for c in range(3))
        n += 1
        close += d <= TOLERANCE
        mx = max(mx, d)
        total += d
    return n, close / n, mx, total / n


def pixel_diff(a, i, b, j):
    return max(abs(a[i * 4 + c] - b[j * 4 + c]) for c in range(3))


def score_mme(px, gold, overlay):
    """Use the 0.995 close-pixel floor and flat-area rule of tests/app_mme/main.rs."""
    n = close = flats = 0
    for i in range(W * H):
        if overlay[i * 4:i * 4 + 3] != b"\xff\xff\xff":
            continue
        n += 1
        if pixel_diff(px, i, gold, i) <= TOLERANCE:
            close += 1
            continue
        x, y = i % W, i // W
        flats += all(pixel_diff(gold, i, gold, ny * W + nx) <= TOLERANCE
                     for ny in range(max(0, y - 1), min(H, y + 2))
                     for nx in range(max(0, x - 1), min(W, x + 2)))
    return n, close / n, flats


def main():
    args = sys.argv[1:]
    mme = args[:1] == ["--mme"]
    dump, golden, stem, *frames = args[1:] if mme else args
    mask = read_png(Path(golden) / "offscreen-0.png") if mme else None
    ok = True
    for f in frames:
        px = read_png(Path(dump) / f"{stem}-{f}.png")
        gold = read_png(Path(golden) / f"{stem}-{f}.png")
        if mme:
            n, close, flats = score_mme(px, gold, mask)
            good = close >= 0.995 and flats == 0
            ok &= good
            print(f"frame {f}: {n} px, within {TOLERANCE} {close:.5f}, flat {flats}"
                  f" {'pass' if good else 'FAIL'}")
            continue
        n, close, mx, mean = score(px, gold)
        good = close >= MIN_CLOSE and mx <= MAX_DIFF
        ok &= good
        print(f"frame {f}: {n} px, within {TOLERANCE} {close:.5f}, max {mx}, mean {mean:.4f}"
              f" {'pass' if good else 'FAIL'}")
    result = 'pass' if ok else 'FAIL'
    if mme:
        print(f"MME golden rule (within {TOLERANCE} >= 0.995, flat == 0): {result}")
    else:
        print(f"golden rule (within {TOLERANCE} >= {MIN_CLOSE}, max <= {MAX_DIFF}): {result}")
    sys.exit(0 if ok else 1)


main()
