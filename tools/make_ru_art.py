"""Build the Russian interface images that the RU release (v1.02) lacks, by
re-using letters cut out of the original RU buttons and headers, so the new
images match the original lettering.

Usage: python3 -I tools/make_ru_art.py <repo root> [--debug DIR]

Outputs (24-bit BMP) into assets/lang/ru/interface/:
  m_style_normal.bmp  "ОБЫЧНЫЙ СТИЛЬ"
  m_style_nonstop.bmp "БЕЗ ОСТАНОВОК"
  m_joy.bmp           "ДЖОЙСТИК"
  hsc_baby.bmp        "ТАБЛИЦА РЕКОРДОВ ОСНОВНОГО СТИЛЯ"
"""
import struct
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
RU = ROOT / "assets/lang/ru/interface"


def read_bmp(path):
    d = path.read_bytes()
    off = struct.unpack_from("<I", d, 10)[0]
    hsize = struct.unpack_from("<I", d, 14)[0]
    w, h = struct.unpack_from("<ii", d, 18)
    bpp = struct.unpack_from("<H", d, 28)[0]
    top_down = h < 0
    h = abs(h)
    pal = []
    if bpp <= 8:
        n = struct.unpack_from("<I", d, 46)[0] or (1 << bpp)
        for i in range(n):
            b, g, r = d[14 + hsize + 4 * i: 14 + hsize + 4 * i + 3]
            pal.append((r, g, b))
    stride = ((w * bpp + 31) // 32) * 4
    px = []
    for y in range(h):
        row = d[off + (y if top_down else h - 1 - y) * stride:]
        line = []
        for x in range(w):
            if bpp == 8:
                line.append(pal[row[x]])
            elif bpp == 24:
                b, g, r = row[3 * x: 3 * x + 3]
                line.append((r, g, b))
            else:
                raise ValueError(f"{path}: {bpp} bpp")
        px.append(line)
    return px


def write_bmp(path, px):
    h, w = len(px), len(px[0])
    stride = (w * 3 + 3) & ~3
    data = bytearray()
    for y in range(h - 1, -1, -1):
        row = bytearray()
        for r, g, b in px[y]:
            row += bytes((b, g, r))
        row += b"\0" * (stride - len(row))
        data += row
    header = b"BM" + struct.pack("<IHHI", 54 + len(data), 0, 0, 54)
    info = struct.pack("<IiiHHIIiiII", 40, w, h, 1, 24, 0, len(data), 2835, 2835, 0, 0)
    path.write_bytes(header + info + data)


def luma(p):
    return 0.3 * p[0] + 0.59 * p[1] + 0.11 * p[2]


def segments(px, rows, is_text, x0=0, x1=None):
    """Column runs containing text pixels within `rows`."""
    x1 = x1 or len(px[0])
    cols = [any(is_text(px[y][x]) for y in rows) for x in range(x0, x1)]
    segs, start = [], None
    for i, c in enumerate(cols + [False]):
        if c and start is None:
            start = i
        if not c and start is not None:
            segs.append((x0 + start, x0 + i))
            start = None
    return segs


def glyph_library(sources, rows, is_text, x0=0, x1=None):
    """Map letter -> (image, x_start, x_end) from labelled source images."""
    lib = {}
    for name, word in sources:
        px = read_bmp(RU / f"{name}.bmp")
        segs = segments(px, rows, is_text, x0, x1)
        letters = [c for c in word if c != " "]
        if len(segs) != len(letters):
            print(f"  skip {name}: {len(segs)} segments for {len(letters)} letters")
            continue
        for c, (a, b) in zip(letters, segs):
            lib.setdefault(c, (px, a, b))
    return lib


def compose(base, lib, text, band, gap, space, centre_x, clear_x):
    """Copy the base image, clear the text area, paste glyph column bands."""
    out = [row[:] for row in base]
    # Clear: tile a text-free column block across the cleared span.
    src0, src1 = clear_x
    width = src1 - src0
    for x in range(*band["clear"]):
        sx = src0 + (x - band["clear"][0]) % width
        for y in band["rows_all"]:
            out[y][x] = base[y][sx]
    widths = [(lib[c][2] - lib[c][1]) if c != " " else space for c in text]
    total = sum(widths) + gap * (len(text) - 1)
    x = int(centre_x - total / 2)
    for c, w in zip(text, widths):
        if c != " ":
            src, a, b = lib[c]
            for i in range(b - a):
                for y in band["rows_all"]:
                    out[y][x + i] = src[y][a + i]
        x += w + gap
    return out


def main():
    debug = None
    if "--debug" in sys.argv:
        debug = Path(sys.argv[sys.argv.index("--debug") + 1])

    # ---- buttons (300x80: normal half rows 0..39, highlighted 40..79) ----
    # Letter column spans measured on the original RU buttons (letters whose
    # strokes split into several column runs are given as one merged span).
    spans = {
        "m_normal_style": {"О": (80, 91), "Б": (93, 103), "Ы": (106, 120), "Ч": (122, 131), "Н": (134, 144)},
        "m_window_mode": {"Й": (150, 160), "Ж": (189, 204), "Е": (180, 188)},
        "m_pasword": {"Л": (122, 132), "Ь": (135, 144)},
        "m_sound": {"З": (129, 137)},
        "m_audio": {"Д": (143, 154), "И": (156, 166)},
        "m_setting": {"С": (82, 89), "Т": (91, 99), "А": (101, 111), "В": (140, 149), "К": (152, 161)},
    }
    lib = {}
    for name, letters in spans.items():
        px = read_bmp(RU / f"{name}.bmp")
        for c, (a, b) in letters.items():
            lib[c] = (px, a, b)
    # Base: the ВИДЕО button with its word cleared by tiling nearby plate
    # columns; letters are transplanted as their difference from the source
    # button's local background (interpolated from the pixels left and right
    # of the letter on each row), so no background band is copied.
    base = read_bmp(RU / "m_video.bmp")
    # Remove the word ВИДЕО (columns 118..183): letter pixels become the
    # background interpolated between the plate just left and right of it.
    a0, b0 = 116, 186
    for y in range(80):
        left, right = base[y][a0 - 1], base[y][b0]
        for x in range(a0, b0):
            t = (x - a0 + 1) / (b0 - a0 + 1)
            bgp = tuple(left[k] * (1 - t) + right[k] * t for k in range(3))
            d = 0.3 * (base[y][x][0] - bgp[0]) + 0.59 * (base[y][x][1] - bgp[1]) + 0.11 * (base[y][x][2] - bgp[2])
            if abs(d) > 18:
                base[y][x] = tuple(int(v) for v in bgp)
    for name, text in [("m_style_normal", "ОБЫЧНЫЙ СТИЛЬ"), ("m_style_nonstop", "БЕЗ ОСТАНОВОК"), ("m_joy", "ДЖОЙСТИК")]:
        missing = [c for c in text if c != " " and c not in lib]
        if missing:
            raise SystemExit(f"{name}: missing letters {missing}")
        out = [row[:] for row in base]
        widths = [(lib[c][2] - lib[c][1]) if c != " " else 10 for c in text]
        x0 = int(150 - (sum(widths) + 2 * (len(text) - 1)) / 2)
        for c, w in zip(text, widths):
            if c != " ":
                src, a, b2 = lib[c]
                for y in range(80):
                    left, right = src[y][a - 2], src[y][b2 + 1]
                    for i in range(w):
                        t = (i + 2) / (w + 3)
                        bgp = tuple(left[k] * (1 - t) + right[k] * t for k in range(3))
                        d = [src[y][a + i][k] - bgp[k] for k in range(3)]
                        if abs(0.3 * d[0] + 0.59 * d[1] + 0.11 * d[2]) < 22:
                            continue
                        dp = out[y][x0 + i]
                        out[y][x0 + i] = tuple(int(max(0, min(255, dp[k] + d[k]))) for k in range(3))
            x0 += w + 2
        write_bmp(RU / f"{name}.bmp", out)
        print("wrote", name)

    # ---- high-score header (640x40, cyan letters on black) ----
    # "ТАБЛИЦА РЕКОРДОВ ОСНОВНОГО СТИЛЯ": whole words and single letters cut
    # from hsc_advanced ("ТАБЛИЦА РЕКОРДОВ РАСШИРЕННОГО СТИЛЯ"); its "ГО" is one block.
    src = read_bmp(RU / "hsc_advanced.bmp")
    pieces = [(31, 149), "sp", (163, 291), "sp",
              (259, 277), (337, 351), (425, 440), (259, 277), (278, 291), (425, 440), (259, 277), (479, 509),
              "sp", (521, 600)]
    widths = [14 if p == "sp" else p[1] - p[0] for p in pieces]
    gap = 2
    total = sum(widths) + gap * (len(pieces) - 1)
    out = [[(0, 0, 0)] * 640 for _ in range(40)]
    x = (640 - total) // 2
    for p, w in zip(pieces, widths):
        if p != "sp":
            for i in range(w):
                for y in range(40):
                    out[y][x + i] = src[y][p[0] + i]
        x += w + gap
    write_bmp(RU / "hsc_baby.bmp", out)
    print("wrote hsc_baby")
    if debug:
        debug.mkdir(parents=True, exist_ok=True)


if __name__ == "__main__":
    main()
