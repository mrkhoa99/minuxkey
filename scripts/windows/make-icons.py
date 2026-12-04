#!/usr/bin/env python3
"""Draws MinuxKey's Windows icons (specs/012-windows-input-method, R9).

Writes into crates/minuxkey-windows/res/:
- vi.ico, en.ico (16 and 32 px): the input-mode icons, white letters on a dark rounded square,
  like the macOS menu-bar icon;
- leaf.ico (16 to 256 px): the keyboard's own icon (Settings' keyboard list, the Win+Space list)
  and the installer's icon in Explorer (specs/013-windows-installer), the bamboo leaf of the macOS
  input source and the README logo. No letters, so it never looks like a mode. Explorer's Medium,
  Large and Extra large views need 48, 96 and 256 px.

Uses only the Python
standard library (an .ico file is a small header plus uncompressed 32-bit BMP images), so
nobody needs image tools to rebuild them. The .ico files are committed; run this again only
to change the design:

    python3 scripts/windows/make-icons.py
"""

import math
import struct
import zlib
from pathlib import Path

# 5x7 pixel letters ("#" = ink). Only the four letters MinuxKey needs.
FONT = {
    "V": ["#...#", "#...#", "#...#", "#...#", ".#.#.", ".#.#.", "..#.."],
    "I": ["###", ".#.", ".#.", ".#.", ".#.", ".#.", "###"],
    "E": ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
    "N": ["#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", "#...#"],
}
BACKGROUND = (0x30, 0x30, 0x30, 0xFF)  # RGBA: dark grey, opaque
INK = (0xFF, 0xFF, 0xFF, 0xFF)  # white
CLEAR = (0, 0, 0, 0)


def draw(text: str, size: int) -> list[list[tuple[int, int, int, int]]]:
    """Returns size x size RGBA pixels, row 0 at the top."""
    scale = size // 16  # 1 at 16 px, 2 at 32 px
    radius = 3 * scale
    pixels = [[CLEAR] * size for _ in range(size)]
    # Rounded square: every pixel except the corners outside a circle of `radius`.
    for y in range(size):
        for x in range(size):
            cx = min(max(x, radius), size - 1 - radius)
            cy = min(max(y, radius), size - 1 - radius)
            if (x - cx) ** 2 + (y - cy) ** 2 <= radius * radius:
                pixels[y][x] = BACKGROUND
    # Letters, one blank column apart, centred.
    glyphs = [FONT[c] for c in text]
    width = (sum(len(g[0]) for g in glyphs) + len(glyphs) - 1) * scale
    height = 7 * scale
    left = (size - width) // 2
    top = (size - height) // 2
    for glyph in glyphs:
        for gy, row in enumerate(glyph):
            for gx, cell in enumerate(row):
                if cell == "#":
                    for dy in range(scale):
                        for dx in range(scale):
                            pixels[top + gy * scale + dy][left + gx * scale + dx] = INK
        left += (len(glyph[0]) + 1) * scale
    return pixels


# The bamboo leaf, the same geometry as scripts/macos/make-icons.py (a 16-unit square, y up): drawn
# along the x-axis (base at 0, tip at LEAF_LENGTH), moved by (2.6, 2.0) and turned 45 degrees.
LEAF_LENGTH, LEAF_WIDTH = 17.0, 2.7
# Bamboo greens along the leaf (deep at the base, light at the tip), and the stem's color.
LEAF_STOPS = [(0.0, (0x2E, 0x7D, 0x32)), (0.6, (0x43, 0xA0, 0x47)), (1.0, (0x9C, 0xCC, 0x65))]
STEM = (0x6D, 0x8B, 0x3A)


def _leaf_half_width(u: float) -> float:
    """Half the leaf's width at distance u from the base: the upper cubic curve of the outline."""
    length, width = LEAF_LENGTH, LEAF_WIDTH
    # Control points of the upper curve: (0,0) (0.22L,W) (0.55L,0.85W) (L,0). Its x grows with t,
    # so find t for x = u by bisection, then return y(t).
    xs = (0.0, 0.22 * length, 0.55 * length, length)
    ys = (0.0, width, 0.85 * width, 0.0)

    def at(points, t):
        a, b, c, d = points
        return (1 - t) ** 3 * a + 3 * (1 - t) ** 2 * t * b + 3 * (1 - t) * t**2 * c + t**3 * d

    lo, hi = 0.0, 1.0
    for _ in range(30):
        mid = (lo + hi) / 2
        if at(xs, mid) < u:
            lo = mid
        else:
            hi = mid
    return at(ys, (lo + hi) / 2)


def _gradient(u: float) -> tuple[int, int, int]:
    t = min(max(u / LEAF_LENGTH, 0.0), 1.0)
    for (t0, c0), (t1, c1) in zip(LEAF_STOPS, LEAF_STOPS[1:]):
        if t <= t1:
            k = (t - t0) / (t1 - t0)
            return tuple(round(a + (b - a) * k) for a, b in zip(c0, c1))
    return LEAF_STOPS[-1][1]


def _leaf_sample(x: float, y: float):
    """The leaf's color at point (x, y) of the 16-unit square, or None outside it."""
    # Undo the placement: move back by (2.6, 2.0), then turn by -45 degrees.
    dx, dy = x - 2.6, y - 2.0
    c = s = math.sqrt(0.5)
    u, v = c * dx + s * dy, -s * dx + c * dy
    length = LEAF_LENGTH
    if 0.0 <= u <= length and abs(v) <= _leaf_half_width(u):
        # The midrib: a thin wedge from the base towards the tip, cut out of the blade.
        if 0.08 * length <= u <= 0.86 * length:
            if abs(v) <= 0.28 * (0.86 * length - u) / (0.78 * length):
                return None
        return _gradient(u)
    # The stem: a 0.9-wide line from (-1.6, 0) to (0.4, 0) with round ends.
    nearest = min(max(u, -1.6), 0.4)
    if math.hypot(u - nearest, v) <= 0.45:
        return STEM
    return None


def draw_leaf(size: int) -> list[list[tuple[int, int, int, int]]]:
    """The leaf on a transparent size x size image, smoothed with 4x4 samples per pixel."""
    scale = size / 16
    n = 4
    pixels = []
    for py in range(size):
        row = []
        for px in range(size):
            hits = []
            for sy in range(n):
                for sx in range(n):
                    x = (px + (sx + 0.5) / n) / scale
                    y = 16 - (py + (sy + 0.5) / n) / scale  # rows go down, the drawing's y goes up
                    color = _leaf_sample(x, y)
                    if color is not None:
                        hits.append(color)
            if hits:
                r, g, b = (round(sum(ch) / len(hits)) for ch in zip(*hits))
                row.append((r, g, b, round(255 * len(hits) / (n * n))))
            else:
                row.append(CLEAR)
        pixels.append(row)
    return pixels


def bmp(pixels: list[list[tuple[int, int, int, int]]]) -> bytes:
    """The image as an .ico entry: a BITMAPINFOHEADER, BGRA rows bottom-up, then the AND mask."""
    size = len(pixels)
    # Height is doubled in an .ico entry: colour image plus the 1-bit transparency (AND) mask.
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    colours = b"".join(
        bytes((b, g, r, a)) for row in reversed(pixels) for (r, g, b, a) in row
    )
    mask_row = ((size + 31) // 32) * 4  # rows are padded to 4 bytes
    mask = bytearray()
    for row in reversed(pixels):
        bits = bytearray(mask_row)
        for x, (_, _, _, a) in enumerate(row):
            if a == 0:
                bits[x // 8] |= 0x80 >> (x % 8)
        mask += bits
    return header + colours + bytes(mask)


def png(pixels: list[list[tuple[int, int, int, int]]]) -> bytes:
    """The image as a PNG file. An .ico entry may be a PNG instead of a BMP (Windows Vista and
    later); for the large sizes it is a fraction of the size."""
    size = len(pixels)

    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    raw = b"".join(b"\0" + bytes(c for pixel in row for c in pixel) for row in pixels)
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)  # 8-bit RGBA
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")


LEAF_SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)
PNG_FROM = 64  # sizes from here on are stored as PNG; the small ones stay BMP, like 012's
MODE_SIZES = (16, 32)  # the letters are drawn on a 16-px grid, so only whole multiples


def ico(text: str) -> bytes:
    draw_one = draw_leaf if text == "leaf" else (lambda size: draw(text, size))
    sizes = LEAF_SIZES if text == "leaf" else MODE_SIZES
    images = [(png if size >= PNG_FROM else bmp)(draw_one(size)) for size in sizes]
    out = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    for size, image in zip(sizes, images):
        # The directory stores sizes in one byte: 0 means 256.
        out += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(image), offset)
        offset += len(image)
    return out + b"".join(images)


def main() -> None:
    res = Path(__file__).resolve().parents[2] / "crates" / "minuxkey-windows" / "res"
    res.mkdir(parents=True, exist_ok=True)
    for name, text in (("leaf.ico", "leaf"), ("vi.ico", "VI"), ("en.ico", "EN")):
        (res / name).write_bytes(ico(text))
        print(res / name)


if __name__ == "__main__":
    main()
