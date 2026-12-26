"""Generate VT3S HUB desktop/window ICO from the provided blue-gray tile reference.

Input: assets/icon_tile_ref.png (the 110x95 blue-gray tile with a small window
icon and 'VT3S HUB' text). We upscale the tile into a 256x256 square with
rounded corners so Windows uses the exact reference artwork at every size.
"""
import hashlib, io, struct
from pathlib import Path
from PIL import Image, ImageDraw

ASSETS = Path(__file__).resolve().parent
REF = ASSETS / "icon_tile_ref.png"
ICO = ASSETS / "icon.ico"
RGBA = ASSETS / "icon_256.rgba"
CHECK = ASSETS / "icon_check.png"

SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def build_256() -> Image.Image:
    src = Image.open(REF).convert("RGBA")
    # tile interior is (8,8)..(118,103) => 110x95
    tile = src.crop((8, 8, 118, 103))
    # place into a 256x256 rounded square preserving aspect ratio
    S = 256
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    scale = min((S - 16) / tile.width, (S - 16) / tile.height)
    tw, th = int(round(tile.width * scale)), int(round(tile.height * scale))
    big = tile.resize((tw, th), Image.Resampling.LANCZOS)
    x0 = (S - tw) // 2
    y0 = (S - th) // 2
    # rounded mask with 24px radius for Windows tile look
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle((4, 4, S - 5, S - 5), radius=26, fill=255)
    im.paste(big, (x0, y0), big)
    # apply rounded corners to composed tile
    alpha = im.getchannel("A")
    from PIL import ImageChops
    im.putalpha(ImageChops.darker(alpha, mask))
    return im


def encode_png(im: Image.Image) -> bytes:
    buf = io.BytesIO()
    im.save(buf, format="PNG", optimize=True)
    return buf.getvalue()


def main():
    base = build_256()
    base.save(CHECK)
    RGBA.write_bytes(base.tobytes())
    frames = [base.resize((s, s), Image.Resampling.LANCZOS) if s != 256 else base for s in SIZES]
    pngs = [encode_png(f) for f in frames]
    header = struct.pack("<HHH", 0, 1, len(SIZES))
    offset = 6 + 16 * len(SIZES)
    entries = []
    for size, data in zip(SIZES, pngs):
        w = 0 if size == 256 else size
        entries.append(struct.pack("<BBBBHHII", w, w, 0, 0, 1, 32, len(data), offset))
        offset += len(data)
    ICO.write_bytes(header + b"".join(entries) + b"".join(pngs))
    print(f"{ICO.name}: {ICO.stat().st_size} bytes, frames={len(SIZES)}, "
          f"sha256={hashlib.sha256(ICO.read_bytes()).hexdigest()[:16]}")
    print(f"{RGBA.name}: {RGBA.stat().st_size} bytes")


if __name__ == "__main__":
    main()
