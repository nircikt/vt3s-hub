"""Extract the 256x256 frame of assets/icon.ico as raw top-down RGBA."""

import hashlib
import io
import struct
from pathlib import Path

from PIL import Image

ASSETS = Path(__file__).resolve().parent
ICO = ASSETS / "icon.ico"
OUT = ASSETS / "icon_256.rgba"


def find_256_frame(ico_bytes: bytes) -> bytes:
    reserved, kind, count = struct.unpack_from("<HHH", ico_bytes, 0)
    if reserved != 0 or kind != 1:
        raise ValueError(f"unexpected ICONDIR: reserved={reserved} type={kind}")
    for i in range(count):
        w, h, _cc, _r, _planes, _bits, size, offset = struct.unpack_from(
            "<BBBBHHII", ico_bytes, 6 + 16 * i
        )
        with Image.open(io.BytesIO(ico_bytes[offset : offset + size])) as im:
            if im.size == (256, 256):
                rgba = im.convert("RGBA")
                return rgba.tobytes()
    raise ValueError("no 256x256 frame in icon.ico")


def main() -> None:
    rgba = find_256_frame(ICO.read_bytes())
    OUT.write_bytes(rgba)
    print(f"{OUT.name}: {len(rgba)} bytes, sha256={hashlib.sha256(rgba).hexdigest()[:16]}")
    assert len(rgba) == 256 * 256 * 4


if __name__ == "__main__":
    main()
