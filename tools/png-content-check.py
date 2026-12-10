"""Exit 0 if the app area of a screenshot has content, 1 if it is flat (blank page).

Only the middle of the screen is examined (status and navigation bars excluded,
they always hold a clock and icons). Usage: png-content-check.py <screen.png>
"""
import sys
import zlib


def decode(path):
    d = open(path, "rb").read()
    assert d[:8] == b"\x89PNG\r\n\x1a\n", "not a PNG"
    i, idat = 8, b""
    while i < len(d):
        n = int.from_bytes(d[i : i + 4], "big")
        t = d[i + 4 : i + 8]
        if t == b"IHDR":
            w = int.from_bytes(d[i + 8 : i + 12], "big")
            h = int.from_bytes(d[i + 12 : i + 16], "big")
            depth, ctype, interlace = d[i + 16], d[i + 17], d[i + 20]
        if t == b"IDAT":
            idat += d[i + 8 : i + 8 + n]
        i += 12 + n
    assert depth == 8 and interlace == 0 and ctype in (2, 6), "unsupported PNG"
    bpp = 3 if ctype == 2 else 4
    raw = zlib.decompress(idat)
    stride = w * bpp
    rows, prev = [], bytearray(stride)
    for y in range(h):
        off = y * (stride + 1)
        f, line = raw[off], bytearray(raw[off + 1 : off + 1 + stride])
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b = prev[x]
            c = prev[x - bpp] if x >= bpp else 0
            if f == 1:
                line[x] = (line[x] + a) & 255
            elif f == 2:
                line[x] = (line[x] + b) & 255
            elif f == 3:
                line[x] = (line[x] + ((a + b) >> 1)) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[x] = (line[x] + pr) & 255
        rows.append(line)
        prev = line
    return w, h, bpp, rows


w, h, bpp, rows = decode(sys.argv[1])
colours = set()
for y in range(h * 15 // 100, h * 85 // 100):
    r = rows[y]
    for x in range(0, w * bpp, bpp):
        colours.add(bytes(r[x : x + 3]))
print(f"{len(colours)} distinct colours in the app area")
sys.exit(0 if len(colours) > 40 else 1)
