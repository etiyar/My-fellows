#!/usr/bin/env python3
"""Checks the movements against the curriculum. The rules are in rehber/mufredat.json.

  python mufredat.py denetle hanim refik            prints every finding
  python mufredat.py denetle hanim refik --borc rehber/mufredat_borc.json
                                                    fails only on a NEW finding (the CI gate)
  python mufredat.py sayfa hanim                    one main sprite sheet (curriculum order) and a json file
  python mufredat.py gecis gecisler.tsv             measures the transitions that are really played

It only reads: the packs are not changed. Fixing is a separate step.
Finding types:
  KOD    fixable by shifting or scaling the drawing
  CIZIM  needs a new drawing
  BAK    look at it
  EKSIK  a clip is missing
"""
import argparse, collections, hashlib, json, sys
from pathlib import Path

import numpy as np
from PIL import Image

KOK = Path(__file__).resolve().parents[2]
GEN, YUK, ZEMIN = 340, 260, 210  # shared canvas: every frame is put where the app draws it


def mufredat_oku(yol=None):
    return json.loads(Path(yol or KOK / "rehber/mufredat.json").read_text(encoding="utf-8"))


# Clips for one show of the engine (behavior/voyage.rs): no lesson, most pets live without them.
SONRADAN = {"rim"}


class Paket:
    def __init__(self, klasor):
        self.klasor = Path(klasor)
        self.ad = self.klasor.name
        self.dip = self.klasor / "paketler/temel"
        # Drawn scenes have a table and a test of their own (scene_pack.py): their first and last frame are finished cells.
        self.klipler = {a: k for a, k in json.loads((self.dip / "runtime.json").read_text(encoding="utf-8"))["clips"].items() if "scene" not in k and a.rsplit("_", 1)[0] not in SONRADAN}
        meta = json.loads((self.klasor / "kedi.json").read_text(encoding="utf-8")) if (self.klasor / "kedi.json").exists() else {}
        self.tur = meta.get("tur") or ("ejderha" if any(c.startswith("fly") for c in self.klipler) else "kedi")
        bilgi = KOK / "uretim/onayli" / f"{self.ad}.pet.json"
        bilgi = json.loads(bilgi.read_text(encoding="utf-8")) if bilgi.exists() else {}
        # For a character made with the wizard the kind is the template name (dort_ayak, kopek); turn it into the curriculum name.
        if "tur" in bilgi and not meta.get("tur"):
            self.tur = next((t for t, v in mufredat_oku()["turler"].items() if v["sablon"]["dosya"] == bilgi["tur"]), self.tur)
        self.asimetrik = bilgi.get("asymmetric", False)
        self.boy_karti = bilgi.get("boy")
        self.kusur = bilgi.get("bilinen_kusur", {})  # faults found by eye that measuring cannot catch
        self._s, self._k = {}, {}

    def ham(self, klip, i):
        v = self.klipler[klip]
        if klip not in self._s:
            self._s[klip] = np.array(Image.open(self.dip / v["sheet"]).convert("RGBA"))
        i %= v["frame_count"]
        return self._s[klip][: v["frame_h"], i * v["frame_w"]:(i + 1) * v["frame_w"]]

    def ozet(self, klip):
        """Fingerprint of the picture and timing of a clip: if a clip in the debt file changes, the debt ends."""
        if klip not in self.klipler:
            return "-"
        v = self.klipler[klip]
        self.ham(klip, 0)
        h = hashlib.sha256(json.dumps([v[x] for x in ("frame_w", "frame_h", "frame_count", "ground_y", "frame_ms", "loop")] + v.get("frame_durations", [])).encode())
        h.update(self._s[klip].tobytes())
        return h.hexdigest()[:10]

    def tuval(self):
        """Shared canvas; grows for a large character (Bal) so the frames fit."""
        v = self.klipler.values()
        zemin = max(ZEMIN, max(k["ground_y"] for k in v))
        return (max(GEN, max(k["frame_w"] for k in v)),
                max(YUK, zemin + max(k["frame_h"] - k["ground_y"] for k in v)), zemin)

    def kare(self, klip, i):
        """A frame where the app puts it: middle of the frame left to right, ground_y top to bottom."""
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
    """(as is, best, dx): the sideways shift that fits b onto a.
    Match from 0 to 1: the share of pixels with a close colour at the same place in both frames."""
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
    """Enlarges or shrinks a frame around the ground point (nearest neighbour)."""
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
    """Size of b compared with a: (factor, match at that factor). 1.30 = b is drawn 30 percent larger."""
    e = (0, 1.0)
    for s in np.arange(0.70, 1.451, 0.03):
        e = max(e, (en_iyi_kayma(a, olcekle(b, 1 / s), 14)[1], round(float(s), 2)))
    return e[1], e[0]


def adlar(k):
    if k.get("sol_ek"):  # sitting that faces sideways: right has the name without direction, left is a separate clip
        return [k["ad"], f"{k['ad']}_left"]
    return [k["ad"]] if k.get("yonsuz") else [f"{k['ad']}_right", f"{k['ad']}_left"]


def poz_karesi(p, tur, poz, yon):
    r = tur["poz_ref"].get(poz)
    if not r:
        return None
    for ad in (f"{r[0]}_{yon}", r[0]):
        if ad in p.klipler:
            if ad == r[0] and yon == "left" and poz != "on_oturma":
                return None  # a reference without direction only faces right
            return ad, r[1] % p.klipler[ad]["frame_count"]
    return None


def denetle(p, m, yalniz=None):
    """All findings. `yalniz`: look only at the frames of this clip (a fast path for tests)."""
    t, o, b = m["turler"][p.tur], m["olcu"], []

    def ekle(tur, kod, klip, mesaj):
        b.append(dict(karakter=p.ad, tur=tur, kod=kod, klip=klip, mesaj=mesaj, ozet=p.ozet(klip)))

    bilinen = set()
    for k in t["klipler"]:
        var = [a for a in adlar(k) if a in p.klipler]
        bilinen |= set(adlar(k))
        if not var:
            ekle("EKSIK", "klip-yok" if k["zorunlu"] else "istege-bagli-yok", k["ad"], f"clip not drawn yet (lesson {k['ders']}): {k['bas']} > {k['son']}")
            continue
        for a in set(adlar(k)) - set(var):
            ekle("EKSIK", "yon-yok", a, "the other direction exists but this one is missing. Draw it")
        for a in var:
            if yalniz in (None, a):
                klip_denetle(p, t, o, k, a, ekle)
    for a, mesaj in p.kusur.items():
        ekle("CIZIM", "gozle", a, mesaj)
    for a in sorted(set(p.klipler) - bilinen):
        ekle("BAK", "mufredatta-yok", a, "the pack has this clip but the curriculum does not")
    # Reachability: every pose needs a bridge clip into it and back (bridges also play backwards).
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
    for q in sorted(kullanilan - set(m.get("elle_pozlar", []))):  # a pose entered with the mouse needs no bridge, physics carries it
        if q not in ulasan:
            ekle("CIZIM", "kopru-yok", q, "no bridge clip leads into this pose, so the change is a hard cut")
        if q not in donen:
            ekle("CIZIM", "donus-koprusu-yok", q, "no bridge clip leads from this pose back to sitting")
    if p.tur != "kedi" and "sit_breath" in p.klipler and t["poz_ref"]["yan_oturma"][0] == "sit_breath" and "sit_breath_left" not in p.klipler:
        ekle("CIZIM", "yonlu-oturma", "sit_breath", "sitting faces sideways but has one direction only: after walking left the face turns around")
    return b


def boy_denetle(p, kart):
    """Is the head the standard size in every clip (kod/araclar/boy.py)? A clip that cannot be measured gets no number."""
    if not kart:
        return [dict(karakter=p.ad, tur="BAK", kod="boy-karti-yok", klip="-", ozet="-",
                     mesaj="there is no size card, so head size cannot be checked. Add \"boy\" to the pet.json file (rehber/10-size.md)")]
    import boy
    sapan, yok, _ = boy.denetle(p, kart)
    # A clip that cannot be measured is approved by eye and tied to its picture: if it changes, the debt key no longer matches and you look again.
    return [dict(karakter=p.ad, tur="BAK", kod="boy-gozle", klip=ad, ozet=p.ozet(ad),
                 mesaj="the head cannot be measured (turned, tilted or eyes closed): check its size by eye") for ad in yok] + [dict(karakter=p.ad, tur="KOD", kod="boy", klip=ad, ozet=p.ozet(ad),
                 mesaj=f"the head is {s:.2f} times the standard size (frames {', '.join(map(str, kareler))}). Fix it with \"duzeltme\" > \"{ad}\" > \"boy\"")
            for ad, s, kareler in sapan]


def klip_denetle(p, t, o, k, a, ekle):
    v = p.klipler[a]
    n, yon = v["frame_count"], "left" if a.endswith("_left") else "right"
    if k["tip"] == "efekt":  # no body (fire, smoke): the empty frame, pose, shift and edge rules do not apply
        return
    bos = [i + 1 for i in range(n) if not (p.ham(a, i)[..., 3] > 30).any()]
    if bos:
        ekle("CIZIM", "bos-kare", a, f"empty frames: {', '.join(map(str, bos))}. The character vanishes for a moment, draw them")
        return
    for uc, i in (("bas", 0), ("son", n - 1)):
        if uc == "son" and k["tip"] == "gidis":
            continue  # in a walking loop the last frame connects to the first; check the loop, not the pose frame
        r = poz_karesi(p, t, k[uc], yon)
        if not r or r == (a, i):
            continue
        ref, kare = p.kare(*r), p.kare(a, i)
        yer, iyi, dx = en_iyi_kayma(ref, kare)
        dikey = max((en_iyi_kayma(ref, np.roll(kare, dy, 0), 4)[1] if abs(dx) <= 4 else
                     en_iyi_kayma(ref, np.roll(np.roll(kare, dy, 0), dx, 1), 4)[1], -abs(dy), dy) for dy in range(-12, 13, 2))
        if abs(dikey[2]) >= 4 and dikey[0] >= o["farkli"] and dikey[0] - iyi >= 0.10:
            ekle("KOD", f"dikey-{uc}", a, f"move about {dikey[2]:+d} px up or down to fit the {k[uc]} pose (match {iyi:.2f} > {dikey[0]:.2f})")
            continue
        if iyi < o["ayni"]:
            s, si = olcek_bul(ref, kare)
            if abs(s - 1) > o["olcek_tolerans"] and si - iyi >= 0.10:
                ekle("KOD", f"olcek-{uc}", a, f"size differs by {(s - 1) * 100:+.0f}% from the {r[0]} frame (match {iyi:.2f} > {si:.2f})")
                continue
        if iyi >= o["farkli"] and abs(dx) >= o["kayma_px"] and iyi - yer >= 0.10:
            ekle("KOD", f"kayma-{uc}", a, f"move {dx:+d} px sideways to fit the {k[uc]} pose (match {yer:.2f} > {iyi:.2f})")
        elif iyi < o["farkli"]:
            ekle("CIZIM", f"poz-{uc}", a, f"does not look like the {k[uc]} pose (best match {iyi:.2f}, shift {dx:+d})")
        elif iyi < o["ayni"]:
            ekle("BAK", f"poz-{uc}", a, f"close to the {k[uc]} pose but not the same ({iyi:.2f})")
    if not k.get("yer_degistirir"):
        for i in range(n if v["loop"] and n > 2 and k["tip"] in ("dongu", "gidis") else n - 1):
            yer, iyi, dx = en_iyi_kayma(p.kare(a, i), p.kare(a, i + 1))
            if k["tip"] == "gidis" and ayni_siluet(p.kare(a, i), p.kare(a, i + 1)):
                ekle("BAK", f"olu-kare-{i + 1}", a, f"frames {i + 1} and {(i + 1) % n + 1} are almost the same: the movement stutters")
            if abs(dx) >= o["sicrama_px"] and iyi >= 0.30 and iyi - yer >= 0.08:
                ekle("KOD", f"sicrama-{i + 1}", a, f"frame {i + 1} > {(i + 1) % n + 1}: the body jumps {-dx:+d} px (match {yer:.2f} > {iyi:.2f})")
    for ad, sut in (("sol", np.s_[:, 0]), ("sag", np.s_[:, -1]), ("ust", np.s_[0])):
        kareler = [i + 1 for i in range(n) if int((p.ham(a, i)[..., 3][sut] > 30).sum()) >= o["kenar_px"]]
        kareler = sorted(set(kareler) | set(v.get("kesik", {}).get(ad, [])))  # frames that were cut before resizing
        if kareler:
            ekle("CIZIM", f"kesik-{ad}", a, f"the drawing is cut at the frame edge in frames {', '.join(map(str, kareler))}. Draw it smaller or wider")
    es = a[:-5] + "_right"
    if p.asimetrik and yon == "left" and es in p.klipler and not k["bas"].startswith("uyku") \
            and all(np.array_equal(p.ham(a, i), p.ham(es, i)[:, ::-1]) for i in range(n)):
        ekle("CIZIM", "ayna", a, "exact mirror of the right clip: a marking on one side (blind eye) is on the wrong side")
    if k["tip"] == "dongu" and n == 2:
        d, (x, y) = sum(v.get("frame_durations") or [v["frame_ms"] * n]), o["nefes_dongu_ms"]
        if not x <= d <= y:
            ekle("BAK", "nefes-hizi", a, f"one breath takes {d} ms but should take {x} to {y}. Change the frame time")


def anahtar(x):
    """The fingerprint is part of the key: a clip in the debt file that changes in any way counts as 'new' again."""
    return f"{x['karakter']}/{x['klip']}/{x['kod']}/{x['tur']}@{x['ozet']}"


def sayfa(p, m, cikti):
    """Main sprite sheet: one row per clip (curriculum order), fixed column width, shared ground."""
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
    """TSV: character, previous clip#frame, next clip#frame, count. Sorts the jumps by how often they are seen."""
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
    """Does the head size jump in transitions that are REALLY played in the simulated app? (measured, jumping, not measured, list)"""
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
    ap.add_argument("komut", choices=["denetle", "sayfa", "gecis"], metavar="command",
                    help="denetle: check characters. sayfa: make a main sheet. gecis: measure transitions")
    ap.add_argument("hedef", nargs="+", metavar="target", help="character names, or the TSV file for gecis")
    ap.add_argument("--kok", default=str(KOK / "kediler"), help="folder that holds the character folders")
    ap.add_argument("--borc", help="file of known findings: only new ones count as failures")
    ap.add_argument("--borc-yaz", action="store_true", help="write today's findings into the debt file (only as a deliberate decision)")
    ap.add_argument("--json", help="also write all findings to this file")
    ap.add_argument("--cikti", default=".", help="output folder for the main sheet")
    a = ap.parse_args(argv)
    m, kok = mufredat_oku(), Path(a.kok)
    if a.komut == "gecis":
        pk = {d.name: Paket(d) for d in kok.iterdir() if (d / "paketler/temel/runtime.json").exists()}
        r, n = gecis(pk, a.hedef[0], m)
        kotu = sum(x[1] for x in r if x[2] < m["olcu"]["farkli"])
        print(f"transitions: {n}, below the limit: {kotu} ({100 * kotu / max(1, n):.1f}%)")
        for (k, x, y), c, yer, iyi, d in r[:40]:
            print(f"{c:7} {k:8} {x} > {y}: {yer:.2f}, after shifting {iyi:.2f} ({d:+d} px)")
        olculen, sicrayan, olculemeyen, liste = boy_gecisleri(pk, a.hedef[0])
        print(f"SIZE: transitions measured: {olculen}. The head size changes more than 8% in {sicrayan} ({100 * sicrayan / max(1, olculen):.1f}%). Not measured: {olculemeyen}")
        for (ad, x, y, s), c in liste:
            print(f"  {c:7} {ad:8} {x} > {y}: {s:.2f} times")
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
        kalan = [x for x in eski if x.split("/")[0] not in a.hedef]  # do not touch the debt of other characters
        Path(a.borc).write_text(json.dumps(sorted(kalan + list(map(anahtar, hepsi))), ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        print(f"wrote the debt file, findings: {len(hepsi)}")
        return 0
    borc = set(json.loads(Path(a.borc).read_text(encoding="utf-8"))) if a.borc else set()
    yeni = [x for x in hepsi if anahtar(x) not in borc]
    for x in yeni:
        print(f"{x['tur']:6} {x['karakter']}/{x['klip']:20} {x['kod']:18} {x['mesaj']}")
    say = collections.Counter(x["tur"] for x in hepsi)
    print(f"total {len(hepsi)} ({', '.join(f'{k} {v}' for k, v in sorted(say.items()))}); new {len(yeni)}")
    if yeni:
        print("KOD = fixable by shift or scale, CIZIM = needs a new drawing, BAK = look at it, EKSIK = clip missing")
    kapanan = {x for x in borc if x.split("/")[0] in a.hedef} - {anahtar(x) for x in hepsi}
    if kapanan:
        print("FIXED or CHANGED. Update the debt file with --borc-yaz. These entries are out of date:", *sorted(kapanan), sep="\n  ")
    return 1 if yeni or kapanan else 0


if __name__ == "__main__":
    sys.exit(main())
