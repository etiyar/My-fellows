"""Things that appear in the big scenes (kod/kedi-core/data/efektler/props.png): one row of cells, 64 x 64, every picture stands
in the middle of the lower edge. Parachute and parcel are computed, the gifts are drawn (uretim/objeler/gift_*.png).

  python3 kod/uretim/objeler/props.py"""
from pathlib import Path
import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
N = 64
INK = (44, 30, 40, 255)
RED, RED2, WHITE, WHITE2 = (222, 62, 54, 255), (166, 38, 46, 255), (246, 243, 234, 255), (196, 200, 212, 255)
CARD, CARD2, CARD3, TAPE = (206, 134, 68, 255), (176, 102, 52, 255), (226, 164, 100, 255), (238, 214, 160, 255)


def edge(a):
    on = a[..., 3] > 0
    p = np.pad(on, 1)
    near = p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
    a[near & ~on] = INK
    return a


def canopy(high, low=0, lines=True):
    """A dome of 50 px with six gores, `high` px high, its rim `low` px over the lower edge."""
    a = np.zeros((N, N, 4), np.uint8)
    for x in range(-25, 26):
        for y in range(high + 1):
            if (x / 25.5) ** 2 + (y / high) ** 2 > 1:
                continue
            u = x / (25.5 * max(1e-3, (1 - (y / high) ** 2) ** 0.5))
            g = int(np.floor(np.arcsin(np.clip(u, -1, 1)) / np.pi * 6 + 3))
            scallop = abs(np.sin((np.arcsin(np.clip(u, -1, 1)) / np.pi * 6 + 3) * np.pi)) * 2.2
            if y < scallop and lines:
                continue
            dark = u > 0.45
            a[N - 2 - low - y, 32 + x] = (RED2 if dark else RED) if g % 2 == 0 else (WHITE2 if dark else WHITE)
    a = edge(a)
    if lines:
        for x in (-24, -9, 8, 24):
            for k in range(low + 1):
                p = k / max(low, 1)
                a[N - 1 - k, 32 + round(x * p)] = (226, 222, 214, 255) if k % 5 else (170, 164, 160, 255)
    return a


def parcel(opened):
    a = np.zeros((N, N, 4), np.uint8)
    w, h = 30, 22
    x0, y0 = 32 - w // 2, N - 1 - h
    a[y0:y0 + h, x0:x0 + w] = CARD
    a[y0 + h - 4:y0 + h, x0:x0 + w] = CARD2
    a[y0:y0 + h, x0 + w - 5:x0 + w] = CARD2
    if opened:
        a[y0:y0 + 5, x0 + 1:x0 + w - 1] = (120, 66, 40, 255)
        for i in range(8):
            a[y0 - i // 2:y0 - i // 2 + 2, x0 - 1 - i] = CARD3
            a[y0 - i // 2:y0 - i // 2 + 2, x0 + w + i] = CARD
    else:
        a[y0:y0 + 3, x0:x0 + w] = CARD3
        a[y0:y0 + h, 30:34] = TAPE
        a[y0 + 9:y0 + 12, x0:x0 + w] = RED
        a[y0 + 9:y0 + 12, x0 + w - 5:x0 + w] = RED2
    return edge(a)


def drawn(name, lift=0):
    i = Image.open(HERE / f"gift_{name}.png").convert("RGBA")
    a = np.array(i)
    a[a[..., 3] < 128] = 0
    a[a[..., 3] > 0, 3] = 255
    o = np.zeros((N, N, 4), np.uint8)
    h, w = a.shape[:2]
    o[N - h - lift:N - lift, 32 - w // 2:32 - w // 2 + w] = a
    return o


def flat(a, k):
    """The same picture pressed together to a part of its height."""
    ys = np.nonzero(a[..., 3].any(1))[0]
    h = ys[-1] - ys[0] + 1
    n = max(2, round(h * k))
    o = np.zeros_like(a)
    o[N - n:N] = a[ys[0] + (np.arange(n) * h // n)]
    return o


def cells():
    big = drawn("headbox")
    return [canopy(24, 26), canopy(12, 4, False), canopy(5, 0, False), parcel(False), parcel(True)] + \
        [drawn(n) for n in ("fish", "mouse", "bone", "stick", "corn", "chili")] + [big, flat(big, 0.55), flat(big, 0.22), flat(parcel(True), 0.3)]


if __name__ == "__main__":
    out = HERE.parents[1] / "kedi-core/data/efektler/props.png"
    Image.fromarray(np.concatenate(cells(), 1)).save(out)
