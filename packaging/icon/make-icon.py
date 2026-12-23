#!/usr/bin/env python3
"""Writes AppIcon.svg, and AppIcon-small.svg for the images of 16 and 32 pixels.

scripts/make-icon.sh runs this and makes the other icon files from them.
"""
import math
from pathlib import Path

YELLOW = "#ffb800"
DARK = "#2f6fe0"
PALE = "#9dbff5"


def polygon(points):
    return "M" + "L".join(f"{x:.2f},{y:.2f}" for x, y in points) + "Z"


def tile():
    """A superellipse with exponent 5."""
    def axis(value):
        return 512 + 412 * math.copysign(abs(value) ** 0.4, value)
    angles = [2 * math.pi * i / 200 for i in range(200)]
    return polygon([(axis(math.cos(t)), axis(math.sin(t))) for t in angles])


def lines(rows, stroke):
    return [f'<path d="M{x1},{y}H{x2}" stroke="{color}" stroke-width="{stroke}" stroke-linecap="round"/>' for x1, x2, y, color in rows]


def icon(floor_shadow, sheet, radius, hash_at, hash_size, hash_stroke, rows, row_stroke):
    x, y, width, height = sheet
    hx, hy = hash_at
    s = hash_size
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">',
        "<defs>",
        f'<path id="tile" d="{tile()}"/>',
        '<clipPath id="in-tile"><use href="#tile"/></clipPath>',
        '<linearGradient id="blue" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3f9bff"/><stop offset="1" stop-color="#0a46d8"/></linearGradient>',
        '<linearGradient id="shine" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".55"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/></linearGradient>',
        '<linearGradient id="paper" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#dbe8ff"/></linearGradient>',
        '<filter id="blur-12" x="-20%" y="-20%" width="140%" height="140%" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="12"/></filter>',
        '<filter id="blur-16" x="-50%" y="-150%" width="200%" height="400%" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="16"/></filter>',
        "</defs>",
        '<use href="#tile" y="12" fill="#000" fill-opacity=".28" filter="url(#blur-12)"/>',
        '<use href="#tile" fill="url(#blue)"/>',
        '<g clip-path="url(#in-tile)">',
    ]
    if floor_shadow:
        parts.append('<ellipse cx="512" cy="826" rx="230" ry="34" fill="#04237e" fill-opacity=".45" filter="url(#blur-16)"/>')
    parts.append(f'<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="{radius}" fill="url(#paper)"/>')
    # The number sign that starts a heading.
    parts.append(f'<path d="M{hx + s * .36:.1f},{hy}L{hx + s * .20:.1f},{hy + s}M{hx + s * .80:.1f},{hy}L{hx + s * .64:.1f},{hy + s}'
                 f'M{hx + s * .06:.1f},{hy + s * .31:.1f}H{hx + s:.1f}M{hx},{hy + s * .69:.1f}H{hx + s * .94:.1f}" '
                 f'fill="none" stroke="{YELLOW}" stroke-width="{hash_stroke}" stroke-linecap="round"/>')
    parts += lines(rows, row_stroke)
    parts += ["</g>", '<use href="#tile" fill="none" stroke="url(#shine)" stroke-width="4"/>', "</svg>"]
    return "\n".join(parts) + "\n"


folder = Path(__file__).parent
(folder / "AppIcon.svg").write_text(icon(
    floor_shadow=True, sheet=(290, 208, 444, 596), radius=44,
    hash_at=(352, 282), hash_size=132, hash_stroke=30,
    rows=[(546, 666, 348, DARK), (366, 658, 508, PALE), (366, 658, 588, PALE), (366, 540, 668, PALE)], row_stroke=34))
(folder / "AppIcon-small.svg").write_text(icon(
    floor_shadow=False, sheet=(250, 180, 524, 664), radius=56,
    hash_at=(352, 262), hash_size=320, hash_stroke=68,
    rows=[(356, 668, 716, DARK)], row_stroke=66))
