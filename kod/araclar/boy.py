#!/usr/bin/env python3
"""Karakter boyu: standart boy, ölçüm ve boylama.

Kural: karakterin başı her harekette aynı boydadır. Standart boy, oturan karakterin başıdır (1.00).
Gövdenin kapladığı yer poza göre değişir (pusuda alçalır, kanat açınca genişler), baş değişmez.
Çizim pikseli hep 1 oyun pikselidir: boy çalışırken değil, paketlenirken düzeltilir.

Boy kartı <karakter>.pet.json > "boy" içindedir:
  "olculer": {"oturan": ["turn_right", 3, [x0, y0, x1, y1]], ...}   başın kare içindeki kutusu (kare pikseli)
Düzeltme <karakter>.pet.json > "duzeltme" > klip > "boy": 1.1 ya da kare başına [1, 1, 1.1, 1.1]

  python boy.py olc hanim refik          her klibin boyunu yazar, sapan varsa 1 döner
  python boy.py olc ejderya --kok <karakter klasörünün üstü> --kart <pet.json>
"""
import argparse
import hashlib
import json
import os
import sys
import tempfile
from pathlib import Path

import numpy as np

import mufredat

TOLERANS = 0.05   # kural: baş en çok yüzde 5 oynar
OLCUM_PAYI = 0.02  # ölçünün kendi hatası için pay: yüzde 7'yi geçen sapma bulgudur
ZEMIN_RENK = (255, 0, 255)


# --- boylama -------------------------------------------------------------------------------------
def _kodla(a):
    a = a.astype(np.int64)
    return np.where(a[..., 3] > 30, (a[..., 0] << 16) | (a[..., 1] << 8) | a[..., 2], -1)


def _coz(o):
    r = np.zeros(o.shape + (4,), np.uint8)
    r[..., 0], r[..., 1], r[..., 2], r[..., 3] = (o >> 16) & 255, (o >> 8) & 255, o & 255, 255
    r[o < 0] = 0
    return r


def _uc_kat(E):
    """Kenara duyarlı 3 kat büyütme (Scale3x): çizgiler basamaklanmaz, yeni renk doğmaz."""
    p = np.pad(E, 1, mode="edge")
    A, B, C = p[:-2, :-2], p[:-2, 1:-1], p[:-2, 2:]
    D, F = p[1:-1, :-2], p[1:-1, 2:]
    G, H, I = p[2:, :-2], p[2:, 1:-1], p[2:, 2:]
    c = (B != H) & (D != F)
    o = np.repeat(np.repeat(E, 3, 0), 3, 1)
    o[0::3, 0::3] = np.where(c & (D == B), D, E)
    o[0::3, 1::3] = np.where(c & (((D == B) & (E != C)) | ((B == F) & (E != A))), B, E)
    o[0::3, 2::3] = np.where(c & (B == F), F, E)
    o[1::3, 0::3] = np.where(c & (((D == B) & (E != G)) | ((D == H) & (E != A))), D, E)
    o[1::3, 2::3] = np.where(c & (((B == F) & (E != I)) | ((H == F) & (E != C))), F, E)
    o[2::3, 0::3] = np.where(c & (D == H), D, E)
    o[2::3, 1::3] = np.where(c & (((D == H) & (E != I)) | ((H == F) & (E != G))), H, E)
    o[2::3, 2::3] = np.where(c & (H == F), F, E)
    return o


def boyla(kare, s, W, H, zemin_eski, zemin_yeni):
    """Kareyi (RGBA) zemin noktası ve yatay orta sabit kalacak biçimde s katına boylar; W x H kareye koyar.
    Her yeni piksel, düştüğü alanın en sık rengidir: ara renk ve yarı saydam piksel oluşmaz."""
    h, w = kare.shape[:2]
    if s == 1:
        b, kat = _kodla(kare), 1
    else:
        b, kat = _uc_kat(_uc_kat(_kodla(kare))), 9
    n = 1 if s == 1 else 7
    pay = (np.arange(n) + 0.5) / n
    # yeni piksel (x, y) alanının kaynak karedeki karşılığı; zemin satırının alt kenarı sabit
    ky = (((np.arange(H)[:, None] + pay) - (zemin_yeni + 1)) / s + zemin_eski + 1) * kat
    kx = (((np.arange(W)[:, None] + pay) - W / 2) / s + w / 2) * kat
    iy, ix = np.floor(ky).astype(int).ravel(), np.floor(kx).astype(int).ravel()
    g = b[np.clip(iy, 0, h * kat - 1)][:, np.clip(ix, 0, w * kat - 1)]
    g[(iy < 0) | (iy >= h * kat)] = -1
    g[:, (ix < 0) | (ix >= w * kat)] = -1
    if n == 1:
        return _coz(g)
    g = np.sort(g.reshape(H, n, W, n).transpose(0, 2, 1, 3).reshape(H, W, n * n), axis=2)
    say, iyi, en = np.ones((H, W), int), np.ones((H, W), int), g[..., 0].copy()
    for i in range(1, n * n):
        say = np.where(g[..., i] == g[..., i - 1], say + 1, 1)
        yeni = say > iyi
        iyi, en = np.where(yeni, say, iyi), np.where(yeni, g[..., i], en)
    if s < 1:  # küçültürken ince koyu kontur silinmesin
        dolu = g >= 0
        isik = np.where(dolu, ((g >> 16) & 255) + ((g >> 8) & 255) + (g & 255), 9999)
        k = np.argsort(isik, axis=2, kind="stable")
        sirali = np.take_along_axis(isik, k, 2)
        esik = int(0.36 * n * n)
        koyu = (sirali[..., esik] < 200) & (dolu.sum(2) > 0.45 * n * n)
        en = np.where(koyu, np.take_along_axis(g, k[..., esik // 2:esik // 2 + 1], 2)[..., 0], en)
    return _coz(en)


def klip_boyla(kareler, oranlar, ground_y):
    """(kareler, yeni genişlik, yeni yükseklik, yeni ground_y). Kare, büyüyen çizimi kesmeyecek kadar büyür."""
    h, w = kareler[0].shape[:2]
    alt = h - 1 - ground_y
    ust = yan = 0
    for k, s in zip(kareler, oranlar):
        ys, xs = np.where(k[..., 3] > 0)
        if len(ys):
            ust = max(ust, (ground_y - ys.min() + 1) * s)
            alt = max(alt, (ys.max() - ground_y) * s)
            yan = max(yan, abs(xs.min() - w / 2) * s, abs(xs.max() + 1 - w / 2) * s)
    H2 = int(max(h, np.ceil(ust) + np.ceil(alt) + 1))
    W2 = int(max(w, 2 * np.ceil(yan) + 2))
    H2, W2 = (H2 + 7) // 8 * 8, (W2 + 7) // 8 * 8
    g2 = H2 - 1 - int(np.ceil(alt))
    return [boyla(k, s, W2, H2, ground_y, g2) for k, s in zip(kareler, oranlar)], W2, H2, g2


# --- ölçüm ---------------------------------------------------------------------------------------
def _duz(k):
    return np.where(k[..., 3:4] > 30, k[..., :3], ZEMIN_RENK).astype(np.float32)


class Olcu:
    def __init__(self, paket, kart):
        self.sablon = {}
        for ad, (klip, i, (x0, y0, x1, y1)) in kart["olculer"].items():
            k = paket.ham(klip, i)
            if klip.endswith("_left"):
                raise SystemExit("boy kartı sağa bakan kare ister")
            p = 3
            k = np.pad(k, ((p, p), (p, p), (0, 0)))[y0:y1 + 2 * p, x0:x1 + 2 * p]
            self.sablon[ad] = _duz(k), k[..., 3] > 30
        # Kimlik; ölçü kareleri ile bu dosyanın kendisidir: kart ya da yöntem değişirse kasadaki sonuç kullanılmaz.
        h = hashlib.sha256(Path(__file__).read_bytes())
        for t, _ in self.sablon.values():
            h.update(repr(t.shape).encode() + t.tobytes())
        self.kimlik = h.hexdigest()[:16]

    def _ara(self, resim, ad, oranlar):
        import cv2
        t, al = self.sablon[ad]
        m = cv2.dilate(al.astype(np.uint8), np.ones((5, 5), np.uint8)).astype(np.float32)
        e = []
        for s in oranlar:
            w, h = max(8, round(t.shape[1] * s)), max(8, round(t.shape[0] * s))
            if h >= resim.shape[0] or w >= resim.shape[1]:
                e.append(1e9)
                continue
            tt = cv2.resize(t, (w, h), interpolation=cv2.INTER_NEAREST)
            mm = cv2.resize(m, (w, h), interpolation=cv2.INTER_NEAREST)
            r = cv2.matchTemplate(resim, tt, cv2.TM_SQDIFF, mask=np.repeat(mm[..., None], 3, 2)) / (mm.sum() * 3)
            r = r[np.isfinite(r)]
            e.append(max(float(r.min()), 0) ** 0.5 if len(r) else 1e9)
        return np.array(e)

    def kare(self, k):
        """(boy, hata): başın standart başa oranı. Hata büyükse baş farklı çizilmiş ya da dönüktür: sayıya güvenilmez."""
        import cv2
        ys, xs = np.where(k[..., 3] > 30)
        if not len(ys):
            return 1.0, 1e9
        r = _duz(k[ys.min():ys.max() + 1, xs.min():xs.max() + 1])
        r = cv2.copyMakeBorder(r, 12, 12, 12, 12, cv2.BORDER_CONSTANT, value=ZEMIN_RENK)
        en = (1.0, 1e9)
        for ad in self.sablon:
            kaba = np.arange(0.62, 1.60, 0.05)
            orta = kaba[self._ara(r, ad, kaba).argmin()]
            S = np.arange(orta - 0.08, orta + 0.09, 0.02)
            e = self._ara(r, ad, S)
            iyi = S[e <= e.min() * 1.02 + 0.5]
            iyi = iyi[abs(iyi - S[e.argmin()]) <= 0.07]
            if e.min() < en[1]:
                en = float(iyi.mean()), float(e.min())
        return en

    def klip(self, p, ad):
        """Klibin güvenilir karelerinin boyları: {kare no: boy}. Aynı görüntü ikinci kez ölçülmez."""
        yon = "sol" if ad.endswith("_left") else "sag"
        dosya = _KASA / f"{self.kimlik}-{yon}-{p.ozet(ad)}.json"
        try:
            return {int(i): s for i, s in json.loads(dosya.read_text(encoding="utf-8")).items()}
        except (OSError, ValueError):
            pass
        o = self._klip(p, ad)
        try:
            _KASA.mkdir(parents=True, exist_ok=True)
            gecici = dosya.with_suffix(f".{os.getpid()}")  # paralel testler yarım dosya okumasın
            gecici.write_text(json.dumps(o), encoding="utf-8")
            gecici.replace(dosya)
        except OSError:
            pass  # kasa yalnız hızlandırır, yazılamazsa ölçüm yine doğrudur
        return o

    def _klip(self, p, ad):
        o = {}
        for i in range(p.klipler[ad]["frame_count"]):
            k = p.ham(ad, i)
            s, e = self.kare(k[:, ::-1] if ad.endswith("_left") else k)
            if e <= GUVEN:
                o[i + 1] = s
        return o


# Ölçüm kasası: aynı görüntü, aynı kart ve aynı yöntem ikinci kez ölçülmez.
_KASA = Path(os.environ.get("BOY_KASA") or Path(tempfile.gettempdir()) / "kedi-boy-kasa")
GUVEN = 58  # bu hatanın üstünde baş "aynı baş" sayılmaz


def kart_oku(ad, yol=None):
    y = Path(yol) if yol else mufredat.KOK / "uretim/onayli" / f"{ad}.pet.json"
    return json.loads(y.read_text(encoding="utf-8")).get("boy") if y.exists() else None


def denetle(p, kart=None):
    """[(klip, boy, kareler)] sapanlar, [klip] ölçülemeyenler, {klip: ortanca}."""
    kart = kart or kart_oku(p.ad)
    if not kart:
        return [], sorted(p.klipler), {}
    o, sapan, yok, orta = Olcu(p, kart), [], [], {}
    for ad in p.klipler:
        d = o.klip(p, ad)
        if not d:
            yok.append(ad)
            continue
        orta[ad] = float(np.median(list(d.values())))
        kotu = {i: s for i, s in d.items() if abs(s - 1) > TOLERANS + OLCUM_PAYI}
        if len(kotu) >= len(d) / 2 or len(kotu) >= 3:
            sapan.append((ad, float(np.median(list(kotu.values()))), sorted(kotu)))
    return sapan, yok, orta


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("komut", choices=["olc"])
    ap.add_argument("hedef", nargs="+")
    ap.add_argument("--kok", default=str(mufredat.KOK / "kediler"))
    ap.add_argument("--kart")
    a = ap.parse_args(argv)
    kotu = 0
    for h in a.hedef:
        sapan, yok, orta = denetle(mufredat.Paket(Path(a.kok) / h), kart_oku(h, a.kart))
        print(f"{h}: {len(orta)} klip ölçüldü, {len(sapan)} sapan; ölçülemeyen (gözle bak): {', '.join(yok) or 'yok'}")
        for ad, s, kareler in sapan:
            print(f"  BOY {h}/{ad}: baş {s:.2f} (kare {', '.join(map(str, kareler))}); duzeltme önerisi \"boy\": {1 / s:.2f} (yazmadan önce gözle bak)")
        kotu += len(sapan)
    return 1 if kotu else 0


if __name__ == "__main__":
    sys.exit(main())
