"""Did the program really show something? Compares pictures of the screen: before the start, with the pets,
and with the settings window. macOS only (sips turns the pictures into BMP), no packages needed.
Usage: python3 kod/kedi-mac/seen.py before.png pets.png settings.png"""
import struct
import subprocess
import sys
import tempfile
from pathlib import Path


def load(png):
    with tempfile.TemporaryDirectory() as d:
        bmp = Path(d) / "a.bmp"
        subprocess.run(["sips", "-s", "format", "bmp", png, "--out", str(bmp)], check=True, capture_output=True)
        b = bmp.read_bytes()
    start, (w, h), bits = struct.unpack_from("<I", b, 10)[0], struct.unpack_from("<ii", b, 18), struct.unpack_from("<H", b, 28)[0]
    n, row = bits // 8, (w * bits + 31) // 32 * 4
    lines = [[b[start + y * row + x * n: start + y * row + x * n + 3] for x in range(w)] for y in range(abs(h))]
    return lines[::-1] if h > 0 else lines


def changed(a, b):
    """(share of the screen that is different, box of it as x0, y0, x1, y1)"""
    at = [(x, y) for y, (r, s) in enumerate(zip(a, b)) for x, (p, q) in enumerate(zip(r, s)) if any(abs(i - j) > 24 for i, j in zip(p, q))]
    if not at:
        return 0.0, None
    xs, ys = [p[0] for p in at], [p[1] for p in at]
    return len(at) / (len(a) * len(a[0])), (min(xs), min(ys), max(xs), max(ys))


def main():
    before, pets, settings = (load(p) for p in sys.argv[1:4])
    print("screen", len(before[0]), "x", len(before))
    floor, window = changed(before, pets), changed(pets, settings)
    print("pets: %.2f %% of the screen, box %s" % (100 * floor[0], floor[1]))
    print("settings: %.2f %% of the screen, box %s" % (100 * window[0], window[1]))
    # The words of a system dialogue would be brighter and bigger than a few pets.
    if not 0.0004 < floor[0] < 0.25 or window[0] < 0.1:
        sys.exit("the pictures of the screen do not show what they should")


if __name__ == "__main__":
    main()
