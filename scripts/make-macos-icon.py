#!/usr/bin/env python3
"""Generate the macOS application icon (chinese-mahjong.icns).

The icon is derived from the artwork already in this repository, so no new
branding is introduced:

* 16, 32, 64, 128 and 256 px: the PNG images stored in the Windows icon
  ``crates/mahjong-app/resources/chinese-mahjong.ico`` are copied unchanged.
* 512 and 1024 px: downscaled from the 1024x1024 logo ``chinese_majhong.png``,
  which is the source image the Windows icon was made from.

Only the Python standard library and Pillow are required:

    python3 -m pip install Pillow
    python3 scripts/make-macos-icon.py

Pass ``--check`` to verify that the committed .icns matches what this script
produces, without writing anything.
"""

from __future__ import annotations

import argparse
import io
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ICO = ROOT / "crates/mahjong-app/resources/chinese-mahjong.ico"
LOGO = ROOT / "chinese_majhong.png"
OUT = ROOT / "crates/mahjong-app/resources/chinese-mahjong.icns"

# icns element type -> pixel size. Includes the Retina (@2x) variants.
ICNS_TYPES = [
    (b"icp4", 16),
    (b"icp5", 32),
    (b"ic11", 32),
    (b"ic12", 64),
    (b"ic07", 128),
    (b"ic13", 256),
    (b"ic08", 256),
    (b"ic14", 512),
    (b"ic09", 512),
    (b"ic10", 1024),
]


def read_ico_pngs(path: Path) -> dict[int, bytes]:
    """Return {size: png_bytes} for every PNG-compressed image in an .ico."""
    data = path.read_bytes()
    reserved, kind, count = struct.unpack_from("<HHH", data, 0)
    if reserved != 0 or kind != 1:
        raise SystemExit(f"{path} is not an .ico file")
    images: dict[int, bytes] = {}
    for i in range(count):
        w, h, _colors, _res, _planes, _bits, size, offset = struct.unpack_from(
            "<BBBBHHII", data, 6 + 16 * i
        )
        width = w or 256
        height = h or 256
        blob = data[offset : offset + size]
        if width == height and blob.startswith(b"\x89PNG\r\n\x1a\n"):
            images[width] = blob
    return images


def png_from_logo(size: int) -> bytes:
    try:
        from PIL import Image
    except ImportError:  # pragma: no cover
        raise SystemExit("Pillow is required: python3 -m pip install Pillow")
    with Image.open(LOGO) as logo:
        logo = logo.convert("RGBA")
        if logo.size != (1024, 1024):
            raise SystemExit(f"unexpected logo size {logo.size}, expected 1024x1024")
        resized = logo if size == 1024 else logo.resize((size, size), Image.LANCZOS)
        buf = io.BytesIO()
        resized.save(buf, format="PNG", optimize=True)
        return buf.getvalue()


def build_icns() -> bytes:
    ico = read_ico_pngs(ICO)
    chunks = []
    for kind, size in ICNS_TYPES:
        if size <= 256:
            if size not in ico:
                raise SystemExit(f"{ICO} has no {size}x{size} PNG image")
            png = ico[size]
        else:
            png = png_from_logo(size)
        chunks.append(kind + struct.pack(">I", len(png) + 8) + png)
    body = b"".join(chunks)
    return b"icns" + struct.pack(">I", len(body) + 8) + body


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="compare with the committed file")
    args = parser.parse_args()

    icns = build_icns()
    if args.check:
        if OUT.exists() and OUT.read_bytes() == icns:
            print(f"{OUT.relative_to(ROOT)} is up to date")
            return 0
        print(f"{OUT.relative_to(ROOT)} differs from regenerated icon", file=sys.stderr)
        return 1
    OUT.write_bytes(icns)
    print(f"wrote {OUT.relative_to(ROOT)} ({len(icns)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
