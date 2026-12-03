#!/usr/bin/env python3
"""Draws MinuxKey's Windows input-mode icons, VI and EN (specs/012-windows-input-method, R9).

Writes crates/minuxkey-windows/res/vi.ico and en.ico, each with a 16x16 and a 32x32 image:
white letters on a dark rounded square, like the macOS menu-bar icon. Uses only the Python
standard library (an .ico file is a small header plus uncompressed 32-bit BMP images), so
nobody needs image tools to rebuild them. The .ico files are committed; run this again only
to change the design:

    python3 scripts/windows/make-icons.py
"""

import struct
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


def ico(text: str) -> bytes:
    images = [bmp(draw(text, size)) for size in (16, 32)]
    out = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    for size, image in zip((16, 32), images):
        out += struct.pack("<BBBBHHII", size, size, 0, 0, 1, 32, len(image), offset)
        offset += len(image)
    return out + b"".join(images)


def main() -> None:
    res = Path(__file__).resolve().parents[2] / "crates" / "minuxkey-windows" / "res"
    res.mkdir(parents=True, exist_ok=True)
    for name, text in (("vi.ico", "VI"), ("en.ico", "EN")):
        (res / name).write_bytes(ico(text))
        print(res / name)


if __name__ == "__main__":
    main()
