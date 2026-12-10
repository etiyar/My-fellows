"""Yeni karakter ekleme sihirbazi: komutlari hazirlar, gelen gorselleri isler, karakteri tek dosyaya paketler.

  python karakter_ekle.py yeni "Pamuk" --tur dort_ayak --kimlik "kremrengi tekir, sol kulagi kiyik, yesil gozler"
  python karakter_ekle.py isle pamuk          # uretim/ham/ icine koyduklarini isler, paketler, denetler
  python karakter_ekle.py disa-aktar pamuk    # pamuk.karakter (tek dosya) uretir
  python karakter_ekle.py liste               # turler ve klipler

Akis: `yeni` bir komut klasoru olusturur (uretim/promptlar/<anahtar>/). Her komutu gorsel uretici
ile calistir, ciktiyi uretim/ham/ icine `<anahtar>_<klip>.jpeg` adiyla koy (kimlik sayfasi icin
`<anahtar>_kimlik.jpeg`, renk referansi olarak kullanilir). Sonra `isle`.
"""
import argparse
import json
import re
import sys
import zipfile
from pathlib import Path

KOK = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))

# Klip adi (dosya eki) -> motorun eylem adi (pet.json "canvas" anahtari)
EYLEM = {
    "oturma_nefes": "sit", "oturma_goz_kirpma": "sit", "yurume": "walk", "kosma": "run",
    "gerinme": "stretch", "esneme": "yawn", "yuvarlanma": "roll", "pati_vurma": "swat",
    "sinsi_yuruyus": "stalk", "atlama": "pounce", "top_vurus": "ballhit",
}
PROFILLER = ("sakin_nazli", "enerjik_deli", "dengeli", "tembel", "hareketli")

KLIP_KOMUTU = """Generate an image (wide landscape). The attached image is the approved pixel-art look sheet of {ad} ({kimlik}).
Create a {klip} sprite sheet of {ad}: exactly {kare} frames in one single row, evenly spaced, each frame the same size{yon}.
Motion: {hareket}
The body stays in place in every frame (no travel across the sheet), all feet on the same ground line, same scale in every frame, same colours and markings as the attached sprite.
Style: hard square pixels, 1 pixel dark outline, no anti-aliasing, no blur.
Background: flat pure magenta #FF00FF, no text, no numbers."""

KIMLIK_KOMUTU = """Generate an image. Attached: photos of {ad}.
Draw ONE pixel-art sprite of {ad}: side view, facing right, sitting, full body.
Identity: {kimlik}.
Style: hard square pixels, 1 pixel dark outline, no anti-aliasing, no blur, no gradient, no shadow, about 64 to 80 pixels tall at 1:1.
Background: flat pure magenta #FF00FF, no text, no numbers."""


def yollar(kok=None):
    k = Path(kok) if kok else KOK
    return {
        "kok": k, "turler": k / "rehber" / "turler", "onayli": k / "uretim" / "onayli",
        "ham": k / "uretim" / "ham", "promptlar": k / "uretim" / "promptlar", "kediler": k / "kediler",
    }


def tur_oku(tur, kok=None):
    p = yollar(kok)["turler"] / f"{tur}.json"
    if not p.exists():
        adlar = sorted(x.stem for x in yollar(kok)["turler"].glob("*.json"))
        raise SystemExit(f"bilinmeyen tur '{tur}'. Turler: {', '.join(adlar)}")
    return json.loads(p.read_text(encoding="utf-8"))


def anahtar_yap(ad):
    tablo = str.maketrans("ığüşöçİĞÜŞÖÇ", "igusocIGUSOC")
    s = re.sub(r"[^a-z0-9]+", "", ad.translate(tablo).lower())
    if not s:
        raise SystemExit("ad harf ya da rakam icermeli; --anahtar ile elle ver")
    return s


def kanvas_yaz(tur):
    """Tur sablonundaki tuvalleri motorun eylem adlarina cevirir (ilk klip kazanir)."""
    cv = {}
    for k in tur["klipler"]:
        cv.setdefault(EYLEM.get(k["ad"], k["ad"]), list(k["tuval"]))
    return cv


def yeni(ad, tur_adi, anahtar=None, kimlik="", asimetrik=False, profil="dengeli", renk=None, isaret=None, kok=None):
    y = yollar(kok)
    tur = tur_oku(tur_adi, kok)
    key = anahtar or anahtar_yap(ad)
    if profil not in PROFILLER:
        raise SystemExit(f"profil su olmali: {', '.join(PROFILLER)}")
    pet = y["onayli"] / f"{key}.pet.json"
    if pet.exists():
        raise SystemExit(f"{key} zaten var: {pet}")
    y["onayli"].mkdir(parents=True, exist_ok=True)
    meta = {
        "name": ad, "profile": profil, "tur": tur_adi,
        "icon": {"body": renk or [220, 215, 205], "mark": isaret or [110, 90, 80], "marks": []},
        "canvas": kanvas_yaz(tur),
    }
    if asimetrik:
        meta["asymmetric"] = True
    pet.write_text(json.dumps(meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    kim = kimlik.strip() or "describe fur or skin, colours, markings and which side they are on"
    klasor = y["promptlar"] / key
    klasor.mkdir(parents=True, exist_ok=True)
    (klasor / "00_kimlik.md").write_text(
        f"# {ad}: kimlik sayfasi\n\nFotograflari ekle, komutu calistir, ciktiyi `uretim/ham/{key}_kimlik.jpeg` olarak kaydet.\n"
        f"Beğenmedigin her tur icin yalniz bir seyi degistir.\n\n```\n{KIMLIK_KOMUTU.format(ad=ad, kimlik=kim)}\n```\n",
        encoding="utf-8")
    liste = ["# Yapilacaklar", "", f"- [ ] 00_kimlik.md -> `uretim/ham/{key}_kimlik.jpeg` (onayla)"]
    for i, k in enumerate(tur["klipler"], 1):
        yon = ", facing right" if k["yonlu"] else ""
        komut = KLIP_KOMUTU.format(ad=ad, kimlik=kim, klip=k["ad"].replace("_", " "), kare=k["kare"], yon=yon, hareket=k["hareket"])
        zor = "ZORUNLU" if k["zorunlu"] else "isteğe bağlı"
        (klasor / f"{i:02d}_{k['ad']}.md").write_text(
            f"# {ad}: {k['ad']} ({zor})\n\nKimlik sayfasini ekle, komutu calistir, ciktiyi "
            f"`uretim/ham/{key}_{k['ad']}.jpeg` olarak kaydet.\nKare: {k['kare']}, tuval: {k['tuval'][0]}x{k['tuval'][1]}.\n\n```\n{komut}\n```\n",
            encoding="utf-8")
        liste.append(f"- [ ] {i:02d}_{k['ad']}.md ({zor}) -> `uretim/ham/{key}_{k['ad']}.jpeg`")
    liste += ["", f"Sonra: `python kod/araclar/karakter_ekle.py isle {key}`"]
    (klasor / "YAPILACAKLAR.md").write_text("\n".join(liste) + "\n", encoding="utf-8")
    y["ham"].mkdir(parents=True, exist_ok=True)
    return key, klasor


def ham_dosyalar(key, kok=None):
    """uretim/ham icinde <anahtar>_<klip>.(jpeg|jpg|png) dosyalari: {klip: yol}."""
    ham = yollar(kok)["ham"]
    bulunan = {}
    if not ham.exists():
        return bulunan
    for p in sorted(ham.iterdir()):
        m = re.fullmatch(rf"{re.escape(key)}_(.+)\.(jpe?g|png)", p.name, re.I)
        if m:
            bulunan[m.group(1).lower()] = p
    return bulunan


def isle(key, kok=None, paketle_calistir=True):
    import dogrula
    import paketle
    import sheet_cikar
    y = yollar(kok)
    meta_yol = y["onayli"] / f"{key}.pet.json"
    if not meta_yol.exists():
        raise SystemExit(f"{key} yok. Once: karakter_ekle.py yeni")
    meta = json.loads(meta_yol.read_text(encoding="utf-8"))
    tur = tur_oku(meta.get("tur", "dort_ayak"), kok)
    klipler = {k["ad"]: k for k in tur["klipler"]}
    ham = ham_dosyalar(key, kok)
    palet = None
    if "kimlik" in ham:
        palet = sheet_cikar.palet_oku(str(ham["kimlik"]))
    islenen, atlanan = [], []
    for ad, yol in ham.items():
        if ad == "kimlik":
            continue
        k = klipler.get(ad)
        if not k:
            atlanan.append(f"{yol.name}: bu turde '{ad}' klibi yok")
            continue
        kareler, altlar, P = sheet_cikar.kareleri_cikar(str(yol), k["kare"])
        if palet is not None:
            kareler = [sheet_cikar.palete_yuvarla(f, palet) for f in kareler]
        w, h = k["tuval"]
        buyuk = (max(f.shape[1] for f in kareler), max(f.shape[0] for f in kareler))
        if buyuk[0] > w or buyuk[1] > h:
            atlanan.append(f"{yol.name}: kare {buyuk[0]}x{buyuk[1]} tuvale ({w}x{h}) sigmiyor (periyot {P:.2f}); komutu ya da --periyot'u gozden gecir")
            continue
        sheet_cikar.yaz(sheet_cikar.tuvale_oturt(kareler, altlar, w, h, k["havada"]), key, ad, k["ms"], tek_yon=not k["yonlu"])
        islenen.append(ad)
    rapor = []
    if paketle_calistir and islenen:
        paketle.paketle(key, rapor)
    sonuc = []
    if paketle_calistir and islenen:
        sonuc, _ = dogrula.hayvan_denetle(key)
    return islenen, atlanan, rapor, sonuc


def disa_aktar(key, hedef=None, kok=None):
    """kediler/<key>/ klasorunu <key>.karakter (zip) dosyasina yazar."""
    y = yollar(kok)
    kd = y["kediler"] / key
    rt = kd / "paketler" / "temel" / "runtime.json"
    if not rt.exists():
        raise SystemExit(f"{key} paketlenmemis (once isle ya da paketle.py)")
    hedef = Path(hedef) if hedef else y["kok"] / f"{key}.karakter"
    with zipfile.ZipFile(hedef, "w", zipfile.ZIP_DEFLATED) as z:
        if (kd / "kedi.json").exists():
            z.write(kd / "kedi.json", "kedi.json")
        z.write(rt, "paketler/temel/runtime.json")
        for p in sorted((kd / "paketler" / "temel" / "sheets").glob("*.png")):
            z.write(p, f"paketler/temel/sheets/{p.name}")
    return hedef


def liste_yaz(kok=None):
    for p in sorted(yollar(kok)["turler"].glob("*.json")):
        t = json.loads(p.read_text(encoding="utf-8"))
        print(f"{t['tur']}: {t['baslik']}")
        for k in t["klipler"]:
            print(f"   {'*' if k['zorunlu'] else ' '} {k['ad']:20} {k['kare']:2} kare  {k['tuval'][0]}x{k['tuval'][1]}")
        print(f"   ({t['not']})")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sp = ap.add_subparsers(dest="komut", required=True)
    a = sp.add_parser("yeni")
    a.add_argument("ad")
    a.add_argument("--tur", default="dort_ayak")
    a.add_argument("--anahtar")
    a.add_argument("--kimlik", default="")
    a.add_argument("--asimetrik", action="store_true", help="tek tarafli isaret var (leke, goz, kulak): aynalama uyarisi")
    a.add_argument("--profil", default="dengeli", choices=PROFILLER)
    a.add_argument("--renk", help="simge ana rengi r,g,b")
    a.add_argument("--isaret", help="simge leke rengi r,g,b")
    b = sp.add_parser("isle")
    b.add_argument("anahtar")
    c = sp.add_parser("disa-aktar")
    c.add_argument("anahtar")
    c.add_argument("--hedef")
    sp.add_parser("liste")
    s = ap.parse_args(argv)
    rgb = lambda v: [int(x) for x in v.split(",")] if v else None
    if s.komut == "yeni":
        key, klasor = yeni(s.ad, s.tur, s.anahtar, s.kimlik, s.asimetrik, s.profil, rgb(s.renk), rgb(s.isaret))
        print(f"hazir: {key}\nkomutlar: {klasor}\nYAPILACAKLAR.md dosyasindan basla.")
    elif s.komut == "isle":
        islenen, atlanan, rapor, sonuc = isle(s.anahtar)
        print("islenen:", ", ".join(islenen) or "yok")
        for t in atlanan:
            print("ATLANDI:", t)
        for r in rapor:
            print("paket:", r)
        for sev, klip, kod, msg in sonuc:
            print(f"  {sev:6} {klip:20} {kod:10} {msg}")
        if not islenen:
            print("uretim/ham/ icinde islenecek dosya yok (ad bicimi: <anahtar>_<klip>.jpeg)")
    elif s.komut == "disa-aktar":
        print("yazildi:", disa_aktar(s.anahtar, s.hedef))
    else:
        liste_yaz()
    return 0


if __name__ == "__main__":
    sys.exit(main())
