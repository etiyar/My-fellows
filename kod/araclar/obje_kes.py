#!/usr/bin/env python3
"""Macenta zeminli obje sayfasindan tek tek obje PNG'leri cikarir.

  python3 kod/araclar/obje_kes.py uretim/ham/objeler.jpeg \
      --satirlar "yatak,kutu,yumak,direk;mama_bos,mama_dolu,su_bos,su_dolu" [--periyot 12.5] [--cikti DIR]

Satirlar `;` ile, satirdaki objeler `,` ile ayrilir (soldan saga). Her obje icin:
macenta temizlenir, piksel izgarasi bulunur (`sheet_cikar.periyot_bul`), her mantiksal piksel tek
renge indirilir, renkler ortak dunya paletine (dunya_paleti.json) yuvarlanir ve `obje_<ad>.png`
olarak yazilir. Rapor: her objenin mantiksal boyutu ve (varsa) hedefe orani.
"""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image

import sheet_cikar as sc

HERE = Path(__file__).resolve().parent


def dunya_paleti():
    return np.array([[int(h[i:i + 2], 16) for i in (1, 3, 5)] for h in json.load(open(HERE / "dunya_paleti.json"))], np.uint8)


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("resim")
    ap.add_argument("--satirlar", required=True)
    ap.add_argument("--periyot", type=float, default=None)
    ap.add_argument("--cikti", default=str(sc.ONAYLI))
    ap.add_argument("--palet-yok", action="store_true", help="renkleri dunya paletine yuvarlama")
    a = ap.parse_args(argv)

    satirlar = [[ad.strip() for ad in s.split(",") if ad.strip()] for s in a.satirlar.split(";")]
    seritler = sc.satirlara_bol(a.resim, len(satirlar))
    out = Path(a.cikti)
    out.mkdir(parents=True, exist_ok=True)
    pal = None if a.palet_yok else dunya_paleti()
    # Tek periyot tum sayfa icin (ayni sayfa, ayni piksel boyutu): once her satirdan olc, ortancayi al.
    gecici = []
    for s, adlar in zip(seritler, satirlar):
        p = Path(out) / "_satir.png"
        s.save(p)
        _, _, P = sc.kareleri_cikar(str(p), len(adlar), periyot=a.periyot)
        gecici.append(P)
        p.unlink()
    P = a.periyot or float(np.median(gecici))
    print(f"piksel periyodu: {P:.3f} (satirlara gore {[round(x, 3) for x in gecici]})")
    rapor = {}
    for s, adlar in zip(seritler, satirlar):
        p = Path(out) / "_satir.png"
        s.save(p)
        kareler, altlar, _ = sc.kareleri_cikar(str(p), len(adlar), periyot=P)
        p.unlink()
        for ad, g in zip(adlar, kareler):
            if pal is not None:
                g = sc.palete_yuvarla(g, pal)
            Image.fromarray(g, "RGBA").save(out / f"obje_{ad}.png")
            rapor[ad] = (g.shape[1], g.shape[0])
            print(f"  {ad}: {g.shape[1]}x{g.shape[0]} mantiksal piksel")
    return rapor


if __name__ == "__main__":
    main()
