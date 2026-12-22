#!/usr/bin/env python3
"""Taşıma sayfasını (3x2 kare: asılı, solda, sağda, göz kırpma, kaldırılma, düşüş) onaylı sheet'lere çevirir.

  python3 kod/araclar/tasima_kes.py uretim/ham/Refik_tasima.png refik [--onizleme onizleme.png]

Boyu kendisi bulur: asılı karelerin başı, önden oturan karakterin başıyla aynı boya gelene kadar kesim ölçüsünü arar.
Mor saçağı temizler, renkleri onaylı sheet'lerin renklerine çeker, asılı kareleri başa göre hizalar.
Tek taraflı işareti olan karakterde (pet.json "asymmetric") sola bakan kareler ayrıca elden geçmelidir (goz_kapat.py).
"""
import argparse
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

import boy
import mufredat
import paketle
import sheet_cikar

ONAYLI = mufredat.KOK / "uretim/onayli"
TABAN = 6  # asılı karede ilk karenin ayağı altında kalan pay: sallanan ayak daha aşağı iner


def palet(ad, n=160):
    say = {}
    for f in ONAYLI.glob(f"{ad}_*_sheet*.png"):
        a = np.array(Image.open(f).convert("RGBA"))
        u, k = np.unique(a[a[..., 3] > 0][:, :3], axis=0, return_counts=True)
        for x, c in zip(map(tuple, u.tolist()), k.tolist()):  # tolist: uint8 toplamı taşmasın
            say[x] = say.get(x, 0) + c
    t = [x for x, _ in sorted(say.items(), key=lambda q: -q[1]) if not (x[0] > x[1] + 45 and x[2] > x[1] + 45)]
    return np.array(t[:n], np.uint8)


def temizle(g):
    """Kenarda macentaya çalan piksel: çok açıksa zemindir, atılır; değilse aynı koyulukta kontur olur."""
    g = g.copy()
    d = g[..., 3] > 0
    r, y, b = (g[..., i].astype(int) for i in range(3))
    mor = d & (np.minimum(r, b) - y > 22) & ~((r - b > 25) & (r > 190))
    kenar = d & ~ndimage.binary_erosion(d, np.ones((3, 3)))
    at = mor & kenar & (r + y + b > 560)
    g[at, 3] = 0
    m = mor & ~at
    g[m, :3] = np.clip((r[m] * .3 + y[m] * .5 + b[m] * .2)[:, None] * np.array([1.05, .95, .92]), 0, 255)
    return g


def dar(g):
    ys, xs = np.where(g[..., 3] > 0)
    return g[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def kes(yol, ad, olcu, satir=2, sutun=3):
    im = Image.open(yol).convert("RGB")
    W, H = im.size
    o = []
    with tempfile.TemporaryDirectory() as d:
        for r in range(satir):
            p = Path(d) / "s.png"
            im.crop((0, r * H // satir, W, (r + 1) * H // satir)).save(p)
            o += sheet_cikar.kareleri_cikar(p, sutun, periyot=olcu)[0]
    return [temizle(k) for k in o]


def on_kart(p):
    """Önden oturan karakterin başı: kulak ucundan çeneye kadar olan kutu."""
    k = p.ham("sit_breath", 0)
    d = k[..., 3] > 0
    ust = np.where(d.any(1))[0][0]
    xs = np.where(d[ust + 2:ust + 16].any(0))[0]
    return {"olculer": {"on": ["sit_breath", 0, [int(xs[0]), int(ust), int(xs[-1]) + 1, int(ust) + 30]]}}


def koy(g, W, H, x, y):
    h, w = g.shape[:2]
    if x < 0 or y < 0 or x + w > W or y + h > H:
        raise SystemExit(f"kare {w}x{h} tuvale sığmıyor ({W}x{H}, yer {x},{y})")
    c = np.zeros((H, W, 4), np.uint8)
    c[y:y + h, x:x + w] = g
    return c


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("gorsel")
    ap.add_argument("ad")
    ap.add_argument("--onizleme")
    a = ap.parse_args(argv)
    p = mufredat.Paket(mufredat.KOK / "kediler" / a.ad)
    o = boy.Olcu(p, on_kart(p))
    W0 = Image.open(a.gorsel).width
    en = None
    for q in np.arange(2.5, 3.6, 0.1) * W0 / 1152:  # 1152 genişlikte bir çizim pikseli yaklaşık 3 görüntü pikseli
        s = [o.kare(np.pad(dar(k), ((8, 8), (8, 8), (0, 0))))[0] for k in kes(a.gorsel, a.ad, q)[:3]]
        f = abs(float(np.mean(s)) - 1) + float(np.ptp(s))
        if en is None or f < en[0] - 1e-6:
            en = (f, q, s)
    print(f"kesim ölçüsü {en[1]:.2f}, asılı başların boyu {[round(x, 2) for x in en[2]]}")
    if en[0] > 0.08:
        raise SystemExit("başın boyu tutmadı: sayfayı gözle kontrol et")
    pl = palet(a.ad)
    K = [sheet_cikar.palete_yuvarla(dar(k), pl) for k in kes(a.gorsel, a.ad, en[1])]

    W, H = paketle.VARSAYILAN_TUVAL["held"]
    kulak = lambda g: (lambda xs: (xs.min() + xs.max() + 1) / 2)(np.where(g[2:14, :, 3] > 0)[1])
    ust = H - TABAN - K[0].shape[0] + 1
    asili = np.concatenate([koy(k, W, H, int(round(W / 2 - kulak(k))), ust) for k in K[:4]], axis=1)
    tek = {}
    for ek, k in (("lift", K[4]), ("drop", K[5])):
        w, h = paketle.VARSAYILAN_TUVAL[ek]
        tek[ek] = koy(k, w, h, (w - k.shape[1]) // 2, h - 1 - k.shape[0])
    # Asılı duruş öndendir: iki yönde de aynı resimdir, aynalanmaz.
    for ek, g in (("tutulma_sag", asili), ("tutulma_sol", asili), ("kaldirma_sag", tek["lift"]), ("kaldirma_sol", tek["lift"][:, ::-1]),
                  ("dusus_sag", tek["drop"]), ("dusus_sol", tek["drop"][:, ::-1])):
        Image.fromarray(g).save(ONAYLI / f"{a.ad}_{ek}_sheet.png")
    if paketle.meta_oku(a.ad).get("asymmetric"):
        print("UYARI: karakter asimetrik, sola bakan kaldırma ve düşüş kareleri elden geçmeli")
    if a.onizleme:
        im = Image.new("RGB", (W * 4 * 4, (H + 124) * 4), (200, 215, 230))
        im.paste(q := Image.fromarray(asili).resize((W * 16, H * 4), 0), (0, 0), q)
        for i, g in enumerate(tek.values()):
            q = Image.fromarray(g).resize((g.shape[1] * 4, g.shape[0] * 4), 0)
            im.paste(q, (i * 480, H * 4), q)
        im.save(a.onizleme)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
