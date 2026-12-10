"""Gemini'ye yuklenecek referans sayfasi: kare hucreli macenta izgara, satir/kare etiketi ve
karakterden bagimsiz duz gri dort ayakli siluet pozlari (yalnizca yerlesim ve poz icin).

Kullanim: python3 referans.py <cikti.png> klip:kare [klip:kare ...]
Ornek:    python3 referans.py poz_hareket_a.png kosma:6 sinsi_yuruyus:8
Pozu olmayan klipler (oturma, gerinme, esneme...) bos hucre olarak cizilir.
"""
import math
import sys

from PIL import Image, ImageDraw

SS = 3  # supersampling
GRI = (110, 110, 118)
ACIK = (150, 150, 158)
MACENTA = (255, 0, 255)
CIZGI = (205, 0, 205)
YAZI = (255, 255, 255)


def _kalin(d, p0, p1, w, renk):
    d.line([p0, p1], fill=renk, width=int(w))
    r = w / 2
    for x, y in (p0, p1):
        d.ellipse([x - r, y - r, x + r, y + r], fill=renk)


def _bacak(d, kalca, ust, alt, a_kalca, a_diz, renk, w):
    """Acilar dikeyden, +ileri (saga). Diz acisi a_kalca'ya gore geriye katlanir."""
    dx, dy = math.sin(a_kalca), math.cos(a_kalca)
    diz = (kalca[0] + ust * dx, kalca[1] + ust * dy)
    a2 = a_kalca - a_diz
    ayak = (diz[0] + alt * math.sin(a2), diz[1] + alt * math.cos(a2))
    _kalin(d, kalca, diz, w, renk)
    _kalin(d, diz, ayak, w * 0.85, renk)
    return ayak


def _govde(d, m, pitch, boy, yuk, bas_alcak, kuyruk_yukari, renk):
    """Yan gorunum govde, boyun, bas ve kuyruk. m = govde merkezi. Sag ust: omuz, sol: kalca."""
    cx, cy = m
    c, s = math.cos(pitch), math.sin(pitch)
    omuz = (cx + c * boy / 2, cy - s * boy / 2)
    kalca = (cx - c * boy / 2, cy + s * boy / 2)
    # govde: iki daire arasi kalin cizgi
    _kalin(d, kalca, omuz, yuk, renk)
    # boyun ve bas
    bas_y = omuz[1] + (yuk * 0.25 if bas_alcak else -yuk * 0.55)
    bas_x = omuz[0] + yuk * 0.95
    _kalin(d, (omuz[0] - 2, omuz[1] - yuk * 0.1), (bas_x, bas_y), yuk * 0.55, renk)
    d.ellipse([bas_x - yuk * 0.5, bas_y - yuk * 0.42, bas_x + yuk * 0.62, bas_y + yuk * 0.42], fill=renk)
    # kuyruk
    ky = kalca[1] - (boy * 0.35 if kuyruk_yukari else -boy * 0.1)
    _kalin(d, (kalca[0], kalca[1] - yuk * 0.1), (kalca[0] - boy * 0.45, ky), yuk * 0.22, renk)
    return omuz, kalca


def _pozlar(klip, n):
    """Kare basina ayar listesi. Her ayar: govde yuksekligi, pitch, bacak acilari (4), bas, kuyruk."""
    L = []
    t = lambda i: i / n
    if klip in ("yurume", "sinsi_yuruyus"):
        alcak = klip == "sinsi_yuruyus"
        A = 0.40 if not alcak else 0.55
        for i in range(n):
            ph = [0.0, 0.25, 0.5, 0.75]  # uzak arka, uzak on, yakin arka, yakin on
            legs = []
            for p in ph:
                x = t(i) + p
                a = A * math.sin(2 * math.pi * x)
                kal = max(0.0, math.cos(2 * math.pi * x)) * (0.9 if not alcak else 0.7)
                legs.append((a, kal))
            L.append(dict(boy_y=0 if not alcak else 22, pitch=0.0, legs=legs, bas_alcak=True, kuyruk=False,
                          govde_boy=1.0))
    elif klip == "kosma":
        for i in range(n):
            x = t(i)
            toplan = math.cos(2 * math.pi * x)  # +1 toplu, -1 gergin
            on = 0.75 * math.sin(2 * math.pi * x)
            arka = -0.75 * math.sin(2 * math.pi * x + 0.6)
            legs = [(arka, 0.9 * max(0, toplan)), (on, 0.9 * max(0, toplan)),
                    (arka * 0.9, 0.9 * max(0, toplan)), (on * 0.9, 0.9 * max(0, toplan))]
            L.append(dict(boy_y=-10 * (1 - toplan) / 2, pitch=0.12 * toplan, legs=legs, bas_alcak=False,
                          kuyruk=True, govde_boy=1.0 + 0.18 * (1 - toplan) / 2))
    elif klip == "atlama":
        # 8 kare: 2 cokme, 1 itme, 3 havada, 2 inis
        yuk = [30, 40, 0, -45, -60, -45, 10, 35][:n]
        for i in range(n):
            hava = yuk[i] < -20
            if i < 2:
                legs = [(-0.9, 1.2), (0.9, 1.2), (-0.8, 1.2), (0.8, 1.2)]
            elif i == 2:
                legs = [(-0.4, 0.2), (0.3, 0.2), (-0.4, 0.2), (0.3, 0.2)]
            elif hava:
                legs = [(-0.9, 0.3), (1.0, 0.2), (-0.9, 0.3), (1.0, 0.2)]
            else:
                legs = [(-0.3, 0.6), (0.4, 0.6), (-0.3, 0.6), (0.4, 0.6)]
            L.append(dict(boy_y=yuk[i], pitch=0.25 if i in (2, 3) else (-0.15 if i in (5, 6) else 0.0), legs=legs,
                          bas_alcak=i < 2, kuyruk=hava, govde_boy=1.0 if i > 1 else 0.85))
    elif klip == "pati_vurma_DEVRE_DISI":
        # oturur govde, on pati kare kare yukari ve asagi
        for i in range(n):
            a = math.sin(math.pi * i / max(1, n - 1))  # 0 -> 1 -> 0
            L.append(dict(otur=True, pati=-0.2 + 2.0 * a, boy_y=0, pitch=0.0, legs=None, bas_alcak=False,
                          kuyruk=False, govde_boy=1.0))
    else:
        return None
    return L


def _kare_ciz(d, pose, cx, yer, olcek):
    """pose'u hucre merkezi cx ve zemin cizgisi yer'e gore cizer (supersampled koordinat)."""
    boy = 70 * olcek * pose.get("govde_boy", 1.0)
    yuk = 30 * olcek
    ust, alt = 28 * olcek, 28 * olcek
    w = 9 * olcek
    if pose.get("otur"):
        m = (cx - 2 * olcek, yer - 38 * olcek)
        omuz, kalca = _govde(d, m, 0.95, boy * 0.85, yuk, False, False, GRI)
        # arka bacak katli (oturma)
        d.ellipse([kalca[0] - 16 * olcek, kalca[1] - 6 * olcek, kalca[0] + 16 * olcek, kalca[1] + 14 * olcek], fill=GRI)
        _kalin(d, (kalca[0] + 6 * olcek, yer - 8 * olcek), (kalca[0] + 28 * olcek, yer - 3 * olcek), w, ACIK)
        # uzak on bacak duz
        _kalin(d, (omuz[0] - 2 * olcek, omuz[1] + 6 * olcek), (omuz[0] - 2 * olcek, yer - 3 * olcek), w, ACIK)
        # yakin on bacak: pati vurusu
        a = pose["pati"]
        _bacak(d, (omuz[0] + 3 * olcek, omuz[1] + 6 * olcek), ust, alt, a, 0.3, GRI, w)
        return
    m = (cx, yer - (ust + alt) * 0.92 * 1.0 + pose["boy_y"] * olcek * 0.6 - 0)
    omuz, kalca = _govde(d, m, pose["pitch"], boy, yuk, pose["bas_alcak"], pose["kuyruk"], GRI)
    renkler = [ACIK, ACIK, GRI, GRI]
    kal_pts = [kalca, omuz, kalca, omuz]
    for (a, kal), renk, k in zip(pose["legs"], renkler, kal_pts):
        _bacak(d, (k[0], k[1] + yuk * 0.2), ust, alt, a, kal, renk, w)


def referans_yaz(hedef, satirlar, hucre=256):
    """satirlar: [(klip_adi, kare_sayisi)]. Kare hucreli, etiketli, pozlu referans sayfasi."""
    cols = max(n for _, n in satirlar)
    W, H = cols * hucre, len(satirlar) * hucre
    im = Image.new("RGB", (W * SS, H * SS), MACENTA)
    d = ImageDraw.Draw(im)
    olcek = hucre / 215 * SS
    for r, (klip, n) in enumerate(satirlar):
        pozlar = _pozlar(klip, n)
        for c in range(n):
            x0, y0 = c * hucre * SS, r * hucre * SS
            d.rectangle([x0 + 4 * SS, y0 + 4 * SS, x0 + (hucre - 5) * SS, y0 + (hucre - 5) * SS], outline=CIZGI, width=2 * SS)
            if pozlar:
                _kare_ciz(d, pozlar[c], x0 + hucre * SS // 2, y0 + int(hucre * 0.82 * SS), olcek)
    im = im.resize((W, H), Image.LANCZOS)
    d = ImageDraw.Draw(im)
    for r, (klip, n) in enumerate(satirlar):
        d.text((10, r * hucre + 8), f"ROW {r + 1}: {klip}", fill=YAZI)
        for c in range(n):
            d.text((c * hucre + hucre - 30, r * hucre + 8), f"F{c + 1}", fill=YAZI)
    im.save(hedef)
    return hedef


def ornek_sayfa_yaz(hedef, karakter_klasoru, satirlar, hucre=256):
    """Var olan bir karakterin gercek kareleriyle ornek sayfa. satirlar: [(runtime_klip, etiket)].
    Hucre kare, zemin cizgisi sabit, macenta zemin. Dosya yoksa None doner."""
    import json
    from pathlib import Path
    paket = Path(karakter_klasoru) / "paketler" / "temel"
    try:
        rt = json.loads((paket / "runtime.json").read_text(encoding="utf-8"))["clips"]
        for c, _ in satirlar:
            if c not in rt or not (paket / rt[c]["sheet"]).exists():
                return None
    except (OSError, KeyError, ValueError):
        return None
    cols = max(rt[c]["frame_count"] for c, _ in satirlar)
    im = Image.new("RGB", (cols * hucre, len(satirlar) * hucre), MACENTA)
    d = ImageDraw.Draw(im)
    for r, (c, etiket) in enumerate(satirlar):
        v = rt[c]
        sh = Image.open(paket / v["sheet"]).convert("RGBA")
        fw, fh = v["frame_w"], v["frame_h"]
        k = max(1, int(hucre * 0.9 // max(fw, fh)))
        for i in range(v["frame_count"]):
            x0, y0 = i * hucre, r * hucre
            d.rectangle([x0 + 4, y0 + 4, x0 + hucre - 5, y0 + hucre - 5], outline=CIZGI, width=2)
            f = sh.crop((i * fw, 0, (i + 1) * fw, fh)).resize((fw * k, fh * k), Image.NEAREST)
            im.paste(f, (x0 + (hucre - f.width) // 2, y0 + int(hucre * 0.92) - (v["ground_y"] + 1) * k), f)
            d.text((x0 + hucre - 30, y0 + 8), f"F{i + 1}", fill=YAZI)
        d.text((10, r * hucre + 8), f"ROW {r + 1}: {etiket}", fill=YAZI)
    im.save(hedef)
    return hedef


if __name__ == "__main__":
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    satir = [(a.split(":")[0], int(a.split(":")[1])) for a in sys.argv[2:]]
    print("yazildi:", referans_yaz(sys.argv[1], satir))
