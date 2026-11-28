"""Turn image.bin (memory dump at 0x400000) into a loadable PE and resolve its IAT.

Usage: python3 -I fix_dump.py <image.bin> <exports.tsv> <out.exe> <out_iat.tsv>
"""
import struct
import sys

img_path, exp_path, out_exe, out_iat = sys.argv[1:5]
image = bytearray(open(img_path, "rb").read())
BASE = 0x400000

e = struct.unpack_from("<I", image, 0x3C)[0]
coff = e + 4
nsec = struct.unpack_from("<H", image, coff + 2)[0]
opt_size = struct.unpack_from("<H", image, coff + 16)[0]
opt = coff + 20
print("entry rva 0x%x" % struct.unpack_from("<I", image, opt + 16)[0])
sec = opt + opt_size
for i in range(nsec):
    o = sec + i * 40
    vsize, vaddr = struct.unpack_from("<II", image, o + 8)
    struct.pack_into("<II", image, o + 16, vsize, vaddr)
    if not image[o]:
        image[o:o + 8] = (b".s%d" % i).ljust(8, b"\0")
    flags = struct.unpack_from("<I", image, o + 36)[0]
    struct.pack_into("<I", image, o + 36, flags | 0xE0000020)
    print("  %-8s va=0x%06x size=0x%06x" % (bytes(image[o:o + 8]).rstrip(b"\0").decode(), vaddr, vsize))
# Drop import/IAT/bound/delay directories: they describe the packer, not the game.
for idx in (1, 11, 12, 13):
    struct.pack_into("<II", image, opt + 96 + idx * 8, 0, 0)
open(out_exe, "wb").write(image)

exports = {}
for line in open(exp_path):
    a, name = line.rstrip("\n").split("\t")
    exports.setdefault(int(a, 16), name)

import os
regions = {}
for fn in os.listdir(os.path.dirname(img_path)):
    if fn.startswith("region_"):
        regions[int(fn[7:15], 16)] = open(os.path.join(os.path.dirname(img_path), fn), "rb").read()


def region_bytes(a, n):
    for b, data in regions.items():
        if b <= a < b + len(data):
            return data[a - b:a - b + n]
    return None


hits = []
emulated = 0
for off in range(0x7F000, 0x7FA00, 4):  # import table area of this game
    v = struct.unpack_from("<I", image, off)[0]
    name = exports.get(v)
    if not name:
        code = region_bytes(v, 16)
        # Stub = <stolen first instruction(s)>; push target; ret
        # where target = real_function + len(stolen bytes).
        for k in range(0, 8):
            if code and code[k] == 0x68 and code[k + 5] == 0xC3:
                name = exports.get(struct.unpack_from("<I", code, k + 1)[0] - k)
                break
        if not name and code:
            emulated += 1
            name = "packer!emulated_%08x" % v
    if name:
        hits.append((BASE + off, name))
print("packer-emulated imports:", emulated)
# Pointers elsewhere in the image that hit exports directly.
for off in list(range(0, 0x7F000, 4)) + list(range(0x81000, len(image) - 3, 4)):
    v = struct.unpack_from("<I", image, off)[0]
    if v in exports:
        hits.append((BASE + off, exports[v]))
hits.sort()
with open(out_iat, "w") as f:
    for a, n in hits:
        f.write("0x%08x\t%s\n" % (a, n))
print("IAT pointers:", len(hits))
# Summarise contiguous runs (real IAT blocks).
runs, cur = [], []
for a, n in hits:
    if cur and a != cur[-1][0] + 4:
        runs.append(cur); cur = []
    cur.append((a, n))
if cur:
    runs.append(cur)
for r in runs:
    dlls = sorted({n.split("!")[0] for _, n in r})
    print("  0x%08x +%3d  %s" % (r[0][0], len(r), ",".join(dlls)))
