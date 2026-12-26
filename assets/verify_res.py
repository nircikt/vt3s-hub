import io
import pathlib
import struct
from PIL import Image

p = pathlib.Path(r'assets/icon.res')
d = p.read_bytes()
machine, nsec, ts, psym, nsym, optsz, chars = struct.unpack_from('<HHIIIHH', d, 0)
assert (machine, nsec, optsz) == (0x8664, 1, 0), 'bad COFF header'
sec_name, vsize, vaddr, rsize, rptr, _rel, _ln, _nl, _nrel, _ch = struct.unpack_from('<8sIIIIIIHHI', d, 20)
assert sec_name.rstrip(b'\0') == b'.rsrc' and rptr == 60 and vsize == len(d) - 60, 'bad .rsrc'
BASE = rptr

def read_dir(off):
    chars, ts, maj, minr, named, ids = struct.unpack_from('<IIHHHH', d, off)
    assert (chars, ts, maj) == (0, 0, 0), f'dirty dir at {off}: {(chars,ts,maj,minr,named,ids)}'
    out = []
    for i in range(ids):
        name, dest = struct.unpack_from('<II', d, off + 16 + 8*i)
        out.append((name & 0x7fffffff, dest & 0x7fffffff, bool(dest & 0x80000000)))
    return out

l1 = read_dir(BASE)
print('LEVEL1:', [(n, 'DIR' if isdir else 'DATA', o) for n, o, isdir in l1])
assert {n for n, _, _ in l1} == {3, 14} and all(x[2] for x in l1)
entries, de_offsets = [], []
for typ, l2rel, l2isdir in l1:
    assert l2isdir
    for rid, l3rel, l3isdir in read_dir(BASE + l2rel):
        assert l3isdir
        for lang, de_off, de_isdir in read_dir(BASE + l3rel):
            assert not de_isdir and de_off % 4 == 0
            data_off, size, cp, rsv = struct.unpack_from('<IIII', d, BASE + de_off)
            entries.append((typ, rid, size, data_off))
            de_offsets.append(de_off)
            print(f'type={typ:2d} id={rid:2d} lang={lang} dataSize={size:7d} dataOffset={data_off:7d} deOffset={de_off:7d}')
rt3 = sorted([e for e in entries if e[0] == 3], key=lambda e: e[1])
rt14 = [e for e in entries if e[0] == 14]
assert len(rt3) == 9 and len(rt14) == 1
assert [e[1] for e in rt3] == list(range(1, 10))
sizes = (16, 20, 24, 32, 40, 48, 64, 128, 256)
for typ, rid, size, off in entries:
    assert off % 4 == 0 and BASE + off + size <= len(d)
    if typ == 14:
        assert struct.unpack_from('<HHH', d, BASE + off) == (0, 1, 9)
        continue
    hdr = struct.unpack_from('<IiiHHIIiiII', d, BASE + off)
    assert hdr[0] == 40 and hdr[3] == 1 and hdr[4] == 32 and hdr[5] == 0
    assert hdr[1] in sizes and hdr[2] == 2 * hdr[1] and hdr[6] == hdr[1] * hdr[1] * 4
g = rt14[0]
gdata = d[BASE + g[3]: BASE + g[3] + g[2]]
res, typ, cnt = struct.unpack_from('<HHH', gdata, 0)
assert (res, typ, cnt) == (0, 1, 9)
print(f'GRPICONDIR: reserved={res} type={typ} count={cnt}')
grp_ids = []
for i in range(cnt):
    w, h, cc, r, pl, bc, sz, iid = struct.unpack_from('<BBBBHHII', gdata, 6 + 16*i)
    grp_ids.append(iid)
    icon = next(e for e in rt3 if e[1] == iid)
    assert (cc, r, pl, bc) == (0, 0, 1, 32) and sz == icon[2]
    assert w == (0 if sizes[i] == 256 else sizes[i]) and h == w
    print(f'  group[{i+1}]: {w}x{h} (0 means 256) planes={pl} bitCount={bc} bytesInRes={sz} iconId={iid}')
assert grp_ids == list(range(1, 10))
e9 = next(e for e in rt3 if e[1] == 9)
dib = d[BASE + e9[3]: BASE + e9[3] + e9[2]]
rgba = bytearray()
for y in range(255, -1, -1):
    row = dib[40 + y*256*4: 40 + (y+1)*256*4]
    for x in range(256):
        b, g_, r_, a = row[x*4:x*4+4]
        rgba.extend((r_, g_, b, a))
assert bytes(rgba) == pathlib.Path('assets/icon_256.rgba').read_bytes()
print(f'OK: RT_ICON=9, RT_GROUP_ICON=1, group 1:1, DIB256==icon_256.rgba, COFF .rsrc={len(d)} bytes')
