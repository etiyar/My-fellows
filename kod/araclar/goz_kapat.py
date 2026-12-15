#!/usr/bin/env python3
"""Hanim'in sol gozu yok. Saga bakan klipte gorunen goz, sola cevrilince (ayna) gorunmemeli:
bu arac sag sheet'te gozu bulur, kapali goz cizgisiyle degistirir, sonra sol sheet'i aynalayarak yazar.

  python3 kod/araclar/goz_kapat.py SAG_SHEET.png KARE_GENISLIGI SOL_SHEET.png
Goz: zeytin yesili iris + bitisik koyu bebek. Kapali goz: 3 piksel yatay pembe (231,165,158).
"""
import sys
import numpy as np
from PIL import Image
from scipy import ndimage

PEMBE = (231, 165, 158, 255)


def goz_kapat(f):
    f = f.copy()
    r, g, b, a = (f[..., i].astype(int) for i in range(4))
    iris = (a > 0) & (g > r - 12) & (b < 110) & (g > 100)
    if not iris.any():
        return f, False
    lab, n = ndimage.label(ndimage.binary_dilation(iris, iterations=1))
    ys, xs = np.where(lab == (np.bincount(lab[lab > 0]).argmax()))
    y0, y1, x0, x1 = ys.min() - 1, ys.max() + 1, xs.min() - 1, xs.max() + 1
    box = (slice(max(y0, 0), y1 + 1), slice(max(x0, 0), x1 + 1))
    sub = f[box]
    # Iris'e bitisik tum koyu pikseller (bebek, parilti golgesi) de silinir; uzaktaki alin lekesi ayri kalir.
    koyu_tum = (f[..., 3] > 0) & (f[..., :3].astype(int).sum(2) < 420)
    lab2, _ = ndimage.label(ndimage.binary_dilation(iris, iterations=1) | koyu_tum)
    kom = np.zeros(iris.shape, bool)
    for k in np.unique(lab2[ndimage.binary_dilation(iris, iterations=1)]):
        if k:
            c = lab2 == k
            if c.sum() < 40:  # alin lekesi ve kontur buyuk, goz kume kucuk kalir
                kom |= c
    koyu = kom[box]
    halka = f[max(y0 - 2, 0):y1 + 3, max(x0 - 2, 0):x1 + 3].reshape(-1, 4)
    halka = halka[(halka[:, 3] > 0) & (halka[:, :3].astype(int).sum(1) > 600)]
    kurk = np.array(sorted(map(tuple, halka))[len(halka) // 2]) if len(halka) else np.array([246, 242, 231, 255])
    ic = (sub[..., 3] > 0) & (iris[box] | koyu)
    sub[ic] = kurk
    cy, cx = (ys.min() + ys.max()) // 2, (xs.min() + xs.max()) // 2
    # Goz cevresinde kalan kucuk koyu artiklar (bebek golgesi, parilti): <=8 piksellik bilesenler silinir.
    pen = (slice(max(cy - 7, 0), cy + 8), slice(max(cx - 9, 0), cx + 10))
    koyu2 = (f[..., 3] > 0) & (f[..., :3].astype(int).sum(2) < 400)
    lab3, n3 = ndimage.label(koyu2, structure=np.ones((3, 3)))
    for k in range(1, n3 + 1):
        c = lab3 == k
        if c.sum() <= 8 and c[pen].any():
            f[c] = kurk
    for dx in (-1, 0, 1):
        if f[cy, cx + dx, 3] > 0:
            f[cy, cx + dx] = PEMBE
    return f, True


def main(sag, fw, sol):
    a = np.asarray(Image.open(sag).convert("RGBA")).copy()
    n = a.shape[1] // int(fw)
    out = []
    for i in range(n):
        f, ok = goz_kapat(a[:, i * int(fw):(i + 1) * int(fw)])
        print(f"kare {i}: goz {'kapatildi' if ok else 'BULUNAMADI'}")
        out.append(f[:, ::-1])
    Image.fromarray(np.concatenate(out, axis=1)).save(sol)


if __name__ == "__main__":
    main(*sys.argv[1:4])
