"""Draws the paddling pool (kod/kedi-core/data/objeler/havuz.png): an inflatable ring of two tubes, seen from a little above.
A drawn picture was too small for a big bird, so the pool is computed in its size: python3 kod/uretim/objeler/havuz.py"""
from pathlib import Path
import numpy as np
from PIL import Image

W, H, FRAMES = 152, 50, 4
INK, DARK, MID, BASE, LIGHT, SHINE = (22, 40, 104), (30, 78, 176), (38, 104, 206), (54, 134, 228), (104, 180, 246), (206, 238, 255)
DEEP, WATER, GLINT = (34, 132, 200), (74, 184, 232), (176, 230, 250)
RX, RY, TOP, TUBE = 75.0, 13.0, 15.0, 10


def tube(k):
    return INK if k < 1 else LIGHT if k < 3 else BASE if k < 5 else MID if k < 7 else DARK


def frame(n):
    a = np.zeros((H, W, 4), np.uint8)
    put = lambda x, y, c: a.__setitem__((int(y), x), (*c, 255)) if 0 <= y < H else None
    for x in range(W):
        u = (x + 0.5 - W / 2) / RX
        if abs(u) >= 1:
            continue
        e = RY * (1 - u * u) ** 0.5
        back, front = round(TOP - e), round(TOP + e)
        inner = max(abs(x + 0.5 - W / 2) - (RX - 8), 0)
        # the far side of the upper tube, seen from inside
        for y in range(back - 1, front + 1):
            put(x, y, LIGHT if y < back + 2 else BASE if y < back + 4 else DARK if y < back + 6 else WATER)
        put(x, back - 2, INK)
        if inner == 0:
            put(x, back + 6, INK)
        # the near side: two tubes, one above the other
        for t in range(2):
            for k in range(TUBE):
                put(x, front + t * TUBE + k - 3, tube(k))
        put(x, front + 2 * TUBE - 3, INK)
    # water: darker under the far edge, glints that wander
    water = (a[..., :3] == WATER).all(2)
    for y in range(H):
        xs = np.nonzero(water[y])[0]
        if len(xs) and not water[y - 2, xs].all():
            a[y, xs[~water[y - 2, xs]], :3] = DEEP
    for i, (y, x, ln) in enumerate([(14, 34, 15), (17, 88, 20), (20, 52, 12), (12, 104, 10), (22, 84, 9), (16, 60, 7)]):
        s = x + round(3 * np.sin((n + i * 1.3) * np.pi / 2))
        for q in range(s, s + ln + (n + i) % 3):
            if water[y, q]:
                a[y, q, :3] = GLINT
    # shine on the tubes
    for x, k, ln in ((20, 2, 7), (30, 2, 3), (112, 2, 12), (38, 12, 10), (96, 12, 5)):
        for q in range(x, x + ln):
            u = (q + 0.5 - W / 2) / RX
            put(q, round(TOP + RY * (1 - u * u) ** 0.5) + k - 2, SHINE)
    return a


if __name__ == "__main__":
    out = Path(__file__).resolve().parents[2] / "kedi-core/data/objeler/havuz.png"
    Image.fromarray(np.concatenate([frame(n) for n in range(FRAMES)], 1)).save(out)
