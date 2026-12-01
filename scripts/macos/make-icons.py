#!/usr/bin/env python3
"""Draws MinuxKey's menu-bar icons ("VI", "EN") as tiny vector PDFs, then converts them to TIFF
with macOS's `sips`. Run once after changing the design; the TIFFs are committed.

Usage: scripts/macos/make-icons.py   (from the repository root, on macOS)
"""
import pathlib
import subprocess
import tempfile

OUT = pathlib.Path("crates/minuxkey-macos/bundle/Resources")


def pdf(label: str) -> bytes:
    """A 22x16 pt page with `label` in bold, black on transparent (a template image)."""
    content = f"BT /F1 10 Tf 2.5 4.2 Td ({label}) Tj ET".encode()
    objects = [
        b"<</Type/Catalog/Pages 2 0 R>>",
        b"<</Type/Pages/Kids[3 0 R]/Count 1>>",
        b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 22 16]/Contents 4 0 R"
        b"/Resources<</Font<</F1 5 0 R>>>>>>",
        b"<</Length %d>>stream\n" % len(content) + content + b"\nendstream",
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


with tempfile.TemporaryDirectory() as tmp:
    for name, label in [("vi", "VI"), ("en", "EN")]:
        source = pathlib.Path(tmp) / f"{name}.pdf"
        source.write_bytes(pdf(label))
        target = OUT / f"{name}.tiff"
        # Render the vector PDF at 2x (44x32 px) and mark it 144 dpi, so it shows at 22x16 pt
        # and stays sharp on Retina menu bars.
        subprocess.run(
            ["sips", "-s", "format", "tiff", "-z", "32", "44",
             "-s", "dpiWidth", "144", "-s", "dpiHeight", "144", str(source), "--out", str(target)],
            check=True, capture_output=True,
        )
        print(f"wrote {target}")
