#!/usr/bin/env python3
"""Ana sayfanın hareketli görsellerini oyunun kendi motorundan üretir: docs/img/vitrin_*.gif, hareket_*.gif

  python3 kod/araclar/vitrin.py            # hepsi
  python3 kod/araclar/vitrin.py tasima     # yalnız biri

Karakterin çizimi ya da davranışı değişince yeniden çalıştır. Kareleri `examples/vitrin.rs` çizer, zemini burası.
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

KOK = Path(__file__).resolve().parents[2]
ZEMIN, OLCEK = 26, 2
# gök (üstten alta 4 bant), güneş ya da ay, bulut, arka tepe, ön tepe, görev çubuğu, çubuk çizgisi
RENK = {
    "tasima": ("#FFE9EF #FFEEEF #FFF3EE #FFF7EC", "#FFD79A", "#FFFFFF", "#F6D3E0", "#CFE8D9", "#FFFDFB", "#E9DDE8"),
    "av": ("#E3F4EA #EAF7EC #F1F9EE #F7FBF0", "#FFE3A3", "#FFFFFF", "#C7E7D3", "#A9D8BD", "#FFFDFB", "#D8E6DC"),
    "yumak": ("#FFEBDD #FFF0E3 #FFF4E8 #FFF8EE", "#FFC9A6", "#FFFFFF", "#FBD8C2", "#F6C3A8", "#FFFDFB", "#EDDDD2"),
    "ev": ("#4B4672 #554F7D #605989 #6C6495", "#FFF1C9", "#7A72A5", "#454068", "#39355A", "#2E2A4A", "#57507F"),
    "dost": ("#EDE4FF #F1E9FF #F5EFFF #F9F4FF", "#FFD6E2", "#FFFFFF", "#DCCDF7", "#C9B6EE", "#FFFDFB", "#E2D8F0"),
}
SIMGE = ("#F7B8CB", "#B9E4CF", "#FFD79A", "#C3B1F0", "#A9D3F2")
IMLEC = """
X..........
XX.........
XoX........
XooX.......
XoooX......
XooooX.....
XoooooX....
XooooooX...
XoooooooX..
XooooooooX.
XoooooXXXXX
XooXooX....
XoX.XooX...
XX..XooX...
X....XooX..
.....XXXX..
""".split()


def zemin(sahne, w, h):
    gok, gunes, bulut, arka, on, cubuk, cizgi = RENK[sahne]
    gok, y0 = gok.split(), h - ZEMIN
    im = Image.new("RGB", (w, h), gok[-1])
    d = ImageDraw.Draw(im)
    for i, r in enumerate(gok):
        d.rectangle((0, y0 * i // 4, w, y0 * (i + 1) // 4), fill=r)
    gx, gy, gr = int(w * 0.84), int(h * 0.27), max(10, h // 13)
    d.ellipse((gx - gr, gy - gr, gx + gr, gy + gr), fill=gunes)
    if sahne == "ev":  # gece: hilal ve yıldızlar
        d.ellipse((gx - gr + 6, gy - gr - 3, gx + gr + 6, gy + gr - 3), fill=gok[1])
        for x, y in ((30, 18), (78, 34), (131, 14), (176, 40), (212, 20), (300, 58), (150, 60)):
            d.point((x, y), fill=gunes)
    else:
        for bx, by, b in ((0.13, 0.2, 1.0), (0.52, 0.12, 0.8)):
            x, y, b = int(w * bx), int(h * by), b * h / 150
            d.rounded_rectangle((x, y, x + 46 * b, y + 9 * b), int(4 * b), fill=bulut)
            d.rounded_rectangle((x + 10 * b, y - 6 * b, x + 32 * b, y + 6 * b), int(5 * b), fill=bulut)
    xs = np.arange(w)
    for renk, taban, gen, dalga, faz in ((arka, 0.36, 0.09, 1.3, 0.4), (on, 0.2, 0.07, 1.9, 2.3)):
        ust = y0 - h * (taban + gen * np.sin(xs / w * np.pi * 2 * dalga + faz))
        for x in xs:
            d.line((int(x), int(ust[x]), int(x), y0), fill=renk)
    d.rectangle((0, y0, w, h), fill=cubuk)
    d.line((0, y0, w, y0), fill=cizgi)
    n, a = len(SIMGE), 20
    for i, r in enumerate(SIMGE):
        x = w // 2 - n * a // 2 + i * a + 4
        d.rounded_rectangle((x, y0 + 8, x + 11, y0 + 19), 3, fill=r)
    return np.array(im)


def imlec_bas(a, x, y):
    for j, satir in enumerate(IMLEC):
        for i, c in enumerate(satir):
            if c != "." and 0 <= y + j < a.shape[0] and 0 <= x + i < a.shape[1]:
                a[y + j, x + i] = (74, 63, 85) if c == "X" else (255, 255, 255)


def uret(sahne):
    with tempfile.TemporaryDirectory() as t:
        ham = Path(t) / "k.bin"
        subprocess.run(["cargo", "run", "--release", "-q", "-p", "kedi-core", "--example", "vitrin", "--", sahne, str(ham)], cwd=KOK / "kod", check=True)
        veri = ham.read_bytes()
    w, h = np.frombuffer(veri, "<u4", 2)
    w, h = int(w), int(h)
    boy, zem, kareler = 8 + w * h * 4, zemin(sahne, w, h).astype(np.uint16), []
    for o in range(8, len(veri), boy):
        x, y = np.frombuffer(veri, "<f4", 2, o)
        k = np.frombuffer(veri, np.uint8, w * h * 4, o + 8).reshape(h, w, 4).astype(np.uint16)
        a = (k[..., 2::-1] + zem * (255 - k[..., 3:]) // 255).clip(0, 255).astype(np.uint8)
        if x >= 0:
            imlec_bas(a, int(x), int(h - ZEMIN - y))
        kareler.append(a)
    # Tek palet: renkler kareden kareye titremez.
    ornek = np.concatenate(kareler[:: max(1, len(kareler) // 14)])
    palet = Image.fromarray(ornek).quantize(255, method=Image.Quantize.MEDIANCUT, dither=0)
    cikti = [Image.fromarray(a).quantize(palette=palet, dither=0).resize((w * OLCEK, h * OLCEK), 0) for a in kareler]
    hedef = KOK / "docs" / "img" / f"vitrin_{sahne}.gif"
    cikti[0].save(hedef, save_all=True, append_images=cikti[1:], duration=40, loop=0, optimize=False, disposal=1)
    print(f"{hedef.name}: {len(cikti)} kare, {hedef.stat().st_size // 1024} KB")


# Bütün hareketler: her karo bir klip, aynı boy ve zemin.
HAREKET = [("yurume", "refik", "walk_right"), ("kosma", "hanim", "run_right"), ("atlama", "refik", "pounce_right"), ("gerinme", "hanim", "stretch_right"),
           ("esneme", "refik", "yawn_right"), ("yalanma", "hanim", "lick_right"), ("yuvarlanma", "hanim", "roll_right"), ("uyku", "refik", "sleep_right")]
KARO = ("#FFF4F7", "#F1FAF4", "#F6F1FF", "#FFF6EC")


def hareketler(w=150, h=110):
    for i, (ad, kedi, klip) in enumerate(HAREKET):
        kok = KOK / "kediler" / kedi / "paketler" / "temel"
        v = json.loads((kok / "runtime.json").read_text(encoding="utf-8"))["clips"][klip]
        sayfa, fw, fh, n = Image.open(kok / v["sheet"]).convert("RGBA"), v["frame_w"], v["frame_h"], v["frame_count"]
        kareler = []
        for k in range(n):
            im = Image.new("RGB", (w, h), KARO[(i + i // 4) % 4])
            ImageDraw.Draw(im).line((18, h - 14, w - 19, h - 14), fill="#D9CFE4")
            q = sayfa.crop((k * fw, 0, (k + 1) * fw, fh))
            im.paste(q, (w // 2 - fw // 2, h - 14 - v["ground_y"]), q)
            kareler.append(im)
        sure = list(v.get("frame_durations") or [v["frame_ms"]] * n)
        if not v["loop"]:
            sure[-1] += 700
        palet = Image.fromarray(np.concatenate([np.array(k) for k in kareler])).quantize(128, method=Image.Quantize.MEDIANCUT, dither=0)
        cikti = [k.quantize(palette=palet, dither=0).resize((w * OLCEK, h * OLCEK), 0) for k in kareler]
        hedef = KOK / "docs" / "img" / f"hareket_{ad}.gif"
        cikti[0].save(hedef, save_all=True, append_images=cikti[1:], duration=sure, loop=0, disposal=1)
        print(f"{hedef.name}: {n} kare, {hedef.stat().st_size // 1024} KB")


if __name__ == "__main__":
    for s in sys.argv[1:] or [*RENK, "hareketler"]:
        hareketler() if s == "hareketler" else uret(s)
