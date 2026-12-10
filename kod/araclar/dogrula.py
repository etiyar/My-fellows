"""Paketlenmis bir hayvanin kliplerini otomatik denetler.

  python dogrula.py            # kediler/ altindaki tum hayvanlar
  python dogrula.py pamuk      # yalniz pamuk
  python dogrula.py pamuk --onizleme   # uretim/taslak/ altina 1x, 2x, 3x boyut onizlemesi de yaz

Kontroller (HATA = duzeltmeden devam etme, UYARI = gozle bak):
  UYARI  kenar        opak pikseller kare kenarina 4+ piksel boyunca degiyor (kirpilmis olabilir)
  HATA   saydamlik    yari saydam piksel var (piksel sanatinda yalniz 0 ya da 255 olmali)
  UYARI  adacik       ana govdeden kopuk kucuk parca (genelde uretici artigi)
  UYARI  zemin        kareler ayni zemin cizgisine basmiyor (yerdeki klipler icin)
  UYARI  ayak         ayak noktasi kareler arasinda kayiyor (yerinde duran klip kayar)
  UYARI  dongu        dongulu klipte son kareden ilk kareye gecis, normal gecislerden cok daha sert
  UYARI  asimetri     hayvan `asymmetric` isaretliyse sol klipler sagin aynasi (isaret ters tarafa gecer)
Yalniz yari saydam piksel HATA sayilir. Kenar ve zemin esikleri sezgiseldir, uyarilar gozle teyit edilmelidir.
Cikis kodu: HATA varsa 1, yoksa 0. Araç karar vermez: UYARI'lari gozle degerlendir.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

KOK = Path(__file__).resolve().parents[2]
KEDILER = KOK / "kediler"
TASLAK = KOK / "uretim" / "taslak"
ONAYLI = KOK / "uretim" / "onayli"

# Havada ya da yerde yatan klipler zemin ve ayak kontrolunden muaf (zemin cizgisi anlamli degil ya da kareden kareye degisir)
ZEMIN_MUAF = ("run", "pounce", "roll", "lie", "stand", "turn", "sleepin", "sleep", "stretch", "yawn", "swat", "ballhit")


def kareleri_oku(sayfa, fw, n):
    a = np.asarray(Image.open(sayfa).convert("RGBA"))
    return [a[:, i * fw:(i + 1) * fw] for i in range(n)]


def alt_ve_ayak(k):
    ys, xs = np.where(k[..., 3] > 0)
    if len(ys) == 0:
        return None, None
    alt = ys.max()
    return int(alt), float(xs[ys >= alt - 2].mean())


def fark(a, b):
    ma, mb = a[..., 3] > 0, b[..., 3] > 0
    d = ma ^ mb
    both = ma & mb
    d2 = both & (np.abs(a[..., :3].astype(int) - b[..., :3].astype(int)).sum(2) > 60)
    return float((d | d2).sum()) / max(1, int((ma | mb).sum()))


def klip_denetle(ad, k, kareler):
    """Doner: [(seviye, kod, mesaj)]"""
    bulgu = []
    h, w = kareler[0].shape[:2]
    for i, f in enumerate(kareler, 1):
        al = f[..., 3]
        temas = {"ust": int((al[0] > 0).sum()), "alt": int((al[-1] > 0).sum()),
                 "sol": int((al[:, 0] > 0).sum()), "sag": int((al[:, -1] > 0).sum())}
        uzun = {k2: v for k2, v in temas.items() if v >= 4}
        if uzun:
            bulgu.append(("UYARI", "kenar", f"kare {i}: kenara degiyor {uzun} (kirpilmis olabilir, gozle bak)"))
        kismi = int(((al > 0) & (al < 255)).sum())
        if kismi:
            bulgu.append(("HATA", "saydamlik", f"kare {i}: {kismi} yari saydam piksel"))
        lab, n = ndimage.label(al > 0, structure=np.ones((3, 3)))
        if n > 1:
            boy = sorted(ndimage.sum(al > 0, lab, range(1, n + 1)), reverse=True)
            kucuk = [int(b) for b in boy[1:] if b <= 12]
            if kucuk:
                bulgu.append(("UYARI", "adacik", f"kare {i}: ana govdeden kopuk {len(kucuk)} kucuk parca ({kucuk})"))
    zeminli = not any(ad.startswith(m) for m in ZEMIN_MUAF)
    if zeminli:
        altlar = [alt_ve_ayak(f) for f in kareler]
        a = [x[0] for x in altlar if x[0] is not None]
        if a and max(a) - min(a) > 1:
            bulgu.append(("UYARI", "zemin", f"en alt satir {min(a)} ile {max(a)} arasinda degisiyor (ground_y {k['ground_y']})"))
        x = [x[1] for x in altlar if x[1] is not None]
        if x and max(x) - min(x) > 6:
            bulgu.append(("UYARI", "ayak", f"ayak noktasi {max(x) - min(x):.0f} piksel kayiyor (yerinde duran klip kaymamali)"))
    if k.get("loop") and len(kareler) >= 3:
        ara = [fark(kareler[i], kareler[i + 1]) for i in range(len(kareler) - 1)]
        kapanis = fark(kareler[-1], kareler[0])
        tipik = float(np.median(ara)) or 0.01
        if kapanis > max(2.0 * tipik, tipik + 0.15):
            bulgu.append(("UYARI", "dongu", f"son kare -> ilk kare gecisi sert ({kapanis:.2f}, normal gecis ~{tipik:.2f})"))
    return bulgu


def ayna_mi(sag_kareler, sol_kareler):
    """Sol klibin her karesi sag klibin ayni karesinin birebir aynasi mi?"""
    return len(sag_kareler) == len(sol_kareler) and all(
        s.shape == l.shape and np.array_equal(s[:, ::-1], l) for s, l in zip(sag_kareler, sol_kareler))


def asimetri_bulgulari(rt, kare_cache):
    cikti = []
    for ad in sorted(rt):
        if ad.endswith("_left") and ad[:-5] + "_right" in rt and ayna_mi(kare_cache[ad[:-5] + "_right"], kare_cache[ad]):
            cikti.append(("UYARI", ad, "asimetri",
                          "sag klibin birebir aynasi: hayvanin tek tarafli isareti (leke, goz, kulak) ters tarafta gorunur. Ayri sol cizim uret."))
    return cikti


def hayvan_denetle(anahtar, onizleme=False):
    d = KEDILER / anahtar / "paketler" / "temel"
    rt = json.load(open(d / "runtime.json"))["clips"]
    meta = {}
    p = ONAYLI / f"{anahtar}.pet.json"
    if p.exists():
        try:
            meta = json.load(open(p))
        except ValueError:
            pass
    sonuc = []
    kare_cache = {}
    for ad, k in sorted(rt.items()):
        kareler = kareleri_oku(d / k["sheet"], k["frame_w"], k["frame_count"])
        kare_cache[ad] = kareler
        for sev, kod, msg in klip_denetle(ad, k, kareler):
            sonuc.append((sev, ad, kod, msg))
    if meta.get("asymmetric"):
        sonuc += asimetri_bulgulari(rt, kare_cache)
    if onizleme:
        TASLAK.mkdir(parents=True, exist_ok=True)
        for ad in ("sit_breath", "walk_right"):
            if ad not in kare_cache:
                continue
            f = kare_cache[ad][0]
            satir = Image.new("RGBA", (f.shape[1] * 6 + 20, f.shape[0] * 3), (238, 238, 238, 255))
            x = 0
            for olcek in (1, 2, 3):
                im = Image.fromarray(f).resize((f.shape[1] * olcek, f.shape[0] * olcek), Image.NEAREST)
                satir.alpha_composite(im, (x, 0))
                x += im.width + 10
            yol = TASLAK / f"{anahtar}_{ad}_boyutlar.png"
            satir.convert("RGB").save(yol)
            print("onizleme:", yol)
    return sonuc, len(rt)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("hayvanlar", nargs="*")
    ap.add_argument("--onizleme", action="store_true")
    a = ap.parse_args(argv)
    adlar = a.hayvanlar or sorted(p.parent.parent.parent.name for p in KEDILER.glob("*/paketler/temel/runtime.json"))
    if not adlar:
        print("hayvan bulunamadi")
        return 1
    hata = 0
    for ad in adlar:
        sonuc, n = hayvan_denetle(ad, a.onizleme)
        h = sum(1 for s in sonuc if s[0] == "HATA")
        u = len(sonuc) - h
        print(f"== {ad}: {n} klip, {h} hata, {u} uyari")
        for sev, klip, kod, msg in sonuc:
            print(f"  {sev:6} {klip:20} {kod:10} {msg}")
        hata += h
    return 1 if hata else 0


if __name__ == "__main__":
    sys.exit(main())
