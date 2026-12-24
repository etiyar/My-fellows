#!/usr/bin/env python3
"""Hareket müfredatı denetçisi. Kurallar rehber/mufredat.json içindedir.

  python mufredat.py denetle hanim refik            bütün bulguları yazar
  python mufredat.py denetle hanim refik --borc rehber/mufredat_borc.json
                                                    yalnız YENİ bulguda hata verir (CI kapısı)
  python mufredat.py sayfa hanim                    ana sprite sheet (müfredat sırasında) ve json
  python mufredat.py gecis gecisler.tsv             gerçekten oynanan geçişleri ölçer

Yalnız okur: paketlere dokunmaz. Düzeltme ayrı adımdır.
Türler: KOD (kaydırma ya da ölçekle düzelir), CIZIM (yeni kare ister), BAK (göz ister), EKSIK (klip yok).
"""
import argparse, collections, hashlib, json, sys
from pathlib import Path

import numpy as np
from PIL import Image

KOK = Path(__file__).resolve().parents[2]
GEN, YUK, ZEMIN = 340, 260, 210  # ortak tuval: her kare motorun çizdiği yere konur


def mufredat_oku(yol=None):
    return json.loads(Path(yol or KOK / "rehber/mufredat.json").read_text(encoding="utf-8"))


class Paket:
    def __init__(self, klasor):
        self.klasor = Path(klasor)
        self.ad = self.klasor.name
        self.dip = self.klasor / "paketler/temel"
        self.klipler = json.loads((self.dip / "runtime.json").read_text(encoding="utf-8"))["clips"]
        meta = json.loads((self.klasor / "kedi.json").read_text(encoding="utf-8")) if (self.klasor / "kedi.json").exists() else {}
        self.tur = meta.get("tur") or ("ejderha" if any(c.startswith("fly") for c in self.klipler) else "kedi")
        bilgi = KOK / "uretim/onayli" / f"{self.ad}.pet.json"
        bilgi = json.loads(bilgi.read_text(encoding="utf-8")) if bilgi.exists() else {}
        # Sihirbazla açılan karakterin türü şablon adıdır (dort_ayak, kopek); müfredattaki adına çevrilir.
        if "tur" in bilgi and not meta.get("tur"):
            self.tur = next((t for t, v in mufredat_oku()["turler"].items() if v["sablon"]["dosya"] == bilgi["tur"]), self.tur)
        self.asimetrik = bilgi.get("asymmetric", False)
        self.boy_karti = bilgi.get("boy")
        self.kusur = bilgi.get("bilinen_kusur", {})  # gözle bulunan, ölçüyle yakalanamayan kusurlar
        self._s, self._k = {}, {}

    def ham(self, klip, i):
        v = self.klipler[klip]
        if klip not in self._s:
            self._s[klip] = np.array(Image.open(self.dip / v["sheet"]).convert("RGBA"))
        i %= v["frame_count"]
        return self._s[klip][: v["frame_h"], i * v["frame_w"]:(i + 1) * v["frame_w"]]

    def ozet(self, klip):
        """Klibin görüntüsünün ve zamanlamasının özeti: borçtaki klip değişirse borç geçersiz olur."""
        if klip not in self.klipler:
            return "-"
        v = self.klipler[klip]
        self.ham(klip, 0)
        h = hashlib.sha256(json.dumps([v[x] for x in ("frame_w", "frame_h", "frame_count", "ground_y", "frame_ms", "loop")] + v.get("frame_durations", [])).encode())
        h.update(self._s[klip].tobytes())
        return h.hexdigest()[:10]

    def tuval(self):
        """Ortak tuval; buyuk karakterde (Bal) kareler sigacak kadar buyur."""
        v = self.klipler.values()
        zemin = max(ZEMIN, max(k["ground_y"] for k in v))
        return (max(GEN, max(k["frame_w"] for k in v)),
                max(YUK, zemin + max(k["frame_h"] - k["ground_y"] for k in v)), zemin)

    def kare(self, klip, i):
        """Kare, motorun koyduğu yerde: yatayda kare ortası, dikeyde ground_y."""
        v = self.klipler[klip]
        i %= v["frame_count"]
        if (klip, i) not in self._k:
            gen, yuk, zemin = self.tuval()
            o = np.zeros((yuk, gen, 4), np.uint8)
            y, x = zemin - v["ground_y"], gen // 2 - v["frame_w"] // 2
            o[y:y + v["frame_h"], x:x + v["frame_w"]] = self.ham(klip, i)
            self._k[(klip, i)] = o
        return self._k[(klip, i)]


def _kutu(m):
    y, x = np.where(m.any(1))[0], np.where(m.any(0))[0]
    return y[0], y[-1] + 1, x[0], x[-1] + 1


def en_iyi_kayma(a, b, menzil=30):
    """(yerinde, en iyi, dx): b'yi a'ya oturtmak için gereken yatay kaydırma.
    Eşleşme 0..1: iki karede aynı yerde yakın renk oranı."""
    ma, mb = a[..., 3] > 30, b[..., 3] > 30
    if not ma.any() or not mb.any():
        return 0.0, 0.0, 0
    (y0, y1, _, _), (z0, z1, x0, x1) = _kutu(ma), _kutu(mb)
    ust, alt, top = max(y0, z0), min(y1, z1), int(ma.sum() + mb.sum())
    if ust >= alt:
        return 0.0, 0.0, 0
    kb, km = b[ust:alt, x0:x1, :3].astype(np.int16), mb[ust:alt, x0:x1]
    ga = np.pad(a[ust:alt, :, :3].astype(np.int16), ((0, 0), (menzil, menzil), (0, 0)))
    gm = np.pad(ma[ust:alt], ((0, 0), (menzil, menzil)))
    en, yer = (-1.0, 0, 0), 0.0
    for d in range(-menzil, menzil + 1):
        p = np.s_[x0 + menzil + d:x1 + menzil + d]
        ort = gm[:, p] & km
        s = 2 * float((np.abs(ga[:, p][ort] - kb[ort]).sum(1) < 60).sum()) / top
        yer = s if d == 0 else yer
        en = max(en, (s, -abs(d), d))
    return yer, en[0], en[2]


def olcekle(k, s):
    """Kareyi zemin noktasına göre büyütür ya da küçültür (en yakın komşu)."""
    yy = np.round((np.arange(YUK) - ZEMIN) / s + ZEMIN).astype(int)
    xx = np.round((np.arange(GEN) - GEN / 2) / s + GEN / 2).astype(int)
    o = k[np.clip(yy, 0, YUK - 1)][:, np.clip(xx, 0, GEN - 1)].copy()
    o[(yy < 0) | (yy >= YUK)] = 0
    o[:, (xx < 0) | (xx >= GEN)] = 0
    return o


def ayni_siluet(a, b):
    ma, mb = a[..., 3] > 30, b[..., 3] > 30
    return (ma & mb).sum() >= 0.985 * (ma | mb).sum()


def olcek_bul(a, b):
    """b'nin a'ya göre boyu: (oran, bu oranla eşleşme). 1.30 = b yüzde 30 büyük çizilmiş."""
    e = (0, 1.0)
    for s in np.arange(0.70, 1.451, 0.03):
        e = max(e, (en_iyi_kayma(a, olcekle(b, 1 / s), 14)[1], round(float(s), 2)))
    return e[1], e[0]


def adlar(k):
    if k.get("sol_ek"):  # yana bakan oturuş: sağ yönsüz adla, sol ayrı klip
        return [k["ad"], f"{k['ad']}_left"]
    return [k["ad"]] if k.get("yonsuz") else [f"{k['ad']}_right", f"{k['ad']}_left"]


def poz_karesi(p, tur, poz, yon):
    r = tur["poz_ref"].get(poz)
    if not r:
        return None
    for ad in (f"{r[0]}_{yon}", r[0]):
        if ad in p.klipler:
            if ad == r[0] and yon == "left" and poz != "on_oturma":
                return None  # yönsüz referans yalnız sağa bakar
            return ad, r[1] % p.klipler[ad]["frame_count"]
    return None


def denetle(p, m, yalniz=None):
    """Bütün bulgular. `yalniz`: yalnız bu klibin karelerine bak (testler için hızlı yol)."""
    t, o, b = m["turler"][p.tur], m["olcu"], []

    def ekle(tur, kod, klip, mesaj):
        b.append(dict(karakter=p.ad, tur=tur, kod=kod, klip=klip, mesaj=mesaj, ozet=p.ozet(klip)))

    bilinen = set()
    for k in t["klipler"]:
        var = [a for a in adlar(k) if a in p.klipler]
        bilinen |= set(adlar(k))
        if not var:
            ekle("EKSIK", "klip-yok" if k["zorunlu"] else "istege-bagli-yok", k["ad"], f"ders {k['ders']}: {k['bas']} > {k['son']}")
            continue
        for a in set(adlar(k)) - set(var):
            ekle("EKSIK", "yon-yok", a, "öteki yönü var, bu yönü yok")
        for a in var:
            if yalniz in (None, a):
                klip_denetle(p, t, o, k, a, ekle)
    for a, mesaj in p.kusur.items():
        ekle("CIZIM", "gozle", a, mesaj)
    for a in sorted(set(p.klipler) - bilinen):
        ekle("BAK", "mufredatta-yok", a, "klip pakette var, müfredatta yok")
    # Ulaşılabilirlik: her poza köprüyle gidilip dönülebilmeli (köprüler ters de oynar).
    komsu = collections.defaultdict(set)
    kullanilan = set()
    for k in t["klipler"]:
        if not any(a in p.klipler for a in adlar(k)):
            continue
        kullanilan |= {k["bas"], k["son"]}
        if k["bas"] != k["son"]:
            komsu[k["bas"]].add(k["son"])
            if k["tip"] == "kopru":
                komsu[k["son"]].add(k["bas"])

    def erisim(b0, g):
        gor, sira = {b0}, [b0]
        while sira:
            for q in g[sira.pop()] - gor:
                gor.add(q); sira.append(q)
        return gor
    ters = collections.defaultdict(set)
    for x, ys in list(komsu.items()):
        for y in ys:
            ters[y].add(x)
    ulasan, donen = erisim("yan_oturma", komsu), erisim("yan_oturma", ters)
    for q in sorted(kullanilan - set(m.get("elle_pozlar", []))):  # fareyle girilen poza köprü gerekmez, fizik taşır
        if q not in ulasan:
            ekle("CIZIM", "kopru-yok", q, "bu poza giren köprü klip yok, geçiş sert kesilir")
        if q not in donen:
            ekle("CIZIM", "donus-koprusu-yok", q, "bu pozdan oturuşa dönen köprü klip yok")
    if p.tur != "kedi" and "sit_breath" in p.klipler and t["poz_ref"]["yan_oturma"][0] == "sit_breath" and "sit_breath_left" not in p.klipler:
        ekle("CIZIM", "yonlu-oturma", "sit_breath", "oturma yana bakıyor ama tek yönlü: sola yürüyüp oturunca yüz ters döner")
    return b


def boy_denetle(p, kart):
    """Baş her klipte standart boyda mı (kod/araclar/boy.py). Ölçülemeyen klip burada sayı almaz."""
    if not kart:
        return [dict(karakter=p.ad, tur="BAK", kod="boy-karti-yok", klip="-", ozet="-",
                     mesaj="boy kartı yok: karakterin standart boyu tanımsız, boy denetlenemiyor (rehber/10-boy.md)")]
    import boy
    sapan, yok, _ = boy.denetle(p, kart)
    # Ölçülemeyen klip gözle onaylanır ve görüntüsüne kilitlenir: değişirse borç anahtarı tutmaz, yeniden bakılır.
    return [dict(karakter=p.ad, tur="BAK", kod="boy-gozle", klip=ad, ozet=p.ozet(ad),
                 mesaj="baş ölçülemiyor (dönük, eğik ya da gözü kapalı): boyuna gözle bak") for ad in yok] + [dict(karakter=p.ad, tur="KOD", kod="boy", klip=ad, ozet=p.ozet(ad),
                 mesaj=f"baş standart boyun {s:.2f} katı (kare {', '.join(map(str, kareler))}); duzeltme > boy ile düzelir")
            for ad, s, kareler in sapan]


def klip_denetle(p, t, o, k, a, ekle):
    v = p.klipler[a]
    n, yon = v["frame_count"], "left" if a.endswith("_left") else "right"
    if k["tip"] == "efekt":  # govde yok (ates, duman): bos kare, poz, kayma ve kenar kurali uygulanmaz
        return
    bos = [i + 1 for i in range(n) if not (p.ham(a, i)[..., 3] > 30).any()]
    if bos:
        ekle("CIZIM", "bos-kare", a, f"boş kare: {', '.join(map(str, bos))} (karakter bir an kaybolur)")
        return
    for uc, i in (("bas", 0), ("son", n - 1)):
        if uc == "son" and k["tip"] == "gidis":
            continue  # gidiş döngüsünde son kare ilk kareye bağlanır; poz karesine değil döngüye bakılır
        r = poz_karesi(p, t, k[uc], yon)
        if not r or r == (a, i):
            continue
        ref, kare = p.kare(*r), p.kare(a, i)
        yer, iyi, dx = en_iyi_kayma(ref, kare)
        dikey = max((en_iyi_kayma(ref, np.roll(kare, dy, 0), 4)[1] if abs(dx) <= 4 else
                     en_iyi_kayma(ref, np.roll(np.roll(kare, dy, 0), dx, 1), 4)[1], -abs(dy), dy) for dy in range(-12, 13, 2))
        if abs(dikey[2]) >= 4 and dikey[0] >= o["farkli"] and dikey[0] - iyi >= 0.10:
            ekle("KOD", f"dikey-{uc}", a, f"{k[uc]} karesine göre yaklaşık {dikey[2]:+d} px dikey kaydırılmalı (eşleşme {iyi:.2f} > {dikey[0]:.2f})")
            continue
        if iyi < o["ayni"]:
            s, si = olcek_bul(ref, kare)
            if abs(s - 1) > o["olcek_tolerans"] and si - iyi >= 0.10:
                ekle("KOD", f"olcek-{uc}", a, f"{r[0]} karesine göre %{(s - 1) * 100:+.0f} boyda (eşleşme {iyi:.2f} > {si:.2f})")
                continue
        if iyi >= o["farkli"] and abs(dx) >= o["kayma_px"] and iyi - yer >= 0.10:
            ekle("KOD", f"kayma-{uc}", a, f"{k[uc]} karesine göre {dx:+d} px kaydırılmalı (eşleşme {yer:.2f} > {iyi:.2f})")
        elif iyi < o["farkli"]:
            ekle("CIZIM", f"poz-{uc}", a, f"{k[uc]} karesine benzemiyor (en iyi {iyi:.2f}, kayma {dx:+d})")
        elif iyi < o["ayni"]:
            ekle("BAK", f"poz-{uc}", a, f"{k[uc]} karesine yakın ama aynı değil ({iyi:.2f})")
    if not k.get("yer_degistirir"):
        for i in range(n if v["loop"] and n > 2 and k["tip"] in ("dongu", "gidis") else n - 1):
            yer, iyi, dx = en_iyi_kayma(p.kare(a, i), p.kare(a, i + 1))
            if k["tip"] == "gidis" and ayni_siluet(p.kare(a, i), p.kare(a, i + 1)):
                ekle("BAK", f"olu-kare-{i + 1}", a, f"kare {i + 1} ile {(i + 1) % n + 1} neredeyse aynı: hareket takılır")
            if abs(dx) >= o["sicrama_px"] and iyi >= 0.30 and iyi - yer >= 0.08:
                ekle("KOD", f"sicrama-{i + 1}", a, f"kare {i + 1} > {(i + 1) % n + 1}: gövde {-dx:+d} px sıçrıyor (eşleşme {yer:.2f} > {iyi:.2f})")
    for ad, sut in (("sol", np.s_[:, 0]), ("sag", np.s_[:, -1]), ("ust", np.s_[0])):
        kareler = [i + 1 for i in range(n) if int((p.ham(a, i)[..., 3][sut] > 30).sum()) >= o["kenar_px"]]
        kareler = sorted(set(kareler) | set(v.get("kesik", {}).get(ad, [])))  # boylanmadan önce kesik olanlar
        if kareler:
            ekle("CIZIM", f"kesik-{ad}", a, f"çizim kare kenarında kesik: kare {', '.join(map(str, kareler))}")
    es = a[:-5] + "_right"
    if p.asimetrik and yon == "left" and es in p.klipler and not k["bas"].startswith("uyku") \
            and all(np.array_equal(p.ham(a, i), p.ham(es, i)[:, ::-1]) for i in range(n)):
        ekle("CIZIM", "ayna", a, "sağ klibin birebir aynası: tek taraflı işaret (kör göz) yanlış tarafta")
    if k["tip"] == "dongu" and n == 2:
        d, (x, y) = sum(v.get("frame_durations") or [v["frame_ms"] * n]), o["nefes_dongu_ms"]
        if not x <= d <= y:
            ekle("BAK", "nefes-hizi", a, f"nefes döngüsü {d} ms, beklenen {x} ile {y}")


def anahtar(x):
    """Özet anahtarın parçasıdır: borçtaki klip herhangi biçimde değişirse 'yeni' sayılır ve yeniden karar ister."""
    return f"{x['karakter']}/{x['klip']}/{x['kod']}/{x['tur']}@{x['ozet']}"


def sayfa(p, m, cikti):
    """Ana sprite sheet: satır = klip (müfredat sırası), sabit sütun genişliği, ortak zemin."""
    sira = [a for k in m["turler"][p.tur]["klipler"] for a in adlar(k) if a in p.klipler]
    W = max(p.klipler[a]["frame_w"] for a in sira)
    H = max(p.klipler[a]["frame_h"] - p.klipler[a]["ground_y"] for a in sira) + max(p.klipler[a]["ground_y"] for a in sira)
    g = max(p.klipler[a]["ground_y"] for a in sira)
    s = np.zeros((H * len(sira), W * max(p.klipler[a]["frame_count"] for a in sira), 4), np.uint8)
    atlas = {}
    for r, a in enumerate(sira):
        v = p.klipler[a]
        for i in range(v["frame_count"]):
            y, x = r * H + g - v["ground_y"], i * W + (W - v["frame_w"]) // 2
            s[y:y + v["frame_h"], x:x + v["frame_w"]] = p.ham(a, i)
        atlas[a] = dict(satir=r, kare=v["frame_count"], ms=v.get("frame_durations") or v["frame_ms"], loop=v["loop"])
    cikti = Path(cikti)
    Image.fromarray(s).save(cikti.with_suffix(".png"))
    cikti.with_suffix(".json").write_text(json.dumps(dict(karakter=p.ad, hucre=[W, H], zemin=g, klipler=atlas), ensure_ascii=False, indent=1), encoding="utf-8")


def gecis(paketler, yol, m):
    """TSV: karakter, önceki klip#kare, sonraki klip#kare, adet. Görülen sıçramaları sıklığa göre dizer."""
    top = collections.defaultdict(lambda: [0, 0.0, 0.0, 0])
    for l in Path(yol).read_text(encoding="utf-8").splitlines():
        q = [x for x in l.split("\t") if x != "GEC"]
        p = paketler.get(q[0])
        if not p:
            continue
        (a, fa), (b, fb) = q[1].split("#"), q[2].split("#")
        yer, iyi, dx = en_iyi_kayma(p.kare(a, int(fa)), p.kare(b, int(fb)), 24)
        z = top[(p.ad, a, b)]
        n = int(q[3]); z[0] += n; z[1] += n * yer; z[2] += n * iyi; z[3] = dx
    r = [(k, n, y / n, i / n, d) for k, (n, y, i, d) in top.items()]
    return sorted(r, key=lambda x: -x[1] * (1 - x[2])), sum(x[1] for x in r)


def boy_gecisleri(paketler, yol, kartlar=None):
    """Sanal oyunda GERÇEKTEN oynanan geçişlerde başın boyu sıçrıyor mu? (ölçülen, sıçrayan, ölçülemeyen, liste)"""
    import boy
    olcu, bellek, say, liste = {}, {}, [0, 0, 0], collections.Counter()

    def b(p, x):
        if (p.ad, x) not in bellek:
            klip, i = x.split("#")
            k = p.ham(klip, int(i))
            s, e = olcu[p.ad].kare(k[:, ::-1] if klip.endswith("_left") else k)
            bellek[(p.ad, x)] = s if e <= boy.GUVEN else None
        return bellek[(p.ad, x)]
    for l in Path(yol).read_text(encoding="utf-8").splitlines():
        ad, x, y, n = [q for q in l.split("\t") if q != "GEC"]
        p = paketler.get(ad)
        kart = (kartlar or {}).get(ad) or (p and p.boy_karti)
        if not p or not kart:
            continue
        if ad not in olcu:
            olcu[ad] = kart if isinstance(kart, boy.Olcu) else boy.Olcu(p, kart)
        sx, sy, n = b(p, x), b(p, y), int(n)
        if sx is None or sy is None:
            say[2] += n
        else:
            say[0] += n
            if abs(sy / sx - 1) > boy.TOLERANS + boy.OLCUM_PAYI:
                say[1] += n
                liste[(ad, x, y, round(sy / sx, 2))] += n
    return (*say, liste.most_common(20))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("komut", choices=["denetle", "sayfa", "gecis"])
    ap.add_argument("hedef", nargs="+")
    ap.add_argument("--kok", default=str(KOK / "kediler"))
    ap.add_argument("--borc", help="bilinen bulgular dosyası: yalnız yenisi hata sayılır")
    ap.add_argument("--borc-yaz", action="store_true", help="bugünkü bulguları borç dosyasına yazar (bilinçli karar)")
    ap.add_argument("--json")
    ap.add_argument("--cikti", default=".")
    a = ap.parse_args(argv)
    m, kok = mufredat_oku(), Path(a.kok)
    if a.komut == "gecis":
        pk = {d.name: Paket(d) for d in kok.iterdir() if (d / "paketler/temel/runtime.json").exists()}
        r, n = gecis(pk, a.hedef[0], m)
        kotu = sum(x[1] for x in r if x[2] < m["olcu"]["farkli"])
        print(f"{n} geçiş, {kotu} tanesi (%{100 * kotu / max(1, n):.1f}) eşiğin altında")
        for (k, x, y), c, yer, iyi, d in r[:40]:
            print(f"{c:7} {k:8} {x} > {y}: {yer:.2f}, kaydırınca {iyi:.2f} ({d:+d} px)")
        olculen, sicrayan, olculemeyen, liste = boy_gecisleri(pk, a.hedef[0])
        print(f"BOY: {olculen} geçiş ölçüldü, {sicrayan} tanesinde (%{100 * sicrayan / max(1, olculen):.1f}) baş yüzde 8'den çok boy değiştiriyor; {olculemeyen} geçiş ölçülemedi")
        for (ad, x, y, s), c in liste:
            print(f"  {c:7} {ad:8} {x} > {y}: {s:.2f} kat")
        return 1 if sicrayan > 0.01 * max(1, olculen) else 0
    if a.komut == "sayfa":
        for h in a.hedef:
            sayfa(Paket(kok / h), m, Path(a.cikti) / f"{h}_ana_sayfa")
        return 0
    hepsi = [x for h in a.hedef for q in [Paket(kok / h)] for x in denetle(q, m) + boy_denetle(q, q.boy_karti)]
    if a.json:
        Path(a.json).write_text(json.dumps(hepsi, ensure_ascii=False, indent=1), encoding="utf-8")
    if a.borc and a.borc_yaz:
        eski = json.loads(Path(a.borc).read_text(encoding="utf-8")) if Path(a.borc).exists() else []
        kalan = [x for x in eski if x.split("/")[0] not in a.hedef]  # öteki karakterlerin borcuna dokunma
        Path(a.borc).write_text(json.dumps(sorted(kalan + list(map(anahtar, hepsi))), ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        print(f"borç dosyası yazıldı: {len(hepsi)} bulgu")
        return 0
    borc = set(json.loads(Path(a.borc).read_text(encoding="utf-8"))) if a.borc else set()
    yeni = [x for x in hepsi if anahtar(x) not in borc]
    for x in yeni:
        print(f"{x['tur']:6} {x['karakter']}/{x['klip']:20} {x['kod']:18} {x['mesaj']}")
    say = collections.Counter(x["tur"] for x in hepsi)
    print(f"toplam {len(hepsi)} ({', '.join(f'{k} {v}' for k, v in sorted(say.items()))}); yeni {len(yeni)}")
    kapanan = {x for x in borc if x.split("/")[0] in a.hedef} - {anahtar(x) for x in hepsi}
    if kapanan:
        print("DÜZELMİŞ ya da DEĞİŞMİŞ, borç dosyası yenilenmeli:", *sorted(kapanan), sep="\n  ")
    return 1 if yeni or kapanan else 0


if __name__ == "__main__":
    sys.exit(main())
