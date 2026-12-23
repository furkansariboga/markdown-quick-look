#!/usr/bin/env python3
"""Draws case.png, so that the picture in the samples is our own work."""
import struct, zlib
from pathlib import Path

W, H = 560, 220
def pixel(x, y):
    if 150 <= x < 410 and 40 <= y < 180:
        if (x - 200) ** 2 + (y - 110) ** 2 < 900: return (255, 210, 60)
        if 270 <= x < 380 and (y // 14) % 2 and 70 <= y < 150: return (143, 182, 247)
        return (47, 125, 225)
    return (207 + x // 16, 225, 255 - y // 16)
rows = b"".join(b"\0" + b"".join(bytes(pixel(x, y)) for x in range(W)) for y in range(H))
def chunk(kind, data): return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
Path(__file__).with_name("case.png").write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">2I5B", W, H, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))
