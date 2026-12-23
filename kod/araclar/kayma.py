"""Karakter yerinde dururken klip degisince yana siciyor mu? Her karakter icin ayni kurallar.

  python kod/araclar/kayma.py                 # kediler/ altindaki herkes
  python kod/araclar/kayma.py <klasor> ...    # yerel karakter (ornek: dagitim/kediler/ejderya)
  python kod/araclar/kayma.py --duzelt <klasor>   # havadaki klipleri yerine kaydirir

Motor her kareyi ortasindan yerlestirir; bu yuzden bedenin agirlik merkezi klipten klibe yer degistirirse
karakter ekranda sicrar. Yatis zincirinde poz cok degistigi icin agirlik merkezi yerine arka kenar olculur.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

KOK = Path(__file__).resolve().parents[2]
PAY = 16  # piksel: kedilerde en buyuk dogal fark 11
# (klipler, neye gore): tutulan karakter oturusa, ucusun sonu ucus dongusune gore durur.
GRUPLAR = ((("lift", "held", "drop"), "sit_breath"), (("glide", "brake", "touch"), "fly"))
YATIS = ("lie", "sleepin", "sleep")
YATIS_PAYI = 24  # arka kenarin bir kareden otekine en buyuk adimi: kedilerde 17, hatali Bal'da 85


def _klipler(dip):
    return json.loads((dip / "runtime.json").read_text(encoding="utf-8"))["clips"]


def _kareler(dip, k):
    a = np.array(Image.open(dip / k["sheet"]).convert("RGBA"))
    return [a[:, i * k["frame_w"]:(i + 1) * k["frame_w"]] for i in range(k["frame_count"])]


def _bul(klipler, ad, yon):
    return next((x for x in (f"{ad}_{yon}", ad) if x in klipler and not (x == ad and yon == "left")), None)


def merkez(dip, k):
    """Klibin bedeninin kare ortasina gore yatay yeri (karelerin ortancasi)."""
    return float(np.median([np.nonzero(f[..., 3])[1].mean() - k["frame_w"] / 2 for f in _kareler(dip, k)]))


def sapmalar(klasor):
    """[(klip, referans, piksel)]: PAY'i asan her sicrama."""
    dip = Path(klasor) / "paketler/temel"
    klipler, sonuc = _klipler(dip), []
    for yon in ("right", "left"):
        for adlar, ref in GRUPLAR:
            r = _bul(klipler, ref, yon) or (ref if ref in klipler else None)
            if not r:
                continue
            for ad in adlar:
                a = _bul(klipler, ad, yon)
                if not a:
                    continue
                m = merkez(dip, klipler[r])
                if ref == "sit_breath" and r == ref and yon == "left":
                    m = -m  # yonsuz oturus saga bakar; sola bakan klip onun aynasiyla karsilastirilir
                fark = merkez(dip, klipler[a]) - m
                if abs(fark) > PAY:
                    sonuc.append((a, r, round(fark)))
        kenarlar = []
        for ad in YATIS:
            a = _bul(klipler, ad, yon)
            if not a:
                continue
            k = klipler[a]
            for f in _kareler(dip, k):
                xs = np.nonzero(f[..., 3])[1]
                kenar = xs.min() if yon == "right" else k["frame_w"] - 1 - xs.max()
                kenarlar.append((a, int(kenar) - k["frame_w"] // 2))
        # Zincir boyunca arka kenar bir kareden otekine sicramamali.
        for (a0, v0), (a1, v1) in zip(kenarlar, kenarlar[1:]):
            if abs(v1 - v0) > YATIS_PAYI:
                sonuc.append((a1, a0, v1 - v0))
                break
    return sonuc


def duzelt(klasor):
    """Havadaki klipleri referansin yerine kaydirir (kare tuvali gerekirse genisler). Doner: duzelen klipler."""
    dip = Path(klasor) / "paketler/temel"
    rt = json.loads((dip / "runtime.json").read_text(encoding="utf-8"))
    duzelen = []
    for a, r, fark in sapmalar(klasor):
        k = rt["clips"][a]
        if a.rsplit("_", 1)[0] in YATIS:
            continue
        kareler = _kareler(dip, k)
        w, h = k["frame_w"], k["frame_h"]
        kutu = [np.nonzero(f[..., 3].any(0))[0] for f in kareler]
        tasma = max(max(fark - x[0], x[-1] - fark - (w - 1), 0) for x in kutu)
        pay = (int(tasma) + 8) // 8 * 8 if tasma else 0
        yeni = np.zeros((h, (w + 2 * pay) * len(kareler), 4), np.uint8)
        for i, f in enumerate(kareler):
            genis = np.zeros((h, w + 2 * pay, 4), np.uint8)
            genis[:, pay:pay + w] = f
            yeni[:, i * (w + 2 * pay):(i + 1) * (w + 2 * pay)] = np.roll(genis, -fark, 1)
        Image.fromarray(yeni).save(dip / k["sheet"])
        k["frame_w"] = w + 2 * pay
        duzelen.append((a, -fark))
    if duzelen:
        (dip / "runtime.json").write_text(json.dumps(rt, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return duzelen


def main(argv):
    onar = "--duzelt" in argv
    klasorler = [Path(x) for x in argv if x != "--duzelt"] or sorted(p.parents[2] for p in (KOK / "kediler").glob("*/paketler/temel/runtime.json"))
    kotu = 0
    for k in klasorler:
        if onar:
            for a, d in duzelt(k):
                print(f"{k.name}/{a}: {d:+d} px kaydirildi")
        for a, r, f in sapmalar(k):
            print(f"KAYMA {k.name}/{a}: {r} klibine gore {f:+d} px sicriyor")
            kotu += 1
    print(f"{len(klasorler)} karakter, {kotu} kayma")
    return 1 if kotu else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
