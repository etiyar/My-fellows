#!/usr/bin/env python3
"""Taşıma sayfasının iki referansı: gri manken ızgarası (kedilere ortak) ve karakterin boy/poz sayfası.

  python3 kod/araclar/manken_tasima.py manken CIKTI.png
  python3 kod/araclar/manken_tasima.py poz hanim CIKTI.png
İkisi de aynı ölçektedir (1 çizim pikseli = 4 görüntü pikseli): Gemini boyu buradan alır.
"""
import math
import sys

import numpy as np
from PIL import Image, ImageDraw

import mufredat

OLCEK, HUCRE, SUT, SAT, SS = 4, 120, 4, 3, 2
MACENTA, CIZGI = (255, 0, 255), (225, 0, 225)
YAKIN, UZAK, KONTUR = (168, 168, 176), (118, 118, 128), (60, 60, 68)
K = OLCEK * SS


class Cizer:
    def __init__(self, d, x, y):
        self.d, self.x, self.y = d, x, y  # hücrenin sol üstü (çizim pikseli); y aşağı artar

    def n(self, p):
        return ((self.x + p[0]) * K, (self.y + p[1]) * K)

    def cizgi(self, noktalar, w0, w1, renk):
        """Kalınlığı w0'dan w1'e değişen yumuşak kol ya da kuyruk."""
        P = [np.array(p, float) for p in noktalar]
        egri = []
        for t in np.linspace(0, 1, 40):
            q = list(P)
            while len(q) > 1:
                q = [a * (1 - t) + b * t for a, b in zip(q, q[1:])]
            egri.append((q[0], w0 + (w1 - w0) * t))
        for ek, r in ((1.0, KONTUR), (0, renk)):
            for p, w in egri:
                x, y = self.n(p)
                w = (w / 2 + ek) * K
                self.d.ellipse([x - w, y - w, x + w, y + w], fill=r)

    def elips(self, m, rx, ry, renk, aci=0.0):
        for ek, r in ((1.0, KONTUR), (0, renk)):
            g = []
            for t in np.linspace(0, 2 * math.pi, 60):
                a, b = (rx + ek) * math.cos(t), (ry + ek) * math.sin(t)
                g.append(self.n((m[0] + a * math.cos(aci) - b * math.sin(aci), m[1] + a * math.sin(aci) + b * math.cos(aci))))
            self.d.polygon(g, fill=r)

    def kulak(self, a, b, c):
        self.d.polygon([self.n(a), self.n(b), self.n(c)], fill=YAKIN, outline=KONTUR)

    def on_bas(self, x, y, kapali=False):
        self.kulak((x - 14, y - 6), (x - 12, y - 20), (x - 3, y - 11))
        self.kulak((x + 14, y - 6), (x + 12, y - 20), (x + 3, y - 11))
        self.elips((x, y), 15, 12.5, YAKIN)
        for s in (-6, 6):
            if kapali:
                self.cizgi([(x + s - 2, y), (x + s + 2, y)], 0.6, 0.6, KONTUR)
            else:
                self.elips((x + s, y - 1), 1.6, 1.8, KONTUR)

    def yan_bas(self, x, y, e=0.0):
        """Sağa bakan baş; e: eğim (artı aşağı)."""
        c, s = math.cos(e), math.sin(e)
        q = lambda a, b: (x + a * c - b * s, y + a * s + b * c)
        self.kulak(q(-9, -8), q(-6, -21), q(1, -11))
        self.kulak(q(2, -10), q(7, -20), q(9, -8))
        self.elips((x, y), 13.5, 12, YAKIN, e)
        self.elips(q(11, 4), 4.5, 3.8, YAKIN, e)
        self.elips(q(6, -2), 1.5, 1.8, KONTUR)


def asili(c, kay, kapali=False):
    """Önden, koltuk altından tutulmuş: gövde uzar, arka bacaklar ve kuyruk `kay` kadar yana savrulur."""
    m = 60
    c.cizgi([(m + kay * .5, 84), (m + 4 + kay * 1.6, 96), (m + 11 + kay * 2.8, 112)], 6, 4, UZAK)
    c.cizgi([(m, 38), (m + kay * .1, 60), (m + kay * .5, 84)], 23, 27, YAKIN)
    for s in (-1, 1):
        c.cizgi([(m + s * 8 + kay * .5, 86), (m + s * 9 + kay * .95, 96), (m + s * 8 + kay * 1.35, 107)], 10, 6.5, YAKIN)
        c.cizgi([(m + s * 9, 42), (m + s * 19, 44), (m + s * 23, 53)], 8, 6.5, YAKIN)
    c.on_bas(m, 24, kapali)


def govde(c, kalca, omuz, bel=0.0, w=(25, 23)):
    orta = ((kalca[0] + omuz[0]) / 2, (kalca[1] + omuz[1]) / 2 + bel)
    c.cizgi([kalca, orta, omuz], *w, YAKIN)


def yan(c, kalca, omuz, bas, on, arka, kuyruk, bel=0.0, egim=0.0, w=(25, 23)):
    """on/arka: [(diz, pati) yakın, (diz, pati) uzak]."""
    c.cizgi(kuyruk, 6, 4.5, UZAK)
    c.cizgi([(kalca[0] + 3, kalca[1] + 5), *arka[1]], 10, 6, UZAK)
    c.cizgi([(omuz[0] + 3, omuz[1] + 6), *on[1]], 9, 6, UZAK)
    govde(c, kalca, omuz, bel, w)
    c.cizgi([omuz, bas], 19, 16, YAKIN)
    c.cizgi([(kalca[0] - 1, kalca[1] + 4), *arka[0]], 13, 6.5, YAKIN)
    c.cizgi([(omuz[0] - 1, omuz[1] + 6), *on[0]], 10, 6.5, YAKIN)
    c.yan_bas(*bas, egim)


Z = 113  # zemin satırı


def manken(yol):
    im = Image.new("RGB", (SUT * HUCRE * K, SAT * HUCRE * K), MACENTA)
    d = ImageDraw.Draw(im)
    for i in range(SUT + 1):
        d.line([(i * HUCRE * K, 0), (i * HUCRE * K, im.height)], fill=CIZGI, width=K // 2)
    for j in range(SAT + 1):
        d.line([(0, j * HUCRE * K), (im.width, j * HUCRE * K)], fill=CIZGI, width=K // 2)
    H = lambda s, k: Cizer(d, k * HUCRE, s * HUCRE)
    asili(H(0, 0), 0); asili(H(0, 1), -11); asili(H(0, 2), 11); asili(H(0, 3), 0, True)
    # Satır 2: kaldırılma, dönme, düşüş, yere yaklaşma
    yan(H(1, 0), (42, 84), (60, 46), (70, 28), [((74, 56), (80, 65)), ((78, 50), (87, 57))],
        [((36, 100), (40, Z - 3)), ((48, 100), (54, Z - 3))], [(38, 90), (22, 96), (14, Z - 6)], egim=-.15)
    yan(H(1, 1), (38, 60), (72, 46), (88, 33), [((78, 66), (84, 74)), ((86, 62), (95, 69))],
        [((36, 80), (32, 92)), ((46, 78), (46, 90))], [(34, 60), (18, 54), (14, 34)], bel=-3)
    yan(H(1, 2), (36, 56), (74, 54), (91, 43), [((78, 76), (80, 92)), ((86, 74), (92, 90))],
        [((32, 76), (34, 92)), ((44, 76), (46, 92))], [(32, 54), (18, 44), (20, 22)], bel=-7)
    yan(H(1, 3), (36, 50), (74, 62), (92, 56), [((84, 82), (92, 98)), ((90, 80), (101, 95))],
        [((28, 66), (34, 80)), ((40, 68), (47, 82))], [(32, 46), (18, 34), (24, 14)], bel=-5, egim=.15)
    # Satır 3: ön pati değer, çömelir, doğrulur, yan oturur
    yan(H(2, 0), (36, 62), (72, 82), (91, 74), [((80, 98), (86, Z - 3)), ((86, 98), (96, Z - 3))],
        [((26, 78), (32, 92)), ((38, 80), (46, 94))], [(32, 58), (18, 44), (22, 24)], bel=-4, egim=.1)
    yan(H(2, 1), (38, 94), (74, 95), (94, 88), [((78, 108), (86, Z - 3)), ((86, 108), (96, Z - 3))],
        [((28, 106), (40, Z - 3)), ((42, 108), (52, Z - 3))], [(30, 94), (14, 96), (8, 82)], bel=-5, egim=.08, w=(27, 23))
    yan(H(2, 2), (38, 84), (73, 80), (90, 64), [((74, 98), (77, Z - 3)), ((82, 98), (87, Z - 3))],
        [((30, 98), (37, Z - 3)), ((42, 100), (48, Z - 3))], [(32, 80), (18, 74), (16, 54)], bel=-2)
    c = H(2, 3)  # yan oturuş
    c.cizgi([(36, 102), (18, 106), (20, 82), (22, 70)], 7, 6, UZAK)
    c.cizgi([(68, 74), (72, 92), (74, Z - 3)], 9, 6, UZAK)
    c.elips((45, 95), 17, 16, YAKIN)
    c.cizgi([(46, 88), (54, 74), (64, 60)], 29, 21, YAKIN)
    c.cizgi([(62, 74), (63, 92), (64, Z - 3)], 10, 6.5, YAKIN)
    c.cizgi([(44, 106), (54, Z - 3)], 9, 6, YAKIN)
    c.yan_bas(71, 43)
    im.resize((SUT * HUCRE * OLCEK, SAT * HUCRE * OLCEK), Image.LANCZOS).save(yol)


def poz(ad, yol, klipler=(("sit_breath", 0), ("turn_right", -1), ("stand_right", -1), ("pounce_right", 5))):
    p = mufredat.Paket(mufredat.KOK / "kediler" / ad)
    a = np.full((HUCRE, HUCRE * len(klipler), 3), MACENTA, np.uint8)
    for i, (k, f) in enumerate(klipler):
        kare = p.kare(k, f % p.klipler[k]["frame_count"])[..., :]
        ys, xs = np.where(kare[..., 3] > 0)
        kare = kare[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
        h, w = kare.shape[:2]
        y, x = Z - h, i * HUCRE + (HUCRE - w) // 2
        m = kare[..., 3] > 0
        a[y:y + h, x:x + w][m] = kare[..., :3][m]
    Image.fromarray(a).resize((a.shape[1] * OLCEK, a.shape[0] * OLCEK), Image.NEAREST).save(yol)


DOGAL = (("sit_breath", 0), ("turn_right", -1), ("walk_right", 2), ("pounce_right", 3), ("pounce_right", 5),
         ("pounce_right", 6), ("stretch_right", 3), ("roll_right", 6), ("swat_right", 3))


def dogal(ad, yol, sutun=3, gen=128, yuk=124, olcek=5):
    """Onaylı ve doğal duran kareler: Gemini anatomiyi (diz, dirsek, omuz, karın) buradan öğrenir."""
    p = mufredat.Paket(mufredat.KOK / "kediler" / ad)
    sat = -(-len(DOGAL) // sutun)
    a = np.full((yuk * sat, gen * sutun, 3), MACENTA, np.uint8)
    for i, (k, f) in enumerate(DOGAL):
        kare = p.ham(k, f % p.klipler[k]["frame_count"])
        ys, xs = np.where(kare[..., 3] > 0)
        kare = kare[ys.min():ys.max() + 1, xs.min():xs.max() + 1][:yuk - 6]
        h, w = kare.shape[:2]
        y, x = (i // sutun + 1) * yuk - 4 - h, (i % sutun) * gen + (gen - w) // 2
        m = kare[..., 3] > 0
        a[y:y + h, x:x + w][m] = kare[..., :3][m]
    Image.fromarray(a).resize((a.shape[1] * olcek, a.shape[0] * olcek), Image.NEAREST).save(yol)


def izgara(yol, sutun=3, satir=2, gen=128, yuk=144, olcek=5):
    im = Image.new("RGB", (sutun * gen * olcek, satir * yuk * olcek), MACENTA)
    d = ImageDraw.Draw(im)
    for i in range(1, sutun):
        d.line([(i * gen * olcek, 0), (i * gen * olcek, im.height)], fill=CIZGI, width=3)
    for j in range(1, satir):
        d.line([(0, j * yuk * olcek), (im.width, j * yuk * olcek)], fill=CIZGI, width=3)
    im.save(yol)


if __name__ == "__main__":
    k = sys.argv[1]
    if k == "manken":
        manken(sys.argv[2])
    elif k == "izgara":
        izgara(sys.argv[2])
    else:
        {"poz": poz, "dogal": dogal}[k](sys.argv[2], sys.argv[3])
