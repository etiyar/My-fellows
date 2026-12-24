"""Does a character jump sideways when it stays in place and the clip changes? Same rules for every character.

  python kod/araclar/kayma.py                  # everyone in kediler/
  python kod/araclar/kayma.py <folder> ...     # a local character (for example dagitim/kediler/ejderya)
  python kod/araclar/kayma.py --duzelt <folder>   # moves the clips in the air back into place

The app places every frame by its middle. So if the middle of the body moves from one clip to the next,
the character jumps on screen. While lying down the pose changes a lot, so the back edge is measured instead.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

KOK = Path(__file__).resolve().parents[2]
PAY = 16  # pixels: the largest natural difference in the cats is 11
# (clips, compared with): a held character is compared with sitting, the end of a flight with the flying loop.
GRUPLAR = ((("lift", "held", "drop"), "sit_breath"), (("glide", "brake", "touch"), "fly"))
YATIS = ("lie", "sleepin", "sleep")
YATIS_PAYI = 24  # largest step of the back edge from one frame to the next: 17 in the cats, 85 in the faulty Bal


def _klipler(dip):
    return json.loads((dip / "runtime.json").read_text(encoding="utf-8"))["clips"]


def _kareler(dip, k):
    a = np.array(Image.open(dip / k["sheet"]).convert("RGBA"))
    return [a[:, i * k["frame_w"]:(i + 1) * k["frame_w"]] for i in range(k["frame_count"])]


def _bul(klipler, ad, yon):
    return next((x for x in (f"{ad}_{yon}", ad) if x in klipler and not (x == ad and yon == "left")), None)


def merkez(dip, k):
    """Where the body sits left to right, compared with the middle of the frame (median over the frames)."""
    return float(np.median([np.nonzero(f[..., 3])[1].mean() - k["frame_w"] / 2 for f in _kareler(dip, k)]))


def sapmalar(klasor):
    """[(clip, compared with, pixels)]: every jump larger than PAY."""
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
                    m = -m  # the sitting clip without a direction faces right; a clip facing left is compared with its mirror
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
        # Along the chain the back edge must not jump from one frame to the next.
        for (a0, v0), (a1, v1) in zip(kenarlar, kenarlar[1:]):
            if abs(v1 - v0) > YATIS_PAYI:
                sonuc.append((a1, a0, v1 - v0))
                break
    return sonuc


def duzelt(klasor):
    """Moves clips in the air to where the compared clip is (the frame gets wider if needed). Returns the fixed clips."""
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
                print(f"{k.name}/{a}: moved {d:+d} px")
        for a, r, f in sapmalar(k):
            duzelebilir = not onar and a.rsplit("_", 1)[0] not in YATIS
            print(f"JUMP {k.name}/{a}: jumps {f:+d} px compared with {r}. Check the drawing{' or run with --duzelt' if duzelebilir else ''}")
            kotu += 1
    print(f"characters: {len(klasorler)}, jumps: {kotu}")
    return 1 if kotu else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
