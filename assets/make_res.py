"""Build a Win32 icon .res consumable by MSVC link.exe from assets/icon.ico.

The source ICO stores each frame as a PNG-compressed 32bpp image; link.exe's
RT_ICON resources require uncompressed BGRA DIBs (BITMAPINFOHEADER, biHeight
= 2 * icon height, bottom-up XOR + AND mask). We decode each PNG frame and
emit the canonical DIB bytes, keeping the ICO's 9 sizes/IDs intact.
"""

import hashlib
import io
import struct
from pathlib import Path

from PIL import Image

ASSETS = Path(__file__).resolve().parent
ICO = ASSETS / "icon.ico"
OUT = ASSETS / "icon.res"

RT_ICON = 3
RT_GROUP_ICON = 14


def align4(n: int) -> int:
    return (n + 3) & ~3


def dib_from_rgba(im: Image.Image) -> bytes:
    """32bpp BGRA DIB with doubled biHeight and 1bpp AND mask (all opaque)."""
    w, h = im.size
    rgba = im.convert("RGBA")
    bgra = bytearray()
    for y in range(h - 1, -1, -1):  # bottom-up rows
        row = rgba.crop((0, y, w, y + 1)).tobytes()
        for x in range(w):
            r, g, b, a = row[4 * x : 4 * x + 4]
            bgra.extend((b, g, r, a))
    header = struct.pack(
        "<IiiHHIIiiII",
        40,          # biSize
        w,           # biWidth
        h * 2,       # biHeight (XOR + AND)
        1,           # biPlanes
        32,          # biBitCount
        0,           # biCompression BI_RGB
        w * h * 4,   # biSizeImage
        0, 0, 0, 0,
    )
    mask_row_bytes = align4(w) // 8
    and_mask = bytes(mask_row_bytes * h)
    return header + bytes(bgra) + and_mask


def read_png_frames(ico_bytes: bytes):
    reserved, kind, count = struct.unpack_from("<HHH", ico_bytes, 0)
    if reserved != 0 or kind != 1:
        raise ValueError(f"unexpected ICONDIR: reserved={reserved} type={kind}")
    frames = []
    for i in range(count):
        w, h, _cc, _r, _planes, bits, size, offset = struct.unpack_from(
            "<BBBBHHII", ico_bytes, 6 + 16 * i
        )
        diameter = w if w != 0 else 256
        raw = ico_bytes[offset : offset + size]
        with Image.open(io.BytesIO(raw)) as im:
            if im.size != (diameter, diameter):
                raise ValueError(f"frame {i + 1}: entry {diameter} vs image {im.size}")
            frames.append((diameter, bits, dib_from_rgba(im)))
    return frames


def u16(v: int) -> bytes:
    return struct.pack("<H", v)


def u32(v: int) -> bytes:
    return struct.pack("<I", v)


def write_at(buf: bytearray, off: int, data: bytes) -> None:
    """Write a .res chunk without overwriting bytes already placed earlier."""
    assert off >= 0 and off + len(data) <= len(buf), f"out of bounds at {off}"
    for i, b in enumerate(data):
        if buf[off + i] != 0:
            assert b == buf[off + i], f"res overwrite conflict at {off + i}"
        buf[off + i] = b


def resource_dir(entries) -> bytes:
    """IMAGE_RESOURCE_DIRECTORY + sorted IMAGE_RESOURCE_DIRECTORY_ENTRY table.

    Each entry is (name_or_id, offset, offset_is_dir). In the .res serialization
    format CVTRES consumes, the Name/Id field carries 0x80000000 | id for both
    integer and string names (CVTRES translates it into the PE image); the
    OffsetToData field carries 0x80000000 only when pointing at a subdirectory.
    Numeric IDs without the high bit caused `CVT1107: invalid resource file`.
    """
    out = bytearray(struct.pack("<IIHHHH", 0, 0, 0, 0, len(entries), len(entries)))
    for name_or_id, offset, offset_is_dir in entries:
        if isinstance(name_or_id, str):
            raise NotImplementedError("string resource names are not used here")
        out.extend(u32(name_or_id | 0x80000000))
        out.extend(u32(offset | (0x80000000 if offset_is_dir else 0)))
    return bytes(out)


def build_res(frames) -> bytes:
    # Resource IDs: RT_ICON frames get 1..n, RT_GROUP_ICON gets 1.
    icon_data = {(RT_ICON, i + 1): dib for i, (_size, _bits, dib) in enumerate(frames)}
    group_entries = []
    for icon_id, (size, bits, dib) in enumerate(frames, start=1):
        group_entries.append(
            struct.pack(
                "<BBBBHHII",
                size if size < 256 else 0,
                size if size < 256 else 0,
                0,    # colorCount
                0,    # reserved
                1,    # planes
                bits, # bitCount (32)
                len(dib),
                icon_id,
            )
        )
    group_data = u16(0) + u16(1) + u16(len(frames)) + b"".join(group_entries)
    all_data = dict(icon_data)
    all_data[(RT_GROUP_ICON, 1)] = group_data

    # Level 1: one IMAGE_RESOURCE_DIRECTORY_ENTRY per type (3, 14).
    types = sorted({RT_ICON, RT_GROUP_ICON})
    level1_size = 16 + 8 * len(types)
    level2_sizes = {t: 16 + 8 * len([k for k in all_data if k[0] == t]) for t in types}
    level3_sizes = {k: 16 + 8 for k in all_data}

    type_offset = {}
    cur = level1_size
    for t in types:
        type_offset[t] = cur
        cur += level2_sizes[t]
    # Level-2 directory offsets are relative to the start of the type's dir.
    # They are written in-place; no alignment padding before level 3 is used.
    id_offset = {}
    for k in sorted(all_data):
        id_offset[k] = cur
        cur += level3_sizes[k]
    # IMAGE_RESOURCE_DATA_ENTRY records (16 bytes each) come after all level-3
    # directories; resource payloads follow, each starting on a 4-byte boundary.
    data_entries = {}
    for k in sorted(all_data):
        data_entries[k] = cur
        cur += 16
    data_offset = {}
    for k in sorted(all_data):
        data_offset[k] = cur
        cur = align4(cur + len(all_data[k]))

    buf = bytearray(cur)
    l1_entries = []
    for t in types:
        l1_entries.append((t, type_offset[t], True))
    write_at(buf, 0, resource_dir(l1_entries))

    for t in types:
        keys = sorted(k for k in all_data if k[0] == t)
        write_at(buf, type_offset[t], resource_dir(
            [(k[1], id_offset[k], True) for k in keys]
        ))
        for k in keys:
            write_at(buf, id_offset[k], resource_dir(
                [(0, data_entries[k], False)]  # language 0 -> IMAGE_RESOURCE_DATA_ENTRY
            ))
            payload = all_data[k]
            write_at(buf, data_offset[k], payload)
            de = struct.pack(
                "<IIII",
                data_offset[k],
                len(payload),
                0,  # code page
                0,  # reserved
            )
            write_at(buf, data_entries[k], de)
    return bytes(buf)


def main() -> None:
    frames = read_png_frames(ICO.read_bytes())
    # MSVC link.exe expects a COFF object with a .rsrc section, not a raw .res
    # (CVTRES emits "CVT1107: invalid resource file" for raw .res). The .rsrc
    # section payload is the .res directory tree (no 4-byte null header).
    res_body = build_res(frames)
    coff_header = struct.pack("<HHIIIHH", 0x8664, 1, 0, 0, 0, 0, 0)
    section_header = struct.pack(
        "<8sIIIIIIHHI",
        b".rsrc\0\0\0",
        len(res_body),  # VirtualSize (data size)
        0,
        0,
        20 + 40,
        0,
        0,
        0,
        0,
        0x40000040,  # IMAGE_SCN_CNT_INITIALIZED_DATA | IMAGE_SCN_MEM_READ
    )
    OUT.write_bytes(coff_header + section_header + res_body)
    res = OUT.read_bytes()
    print(
        f"{OUT.name}: {len(res)} bytes, frames={len(frames)}, "
        f"sha256={hashlib.sha256(res).hexdigest()[:16]}"
    )


if __name__ == "__main__":
    main()
