"""Checks the clips of a packed character automatically.

  python dogrula.py            # every character in kediler/
  python dogrula.py pamuk      # only pamuk
  python dogrula.py pamuk --onizleme   # also writes a 1x, 2x, 3x size preview to uretim/taslak/

Checks (ERROR = fix it before you go on, WARN = look at the picture):
  WARN   kenar        edge: solid pixels touch the frame edge for 4 or more pixels (the drawing may be cut off)
  ERROR  saydamlik    transparency: there are half transparent pixels (pixel art needs 0 or 255 only)
  WARN   adacik       island: a small piece is separate from the body (often a leftover of the image generator)
  WARN   zemin        ground: the frames do not stand on the same ground line (clips on the ground)
  WARN   ayak         feet: the foot point moves between frames (a clip that stays in place will slide)
  WARN   dongu        loop: the step from the last frame back to the first is much rougher than the others
  WARN   asimetri     asymmetry: the character is marked `asymmetric` but the left clips mirror the right ones
                      (a marking on one side moves to the other side)
Only half transparent pixels count as ERROR. The edge and ground limits are rough guesses, so check warnings by eye.
Exit code: 1 if there is an ERROR, else 0. The tool does not decide for you.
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

# Clips in the air or lying down skip the ground and foot checks (there is no useful ground line, or it changes per frame)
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
    """Returns [(level, code, message)]."""
    bulgu = []
    h, w = kareler[0].shape[:2]
    for i, f in enumerate(kareler, 1):
        al = f[..., 3]
        temas = {"ust": int((al[0] > 0).sum()), "alt": int((al[-1] > 0).sum()),
                 "sol": int((al[:, 0] > 0).sum()), "sag": int((al[:, -1] > 0).sum())}
        uzun = {k2: v for k2, v in temas.items() if v >= 4}
        if uzun:
            bulgu.append(("WARN", "kenar", f"frame {i}: the drawing touches the edge {uzun}. It may be cut off, please look at it"))
        kismi = int(((al > 0) & (al < 255)).sum())
        if kismi:
            bulgu.append(("ERROR", "saydamlik", f"frame {i}: {kismi} half transparent pixels. Make them fully solid or fully clear"))
        lab, n = ndimage.label(al > 0, structure=np.ones((3, 3)))
        if n > 1:
            boy = sorted(ndimage.sum(al > 0, lab, range(1, n + 1)), reverse=True)
            kucuk = [int(b) for b in boy[1:] if b <= 12]
            if kucuk:
                bulgu.append(("WARN", "adacik", f"frame {i}: {len(kucuk)} small pieces are separate from the body ({kucuk}). Erase them if they are leftovers"))
    zeminli = not any(ad.startswith(m) for m in ZEMIN_MUAF)
    if zeminli:
        altlar = [alt_ve_ayak(f) for f in kareler]
        a = [x[0] for x in altlar if x[0] is not None]
        if a and max(a) - min(a) > 1:
            bulgu.append(("WARN", "zemin", f"the lowest row changes between {min(a)} and {max(a)} (ground_y {k['ground_y']}). Put all feet on one line"))
        x = [x[1] for x in altlar if x[1] is not None]
        if x and max(x) - min(x) > 6:
            bulgu.append(("WARN", "ayak", f"the foot point moves {max(x) - min(x):.0f} pixels. A clip that stays in place should not slide"))
    if k.get("loop") and len(kareler) >= 3:
        ara = [fark(kareler[i], kareler[i + 1]) for i in range(len(kareler) - 1)]
        kapanis = fark(kareler[-1], kareler[0])
        tipik = float(np.median(ara)) or 0.01
        if kapanis > max(2.0 * tipik, tipik + 0.15):
            bulgu.append(("WARN", "dongu", f"the step from the last frame to the first is rough ({kapanis:.2f}, a normal step is about {tipik:.2f})"))
    return bulgu


def ayna_mi(sag_kareler, sol_kareler):
    """Is every frame of the left clip an exact mirror of the same frame of the right clip?"""
    return len(sag_kareler) == len(sol_kareler) and all(
        s.shape == l.shape and np.array_equal(s[:, ::-1], l) for s, l in zip(sag_kareler, sol_kareler))


def asimetri_bulgulari(rt, kare_cache):
    cikti = []
    for ad in sorted(rt):
        if ad.endswith("_left") and ad[:-5] + "_right" in rt and ayna_mi(kare_cache[ad[:-5] + "_right"], kare_cache[ad]):
            cikti.append(("WARN", ad, "asimetri",
                          "exact mirror of the right clip, so a marking on one side (patch, eye, ear) shows on the wrong side. Draw the left side separately."))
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
            print("preview:", yol)
    return sonuc, len(rt)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("hayvanlar", nargs="*", metavar="character", help="characters to check; all of them if left out")
    ap.add_argument("--onizleme", action="store_true", help="also write size previews")
    a = ap.parse_args(argv)
    adlar = a.hayvanlar or sorted(p.parent.parent.parent.name for p in KEDILER.glob("*/paketler/temel/runtime.json"))
    if not adlar:
        print("No character found in kediler/. Pack one first, then run this again.")
        return 1
    hata = 0
    for ad in adlar:
        sonuc, n = hayvan_denetle(ad, a.onizleme)
        h = sum(1 for s in sonuc if s[0] == "ERROR")
        u = len(sonuc) - h
        print(f"== {ad}: {n} clips, errors: {h}, warnings: {u}")
        for sev, klip, kod, msg in sonuc:
            print(f"  {sev:6} {klip:20} {kod:10} {msg}")
        hata += h
    return 1 if hata else 0


if __name__ == "__main__":
    sys.exit(main())
