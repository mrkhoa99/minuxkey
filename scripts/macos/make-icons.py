#!/usr/bin/env python3
"""Draws MinuxKey's menu-bar icons as tiny vector PDFs, then converts them to TIFF with macOS's
`sips`. Run once after changing the design; the TIFFs are committed.

- `vi.tiff`, `en.tiff`: MinuxKey's own status icon, Vietnamese on / off ("VI" / "EN").
- `leaf.tiff`: the input source's icon, a bamboo leaf. No letters, so it can never be mistaken
  for the on/off mode; bamboo (cây tre) is a symbol of Vietnam.

These three are black on transparent: macOS draws them as *template* images in the menu bar's
color.

- `AppIcon.icns`: the app icon (About box, Finder): the same leaf in color on a light rounded
  square, the shape macOS gives app icons. Built with `iconutil` from PNGs of every size.

It also writes `docs/images/minuxkey-leaf.svg`, the same leaf in color, for the README.

Usage: scripts/macos/make-icons.py   (from the repository root, on macOS)
"""
import pathlib
import subprocess
import tempfile

OUT = pathlib.Path("crates/minuxkey-macos/bundle/Resources")


def pdf(content: str, width: int, height: int) -> bytes:
    """A one-page PDF of `width` x `height` points drawing `content` (PDF drawing operators)."""
    data = content.encode()
    objects = [
        b"<</Type/Catalog/Pages 2 0 R>>",
        b"<</Type/Pages/Kids[3 0 R]/Count 1>>",
        b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 %d %d]/Contents 4 0 R"
        b"/Resources<</Font<</F1 5 0 R>>>>>>" % (width, height),
        b"<</Length %d>>stream\n" % len(data) + data + b"\nendstream",
        b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica-Bold>>",
    ]
    out = bytearray(b"%PDF-1.4\n")
    offsets = []
    for number, body in enumerate(objects, start=1):
        offsets.append(len(out))
        out += b"%d 0 obj\n" % number + body + b"\nendobj\n"
    xref = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objects) + 1)
    for offset in offsets:
        out += b"%010d 00000 n \n" % offset
    out += b"trailer\n<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n" % (len(objects) + 1, xref)
    return bytes(out)


def label(text: str) -> str:
    """Bold text for the 22x16 pt status icons."""
    return f"BT /F1 10 Tf 2.5 4.2 Td ({text}) Tj ET"


# The leaf's shape, shared by the menu-bar icon (PDF) and the README logo (SVG): drawn along the
# x-axis, base at 0, tip at LEAF_LENGTH.
LEAF_LENGTH, LEAF_WIDTH = 17.0, 2.7


def bamboo_leaf() -> str:
    """A bamboo leaf on the diagonal of a 16x16 pt square, with a cut-out midrib and a short stem.

    The leaf is drawn along the x-axis (base at 0, tip at 17) and then rotated 45 degrees with the
    `cm` (transformation matrix) operator. The midrib is a thin wedge inside the leaf; filling
    with the even-odd rule (`f*`) turns that overlap into a transparent cut-out.
    """
    length, width = LEAF_LENGTH, LEAF_WIDTH
    leaf = (
        f"0 0 m {length * 0.22} {width} {length * 0.55} {width * 0.85} {length} 0 c "
        f"{length * 0.55} {-width * 0.85} {length * 0.22} {-width} 0 0 c h "
    )
    midrib = f"{length * 0.08} -0.28 m {length * 0.86} 0 l {length * 0.08} 0.28 l h "
    stem = "0.9 w -1.6 0 m 0.4 0 l S"
    cos45 = sin45 = 0.7071
    return f"q {cos45} {sin45} {-sin45} {cos45} 2.6 2.0 cm {leaf}{midrib}f* {stem} Q"


def leaf_svg() -> str:
    """The same bamboo leaf as an SVG logo in bamboo greens (light at the tip, deep at the base)."""
    length, width = LEAF_LENGTH, LEAF_WIDTH
    leaf = (
        f"M0 0 C{length * 0.22} {width} {length * 0.55} {width * 0.85} {length} 0 "
        f"C{length * 0.55} {-width * 0.85} {length * 0.22} {-width} 0 0Z"
    )
    midrib = f"M{length * 0.08} -0.28 L{length * 0.86} 0 L{length * 0.08} 0.28Z"
    # SVG's y-axis points down and PDF's points up: flip the page, then place the leaf exactly as
    # in the PDF (translate, then rotate 45 degrees).
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" role="img" aria-label="MinuxKey: a bamboo leaf">
  <title>MinuxKey</title>
  <defs>
    <linearGradient id="leaf" x1="0" y1="0" x2="{length}" y2="0" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="#2E7D32"/>
      <stop offset="0.6" stop-color="#43A047"/>
      <stop offset="1" stop-color="#9CCC65"/>
    </linearGradient>
  </defs>
  <g transform="translate(0 16) scale(1 -1) translate(2.6 2) rotate(45)">
    <path d="M-1.6 0 L0.4 0" stroke="#6D8B3A" stroke-width="0.9" stroke-linecap="round"/>
    <path d="{leaf} {midrib}" fill="url(#leaf)" fill-rule="evenodd"/>
  </g>
</svg>
"""


def rounded_square(x: float, size: float, radius: float) -> str:
    """A square from (x, x) with rounded corners, as a PDF path (Bézier quarter circles)."""
    k = radius * 0.5523  # control-point distance that makes a Bézier curve a quarter circle
    a, b = x, x + size
    return (
        f"{a + radius} {a} m {b - radius} {a} l {b - radius + k} {a} {b} {a + radius - k} {b} {a + radius} c "
        f"{b} {b - radius} l {b} {b - radius + k} {b - radius + k} {b} {b - radius} {b} c "
        f"{a + radius} {b} l {a + radius - k} {b} {a} {b - radius + k} {a} {b - radius} c "
        f"{a} {a + radius} l {a} {a + radius - k} {a + radius - k} {a} {a + radius} {a} c h "
    )


def app_icon() -> str:
    """The app icon on a 1024 pt page: a light rounded square (macOS's 824 pt icon grid) and the
    leaf in its middle green, scaled up from its 16 pt square with `cm`."""
    background = f"0.953 0.973 0.933 rg {rounded_square(100, 824, 185)}f "
    border = f"0.78 0.85 0.74 RG 4 w {rounded_square(102, 820, 183)}S "
    scale, offset = 640 / 16, 192
    # `rg` / `RG` set the fill / stroke color (RGB 0–1): leaf #43A047, stem #6D8B3A.
    # `1 J`: round line ends, so the stem ends like the SVG logo's.
    leaf = f"q {scale} 0 0 {scale} {offset} {offset} cm 1 J 0.263 0.627 0.278 rg 0.427 0.545 0.227 RG {bamboo_leaf()} Q"
    return background + border + leaf


# name → (drawing, width pt, height pt)
ICONS = {
    "vi": (label("VI"), 22, 16),
    "en": (label("EN"), 22, 16),
    "leaf": (bamboo_leaf(), 16, 16),
}

with tempfile.TemporaryDirectory() as tmp:
    for name, (content, width, height) in ICONS.items():
        source = pathlib.Path(tmp) / f"{name}.pdf"
        source.write_bytes(pdf(content, width, height))
        target = OUT / f"{name}.tiff"
        # Render the vector PDF at 2x and mark it 144 dpi, so it shows at its size in points and
        # stays sharp on Retina menu bars.
        subprocess.run(
            ["sips", "-s", "format", "tiff", "-z", str(height * 2), str(width * 2),
             "-s", "dpiWidth", "144", "-s", "dpiHeight", "144", str(source), "--out", str(target)],
            check=True, capture_output=True,
        )
        print(f"wrote {target}")

svg = pathlib.Path("docs/images/minuxkey-leaf.svg")
svg.parent.mkdir(parents=True, exist_ok=True)
svg.write_text(leaf_svg())
print(f"wrote {svg}")

# The app icon: one PNG per size macOS asks for, named as `iconutil` expects, then one .icns.
with tempfile.TemporaryDirectory() as tmp:
    source = pathlib.Path(tmp) / "AppIcon.pdf"
    source.write_bytes(pdf(app_icon(), 1024, 1024))
    iconset = pathlib.Path(tmp) / "AppIcon.iconset"
    iconset.mkdir()
    for points in (16, 32, 128, 256, 512):
        for scale, suffix in ((1, ""), (2, "@2x")):
            pixels = points * scale
            png = iconset / f"icon_{points}x{points}{suffix}.png"
            subprocess.run(
                ["sips", "-s", "format", "png", "-z", str(pixels), str(pixels), str(source),
                 "--out", str(png)],
                check=True, capture_output=True,
            )
    target = OUT / "AppIcon.icns"
    subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(target)], check=True)
    print(f"wrote {target}")
