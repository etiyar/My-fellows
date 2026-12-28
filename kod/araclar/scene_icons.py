"""Draws the icons of the scenes in the settings window: kod/kedi-core/data/scene_icons/<scene>.png.

  python3 kod/araclar/scene_icons.py [SHEET.png]   # SHEET: all of them eight times as big, to look at

Standard: 32x32, hard pixels, one dark outline, light from the upper left, something that recalls the scene.
The name of a file is the name of the clip without its side (`tease` is the fire pass)."""

import math
import sys
from pathlib import Path
from PIL import Image, ImageDraw

R = Path(__file__).resolve().parents[2]
OUT = R / "kod/kedi-core/data/scene_icons"
N = 32
INK = (16, 14, 20, 255)


def new():
    i = Image.new("RGBA", (N, N))
    return i, ImageDraw.Draw(i)


def outline(i):
    p = i.load()
    o = i.copy()
    q = o.load()
    for y in range(N):
        for x in range(N):
            if p[x, y][3] == 0 and any(
                0 <= x + a < N and 0 <= y + b < N and p[x + a, y + b][3] for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))
            ):
                q[x, y] = INK
    return o


def tube(d, a, b, r, cols):
    """thick line with bands of light across it; cols from light side to dark side"""
    (x0, y0), (x1, y1) = a, b
    L = math.hypot(x1 - x0, y1 - y0)
    ux, uy = (x1 - x0) / L, (y1 - y0) / L
    for y in range(N):
        for x in range(N):
            t = (x - x0) * ux + (y - y0) * uy
            n = (x - x0) * uy - (y - y0) * ux  # n>0: right of the direction, up when going right
            if 0 <= t <= L and abs(n) <= r:
                d.point((x, y), cols[min(len(cols) - 1, int((r - n) / (2 * r + 0.01) * len(cols)))])


def cut(img, box, w=30, h=30):
    c = img.crop(box)
    c = c.crop(c.getbbox())
    k = min(w / c.width, h / c.height, 1)
    a = c.convert("RGBa").resize((max(1, round(c.width * k)), max(1, round(c.height * k))), Image.BOX).convert("RGBA")
    p = a.load()
    for y in range(a.height):
        for x in range(a.width):
            p[x, y] = (*p[x, y][:3], 255) if p[x, y][3] > 110 else (0, 0, 0, 0)
    o, _ = new()
    o.paste(a, ((N - a.width) // 2, (N - a.height) // 2))
    return o


G = [(190, 214, 110, 255), (134, 160, 66, 255), (92, 118, 46, 255), (58, 78, 34, 255)]


def bazooka():
    i, d = new()
    tube(d, (4, 27), (24, 7), 3.2, G)
    for t in ((4, 27), (13, 18), (24, 7)):
        u = 0.707
        tube(
            d,
            (t[0] - 1.2 * u, t[1] + 1.2 * u),
            (t[0] + 1.6 * u, t[1] - 1.6 * u),
            4.4,
            [(214, 232, 140, 255), (150, 176, 80, 255), (84, 106, 44, 255)],
        )
    d.polygon([(14, 20), (16, 18), (19, 24), (17, 25)], fill=(70, 58, 48, 255))
    return outline(i)


def case():
    i, d = new()
    E, H, D, L = (74, 78, 94, 255), (128, 132, 150, 255), (48, 50, 62, 255), (160, 162, 172, 255)
    d.polygon([(10, 3), (28, 3), (28, 18), (10, 18)], fill=E)
    d.rectangle([12, 5, 26, 16], fill=L)
    d.rectangle([12, 5, 26, 6], fill=(134, 136, 148, 255))
    d.polygon([(8, 18), (29, 18), (25, 25), (3, 25)], fill=H)
    d.polygon([(9, 19), (27, 19), (24, 24), (5, 24)], fill=(104, 106, 120, 255))
    d.rectangle([3, 25, 25, 29], fill=E)
    d.polygon([(26, 25), (29, 19), (29, 23), (26, 29)], fill=D)
    d.line([(3, 25), (25, 25)], fill=H)
    d.rectangle([12, 26, 16, 27], fill=D)
    for x, y in ((3, 28), (24, 28)):
        d.rectangle([x, y, x + 1, y + 1], fill=(206, 208, 216, 255))
    i = outline(i)
    d = ImageDraw.Draw(i)
    d.ellipse([10, 19, 20, 24], fill=(140, 22, 28, 255))
    d.ellipse([10, 16, 20, 22], fill=(236, 52, 48, 255))
    d.line([(12, 17), (15, 17)], fill=(255, 176, 160, 255))
    return i


def butterfly():
    return cut(Image.open(R / "kod/uretim/objeler/obje_kelebek1.png").convert("RGBA"), (0, 0, 400, 400))


def swords():
    i, d = new()
    for a, b, c in (((8, 25), (26, 5), (90, 190, 255, 255)), ((23, 25), (5, 5), (255, 92, 92, 255))):
        L = math.hypot(b[0] - a[0], b[1] - a[1])
        ux, uy = (b[0] - a[0]) / L, (b[1] - a[1]) / L
        light = tuple(int(v * 0.35 + 255 * 0.65) for v in c[:3]) + (255,)
        m = (a[0] + ux * 6, a[1] + uy * 6)
        tube(d, m, b, 1.9, [c])
        tube(d, m, (b[0] - ux, b[1] - uy), 0.75, [light])
        tube(d, a, m, 1.5, [(206, 206, 216, 255), (120, 120, 134, 255)])
        tube(d, (m[0] - ux, m[1] - uy), m, 3, [(170, 170, 184, 255)])
    return outline(i)


T = [(98, 186, 150, 255), (48, 132, 112, 255), (28, 92, 84, 255)]


def wing(z=False):
    i, d = new()
    top = (7, 3)
    d.polygon([(4, 27), top, (28, 9), (27, 16), (22, 15), (21, 21), (16, 19), (14, 25), (10, 22)], fill=T[1])
    d.polygon([(4, 27), top, (9, 4), (9, 20)], fill=T[2])
    for e in ((27, 15), (21, 20), (14, 24)):
        d.line([(8, 5), e], fill=T[2])
    d.line([(4, 27), top], fill=(226, 146, 62, 255), width=2)
    d.line([top, (28, 9)], fill=(226, 146, 62, 255), width=2)
    d.polygon([(5, 4), (7, 0), (9, 4)], fill=(250, 214, 150, 255))
    return outline(i)


def moon(cx, cy, r, d):
    for y in range(N):
        for x in range(N):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r and (x - cx - r * 0.55) ** 2 + (y - cy + r * 0.35) ** 2 > (r * 0.86) ** 2:
                d.point((x, y), (250, 218, 122, 255) if x + y < cx + cy - r * 0.5 else (226, 178, 78, 255))


def zed(d, x, y, s, c=(186, 214, 255, 255)):
    """s: 5 (small) or 7"""
    for k in range(s):
        for t in (0, 1):
            d.point([(x + k, y + t if s > 5 else y), (x + k, y + s - 1 - (t if s > 5 else 0))], fill=c)
        d.point([(x + s - 1 - k, y + k), (min(x + s - 1, x + s - k), y + k)], fill=c)


def wingsleep():
    w = wing()
    i, d = new()
    w = w.crop(w.getbbox()).resize((23, 21), 0)
    i.paste(w, (0, 10), w)
    l, d2 = new()
    zed(d2, 17, 10, 5)
    zed(d2, 24, 2, 7)
    l = outline(l)
    i.alpha_composite(l)
    return i


def smoke():
    i, d = new()
    P = [
        (15.5 + 9 * math.cos(k * math.pi / 4 + 0.4), 15.5 + 7.6 * math.sin(k * math.pi / 4 + 0.4), 4.9 if k % 2 else 4.2) for k in range(8)
    ]
    for y in range(N):
        for x in range(N):
            for cx, cy, r in P:
                u, v = x - cx, y - cy
                if u * u + v * v <= r * r:
                    d.point(
                        (x, y),
                        (244, 246, 250, 255) if u + v < -r * 0.55 else (164, 170, 188, 255) if u + v > r * 0.75 else (208, 212, 224, 255),
                    )
    return outline(i)


def heart(d, cx, cy, k, c):
    for y in range(N):
        for x in range(N):
            u, v = (x - cx) / k, -(y - cy) / k
            if (u * u + v * v - 1) ** 3 - u * u * v**3 <= 0:
                d.point((x, y), c[0] if (u + 0.55) ** 2 + (v - 0.55) ** 2 < 0.09 else c[2] if u - v > 0.95 else c[1])


def love():
    i, d = new()
    heart(d, 15.5, 16.5, 11.5, [(255, 214, 222, 255), (238, 84, 108, 255), (184, 48, 80, 255)])
    return outline(i)


def yinyang():
    i, d = new()
    W, B = (246, 242, 232, 255), (62, 64, 76, 255)
    c = 15.5
    r = 13.2
    for y in range(N):
        for x in range(N):
            dx, dy = x - c, y - c
            if dx * dx + dy * dy > r * r:
                continue
            w = dx < 0
            if dx * dx + (dy + r / 2) ** 2 < (r / 2) ** 2:
                w = True
            if dx * dx + (dy - r / 2) ** 2 < (r / 2) ** 2:
                w = False
            if dx * dx + (dy + r / 2) ** 2 < 5:
                w = False
            if dx * dx + (dy - r / 2) ** 2 < 5:
                w = True
            d.point((x, y), W if w else B)
    return outline(i)


def flame():
    i, d = new()
    d.polygon(
        [(16, 2), (20, 8), (22, 6), (26, 15), (26, 22), (21, 29), (11, 29), (6, 23), (6, 16), (9, 10), (11, 13), (13, 7)],
        fill=(228, 84, 40, 255),
    )
    d.polygon([(16, 10), (19, 15), (21, 14), (22, 21), (19, 27), (12, 27), (10, 22), (11, 17), (13, 18)], fill=(248, 152, 48, 255))
    d.polygon([(16, 18), (19, 23), (17, 27), (14, 27), (13, 23)], fill=(255, 232, 134, 255))
    return outline(i)


def backsleep():
    i, d = new()
    moon(12, 18, 10.5, d)
    zed(d, 18, 11, 5)
    zed(d, 24, 2, 7)
    return outline(i)


def nose():
    i, d = new()
    W = (244, 240, 232, 255)
    d.pieslice([-14, 3, 15, 29], -90, 90, fill=W)
    d.pieslice([16, 3, 46, 29], 90, 270, fill=(222, 164, 88, 255))
    i = outline(i)
    d = ImageDraw.Draw(i)
    d.polygon([(10, 13), (15, 13), (15, 17), (13, 18)], fill=(240, 130, 142, 255))
    d.line([(10, 13), (15, 13)], fill=(255, 196, 200, 255))
    d.polygon([(16, 12), (22, 12), (22, 16), (19, 19), (16, 18)], fill=(52, 42, 48, 255))
    d.line([(18, 13), (20, 13)], fill=(130, 114, 120, 255))
    for e in ((1, 16), (1, 20)):
        d.line([(8, 18), e], fill=(150, 146, 142, 255))
    d.rectangle([5, 9, 6, 11], fill=(70, 96, 44, 255))
    d.rectangle([26, 8, 27, 10], fill=(66, 44, 34, 255))
    d.line([(12, 20), (9, 22)], fill=(150, 120, 112, 255))
    d.line([(20, 21), (25, 23)], fill=(120, 74, 40, 255))
    return i


def three():
    i, d = new()
    for x, y, s in ((3, 18, 8), (13, 9, 7), (22, 2, 6)):
        c = (186, 214, 255, 255)
        d.rectangle([x, y, x + s, y + 1], fill=c)
        d.rectangle([x, y + s, x + s, y + s + 1], fill=c)
        d.line([(x + s, y + 1), (x, y + s)], fill=c, width=2)
    return outline(i)


def paws():
    i, d = new()

    def paw(ox, oy, c, p):
        d.ellipse([ox + 2, oy + 6, ox + 12, oy + 14], fill=c)
        for e in ((0, 3), (4, 0), (8, 0), (11, 3)):
            d.ellipse([ox + e[0], oy + e[1], ox + e[0] + 3, oy + e[1] + 4], fill=c)
        d.ellipse([ox + 4, oy + 9, ox + 10, oy + 13], fill=p)

    paw(1, 2, (232, 176, 98, 255), (120, 78, 50, 255))
    i = outline(i)
    j, d = new()
    paw(15, 14, (150, 152, 164, 255), (244, 176, 180, 255))
    i.alpha_composite(outline(j))
    return i


def disc():
    i, d = new()
    d.ellipse([2, 9, 29, 24], fill=(176, 52, 48, 255))
    d.ellipse([2, 7, 29, 21], fill=(232, 84, 68, 255))
    d.ellipse([7, 9, 24, 18], fill=(250, 140, 112, 255))
    d.ellipse([10, 10, 21, 16], fill=(232, 84, 68, 255))
    d.line([(6, 11), (10, 9)], fill=(255, 210, 190, 255))
    return outline(i)


def ride():
    i = wing()
    d = ImageDraw.Draw(i)
    for y, x0, x1 in ((22, 20, 29), (25, 17, 26), (28, 21, 28)):
        d.line([(x0, y), (x1, y)], fill=(214, 226, 240, 255))
    return i


CREAM, SHADE, BILL, BILL2 = (240, 238, 229, 255), (188, 188, 192, 255), (255, 136, 38, 255), (228, 98, 38, 255)


def goose(d, x, y):
    """Head and neck of a goose that looks to the right."""
    d.ellipse([x, y, x + 11, y + 9], fill=CREAM)
    d.polygon([(x, y + 5), (x + 7, y + 8), (x + 8, y + 22), (x - 1, y + 22)], fill=CREAM)
    d.line([(x + 1, y + 10), (x, y + 22)], fill=SHADE)
    d.rectangle([x + 7, y + 3, x + 8, y + 4], fill=(62, 122, 184, 255))


def honk():
    i, d = new()
    goose(d, 3, 6)
    d.polygon([(14, 9), (21, 7), (14, 12)], fill=BILL)
    d.polygon([(14, 13), (20, 17), (13, 15)], fill=BILL2)
    for a, b in (((25, 5), (29, 2)), ((26, 11), (30, 11)), ((25, 17), (29, 20))):
        d.line([a, b], fill=(232, 74, 58, 255), width=2)
    return outline(i)


def carry():
    i, d = new()
    d.ellipse([2, 15, 23, 28], fill=CREAM)
    d.arc([5, 17, 19, 27], 20, 160, fill=SHADE)
    d.polygon([(18, 18), (21, 6), (27, 6), (24, 24)], fill=CREAM)
    d.ellipse([19, 2, 28, 9], fill=CREAM)
    d.polygon([(27, 5), (31, 7), (27, 8)], fill=BILL)
    d.point((25, 5), (40, 60, 110, 255))
    c = (124, 124, 134, 255)
    d.ellipse([4, 10, 16, 18], fill=c)
    d.ellipse([11, 6, 18, 13], fill=c)
    d.polygon([(11, 8), (12, 4), (14, 7)], fill=c)
    d.polygon([(15, 7), (18, 4), (18, 9)], fill=c)
    for x in (6, 9):
        d.line([(x, 11), (x, 14)], fill=(60, 60, 70, 255))
    return outline(i)


def tailpull():
    i, d = new()
    for n in range(10):
        c = (124, 124, 134, 255) if n // 2 % 2 else (60, 60, 70, 255)
        d.ellipse([12 + 2 * n, 13 + round(3 * math.sin(n / 2)), 17 + 2 * n, 18 + round(3 * math.sin(n / 2))], fill=c)
    d.ellipse([0, 7, 9, 18], fill=CREAM)
    d.rectangle([5, 10, 6, 11], fill=(62, 122, 184, 255))
    d.polygon([(8, 10), (16, 13), (8, 14)], fill=BILL)
    d.polygon([(8, 16), (16, 18), (8, 18)], fill=BILL2)
    return outline(i)


def wingnap():
    i, d = new()
    for n in range(4):
        d.polygon([(2 + 4 * n, 14 + n), (22, 12), (8 + 5 * n, 27)], fill=CREAM if n % 2 == 0 else (214, 215, 211, 255))
    d.ellipse([16, 9, 25, 18], fill=CREAM)
    l, d2 = new()
    zed(d2, 17, 4, 4)
    zed(d2, 24, 0, 6)
    o = outline(i)
    o.alpha_composite(outline(l))
    return o


def balloon():
    i, d = new()
    for y in range(1, 20):
        r = math.sqrt(max(0, 1 - ((y - 9) / 9) ** 2)) * 10 if y < 9 else 10 - 7 * ((y - 9) / 10) ** 1.6
        for x in range(math.ceil(16 - r - 0.5), math.floor(16 + r + 0.5)):
            u = (x + 0.5 - 16) / max(r, 1)
            g = int((math.asin(max(-1, min(1, u))) / math.pi + 0.5) * 6)
            c = [(222, 70, 58), (244, 178, 66)][g % 2] if abs(y - 9.5) > 1.6 else (248, 240, 222)
            f = 1.12 if u < -0.45 else 0.76 if u > 0.55 else 1
            d.point((x, y), (*[min(255, int(v * f)) for v in c], 255))
    for a, b in (((13, 20), (11, 24)), ((18, 20), (20, 24))):
        d.line([a, b], (150, 108, 70, 255))
    d.rectangle((10, 24, 21, 25), (166, 40, 58, 255))
    for y in range(26, 30):
        for x in range(11, 21):
            d.point((x, y), (206, 142, 84, 255) if (x + y // 2 * 2) % 4 < 2 else (172, 108, 62, 255))
    return outline(i)


ICONS = {
    "heat": balloon,
    "honk": honk,
    "carry": carry,
    "tailpull": tailpull,
    "wingnap": wingnap,
    "aim": bazooka,
    "button": case,
    "catch": butterfly,
    "duel": swords,
    "mount": ride,
    "smokering": smoke,
    "tails": love,
    "underwing": wingsleep,
    "yinyang": yinyang,
    "tease": flame,
    "backnap": backsleep,
    "hello": nose,
    "pile": three,
    "rough": paws,
    "snatch": disc,
}


def main():
    sheet = Image.new("RGB", (5 * 140, (len(ICONS) + 4) // 5 * 140), (40, 40, 45))
    for n, (name, draw) in enumerate(ICONS.items()):
        icon = draw()
        icon.save(OUT / f"{name}.png")
        big = icon.resize((128, 128), 0)
        sheet.paste(big, (n % 5 * 140 + 6, n // 5 * 140 + 6), big)
    if len(sys.argv) > 1:
        sheet.save(sys.argv[1])


if __name__ == "__main__":
    main()
