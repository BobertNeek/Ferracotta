#!/usr/bin/env python3
"""Pack art/studio.png into crates/ferracotta/icons/studio.ico.

Normal Cargo builds use the checked-in ICO directly. Run this script after
updating art/studio.png:
    python scripts/pack_studio_icon.py
"""
from io import BytesIO
from pathlib import Path
import struct
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "art" / "studio.png"
DST = ROOT / "crates" / "ferracotta" / "icons" / "studio.ico"
SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]


def render_frame(source: Image.Image, size: int) -> bytes:
    # Premultiplied resampling keeps transparent edges free of dark or colored halos.
    resized = source.convert("RGBa").resize((size, size), resample=Image.Resampling.LANCZOS).convert("RGBA")
    if size <= 48:
        rgb = resized.convert("RGB").filter(ImageFilter.UnsharpMask(radius=0.8, percent=95, threshold=2))
        alpha = resized.getchannel("A")
        resized = Image.merge("RGBA", (*rgb.split(), alpha))
    buf = BytesIO()
    resized.save(buf, format="PNG", optimize=True)
    return buf.getvalue()


def main() -> None:
    source = Image.open(SRC).convert("RGBA")
    if source.width != source.height:
        raise SystemExit(f"Expected square source image, got {source.width}x{source.height}")

    frames = [render_frame(source, size) for size in SIZES]
    header = bytearray(struct.pack("<HHH", 0, 1, len(SIZES)))
    offset = 6 + 16 * len(SIZES)
    entries = bytearray()
    for size, data in zip(SIZES, frames):
        dim = 0 if size == 256 else size
        entries.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset))
        offset += len(data)

    DST.parent.mkdir(parents=True, exist_ok=True)
    DST.write_bytes(bytes(header) + bytes(entries) + b"".join(frames))
    print(f"Wrote {DST} ({DST.stat().st_size} bytes, {len(SIZES)} PNG frames)")


if __name__ == "__main__":
    main()
