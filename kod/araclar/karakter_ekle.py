"""Yeni karakter ekleme sihirbazi: komutlari hazirlar, gelen gorselleri isler, karakteri tek dosyaya paketler.

  python karakter_ekle.py yeni "Pamuk" --tur dort_ayak --kimlik "kremrengi tekir, sol kulagi kiyik, yesil gozler"
  python karakter_ekle.py toplu pamuk         # toplu sayfa komutlari ve izgara sablonu (az tur, cok klip)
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
import time
import zipfile
from pathlib import Path

KOK = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))

# Klip adi (dosya eki) -> motorun eylem adi (pet.json "canvas" anahtari)
EYLEM = {
    "oturma_nefes": "sit", "oturma_goz_kirpma": "sit", "yurume": "walk", "kosma": "run",
    "gerinme": "stretch", "esneme": "yawn", "yuvarlanma": "roll", "pati_vurma": "swat",
    "sinsi_yuruyus": "stalk", "atlama": "pounce", "top_vurus": "ballhit",
    "kanat_cirpma": "flap", "ates_ufleme": "breath", "havalanma": "takeoff", "ucus": "fly", "inis": "land",
}
RT_KLIP = {
    "oturma_nefes": "sit_breath", "oturma_goz_kirpma": "sit_blink", "yurume": "walk_right",
    "kosma": "run_right", "gerinme": "stretch_right", "esneme": "yawn_right", "yuvarlanma": "roll_right",
    "pati_vurma": "swat_right", "sinsi_yuruyus": "stalk_right", "atlama": "pounce_right", "top_vurus": "ballhit_right",
    "kanat_cirpma": "flap_right", "ates_ufleme": "breath_right", "havalanma": "takeoff_right", "ucus": "fly_right", "inis": "land_right",
}
ORNEK_KARAKTER = "refik"  # ornek sayfalar bu karakterin gercek karelerinden kurulur
PROFILLER = ("sakin_nazli", "enerjik_deli", "dengeli", "tembel", "hareketli")

KLIP_KOMUTU = """Generate an image (wide landscape). The attached image is the approved pixel-art look sheet of {ad} ({kimlik}).
Create a {klip} sprite sheet of {ad}: exactly {kare} frames in one single row, evenly spaced, each frame the same size{yon}.
Motion: {hareket}
The body stays in place in every frame (no travel across the sheet), all feet on the same ground line, same scale in every frame, same colours and markings as the attached sprite.
Style: hard square pixels, 1 pixel dark outline, no anti-aliasing, no blur.
Background: flat pure magenta #FF00FF, no text, no numbers."""

KIMLIK_KOMUTU = """Generate an image. If photos of {ad} are attached, use them; otherwise invent the design from the identity below.
Draw ONE pixel-art sprite of {ad}: side view, facing right, sitting, full body.
Identity: {kimlik}.
Style: hard square pixels, 1 pixel dark outline, no anti-aliasing, no blur, no gradient, no shadow, about {boy} pixels tall at 1:1.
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


def kanvas_yaz(tur, carpan=1.0):
    """Tur sablonundaki tuvalleri motorun eylem adlarina cevirir (ilk klip kazanir).
    `carpan` > 1: karakter kedilerden buyuk olsun; olculer 16'nin katina yuvarlanir."""
    def b(v):
        return max(16, int(round(v * carpan / 16.0)) * 16) if carpan != 1.0 else v
    cv = {}
    for k in tur["klipler"]:
        cv.setdefault(EYLEM.get(k["ad"], k["ad"]), [b(k["tuval"][0]), b(k["tuval"][1])])
    return cv


def yeni(ad, tur_adi, anahtar=None, kimlik="", asimetrik=False, profil="dengeli", renk=None, isaret=None, kok=None, carpan=1.0, uzerine=False, boy_px=None):
    y = yollar(kok)
    tur = tur_oku(tur_adi, kok)
    key = anahtar or anahtar_yap(ad)
    if profil not in PROFILLER:
        raise SystemExit(f"profil su olmali: {', '.join(PROFILLER)}")
    pet = y["onayli"] / f"{key}.pet.json"
    if pet.exists() and not uzerine:
        raise SystemExit(f"{key} zaten var: {pet} (komutlari yeniden yazmak icin --uzerine-yaz)")
    y["onayli"].mkdir(parents=True, exist_ok=True)
    meta = {
        "name": ad, "profile": profil, "tur": tur_adi,
        "icon": {"body": renk or [220, 215, 205], "mark": isaret or [110, 90, 80], "marks": []},
        "canvas": kanvas_yaz(tur, carpan),
    }
    if asimetrik:
        meta["asymmetric"] = True
    if kimlik.strip():
        meta["identity"] = kimlik.strip()
    pet.write_text(json.dumps(meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    kim = kimlik.strip() or "describe fur or skin, colours, markings and which side they are on"
    klasor = y["promptlar"] / key
    klasor.mkdir(parents=True, exist_ok=True)
    (klasor / "00_kimlik.md").write_text(
        f"# {ad}: kimlik sayfasi\n\nFotograflari ekle, komutu calistir, ciktiyi `uretim/ham/{key}_kimlik.jpeg` olarak kaydet.\n"
        f"Beğenmedigin her tur icin yalniz bir seyi degistir.\n\n```\n{KIMLIK_KOMUTU.format(ad=ad, kimlik=kim, boy=boy_px or "64 to 80")}\n```\n",
        encoding="utf-8")
    liste = ["# Yapilacaklar", "", f"- [ ] 00_kimlik.md -> `uretim/ham/{key}_kimlik.jpeg` (onayla)"]
    for i, k in enumerate(tur["klipler"], 1):
        yon = ", facing right" if k["yonlu"] else ""
        komut = KLIP_KOMUTU.format(ad=ad, kimlik=kim, klip=k["ad"].replace("_", " "), kare=k["kare"], yon=yon, hareket=k["hareket"])
        zor = "ZORUNLU" if k["zorunlu"] else "isteğe bağlı"
        (klasor / f"{i:02d}_{k['ad']}.md").write_text(
            f"# {ad}: {k['ad']} ({zor})\n\nKimlik sayfasini ekle, komutu calistir, ciktiyi "
            f"`uretim/ham/{key}_{k['ad']}.jpeg` olarak kaydet.\nKare: {k['kare']}, tuval: {meta['canvas'].get(EYLEM.get(k['ad'], k['ad']), k['tuval'])[0]}x{meta['canvas'].get(EYLEM.get(k['ad'], k['ad']), k['tuval'])[1]}.\n\n```\n{komut}\n```\n",
            encoding="utf-8")
        liste.append(f"- [ ] {i:02d}_{k['ad']}.md ({zor}) -> `uretim/ham/{key}_{k['ad']}.jpeg`")
    liste += ["", f"Sonra: `python kod/araclar/karakter_ekle.py isle {key}`"]
    (klasor / "YAPILACAKLAR.md").write_text("\n".join(liste) + "\n", encoding="utf-8")
    y["ham"].mkdir(parents=True, exist_ok=True)
    return key, klasor


PAKET_KOMUTU = """Generate an image (wide landscape). The attached image 1 is the approved pixel-art look sheet of {ad} ({kimlik}). Attached image 2 is {ikinci}.
Fill the grid with {n} animation rows of {ad}, top to bottom. Every row is ONE clip, drawn left to right in the exact number of equal frames shown by the boxes in that row:
{satirlar}
{ornek_notu}Rules: the same character, the same colours and markings in every frame and every row; the body stays in place inside its box, all feet on the same ground line, the same scale in every frame; hard square pixels, 1 pixel dark outline, no anti-aliasing, no blur. Keep the flat pure magenta #FF00FF background, no text, no numbers, no box lines in the result."""


ACILAR_KOMUTU = """Generate an image (wide landscape). The attached image 1 is the approved pixel-art look sheet of {ad} ({kimlik}). Attached image 2 is an empty grid of 5 equal square cells in one row.
Draw the SAME character, {ad}, in the 5 cells, left to right, as a turnaround reference sheet. Standing pose, neutral and relaxed, tail and wings as in image 1, all feet on the same ground line, same size in every cell:
Cell 1: front view, facing the viewer.
Cell 2: three-quarter view facing front-left.
Cell 3: side view, facing right.
Cell 4: three-quarter view facing back-right (seen from behind, slightly from the side).
Cell 5: back view, facing away from the viewer.
CRITICAL: identical design, colours, proportions and markings in every cell, matching image 1 exactly. Hard square pixels, 1 pixel dark outline, no anti-aliasing, no blur.
CRITICAL BACKGROUND REQUIREMENT: the entire background must be solid flat magenta, EXACT hex #FF00FF (RGB 255, 0, 255), with NO gradients, NO noise, NO texture, NO shadows. No magenta inside the character. No text, no numbers, no box lines in the result."""


def acilar(key, kok=None):
    """Karakterin ayni anda 5 acisini gosteren tutarlilik referansi icin prompt ve bos izgara."""
    y = yollar(kok)
    meta = json.loads((y["onayli"] / f"{key}.pet.json").read_text(encoding="utf-8"))
    ad, kim = meta.get("name", key), meta.get("identity") or "describe the character"
    klasor = y["promptlar"] / key
    klasor.mkdir(parents=True, exist_ok=True)
    ortak = y["promptlar"] / "_izgaralar"
    ortak.mkdir(parents=True, exist_ok=True)
    izg = ortak / "izgara_acilar.png"
    if not izg.exists():
        izgara_yaz(izg, [("acilar", 5)], hucre=(384, 384))
    md = klasor / "acilar.md"
    md.write_text(
        f"These are the instructions for ONE image generation. Attached with this file, in this order: Image 1: the approved look sheet of {ad} "
        f"(uretim/ham/{key}_kimlik.jpeg). Image 2: {izg.name}.\n\n" + ACILAR_KOMUTU.format(ad=ad, kimlik=kim) + "\n", encoding="utf-8")
    return [izg, md]


def izgara_yaz(hedef, satirlar, hucre=(160, 160)):
    """Macenta zeminli bos izgara: satir basina klibin kare sayisi kadar soluk kutu."""
    from PIL import Image, ImageDraw
    cols = max(n for _, n in satirlar)
    W, H = cols * hucre[0], len(satirlar) * hucre[1]
    im = Image.new("RGB", (W, H), (255, 0, 255))
    d = ImageDraw.Draw(im)
    for r, (_, n) in enumerate(satirlar):
        for c in range(n):
            x0, y0 = c * hucre[0], r * hucre[1]
            d.rectangle([x0 + 2, y0 + 2, x0 + hucre[0] - 3, y0 + hucre[1] - 3], outline=(205, 0, 205))
    im.save(hedef)
    return hedef


def toplu(key, paket_adi=None, kok=None, cikar=()):
    """`yeni` ile acilmis bir karakter icin toplu sayfa komutlari ve izgara sablonu yazar."""
    y = yollar(kok)
    meta = json.loads((y["onayli"] / f"{key}.pet.json").read_text(encoding="utf-8"))
    tur = tur_oku(meta.get("tur", "dort_ayak"), kok)
    klipler = {k["ad"]: k for k in tur["klipler"]}
    paketler = tur.get("paketler", {})
    if paket_adi and paket_adi not in paketler:
        raise SystemExit(f"paket yok: {paket_adi}. Paketler: {', '.join(paketler)}")
    secilen = {paket_adi: paketler[paket_adi]} if paket_adi else paketler
    ad = meta.get("name", key)
    kim = meta.get("identity") or "describe the character"
    klasor = y["promptlar"] / key
    klasor.mkdir(parents=True, exist_ok=True)
    yazilan = []
    for pad, adlar in secilen.items():
        adlar = [a for a in adlar if a not in cikar]
        if not adlar:
            continue
        satirlar = [(a, klipler[a]["kare"]) for a in adlar]
        desen = "-".join(str(n) for _, n in satirlar)
        ortak = y["promptlar"] / "_izgaralar"
        ortak.mkdir(parents=True, exist_ok=True)
        izg = ortak / f"izgara_{desen}.png"
        if not izg.exists():
            izgara_yaz(izg, satirlar)
        ornek = None
        if (y["kediler"] / ORNEK_KARAKTER).is_dir() and ORNEK_KARAKTER != key and meta.get("tur") != "ejderha":
            import referans
            ornek = referans.ornek_sayfa_yaz(
                klasor / f"ornek_{pad}.png", y["kediler"] / ORNEK_KARAKTER,
                [(RT_KLIP[a], a.replace("_", " ")) for a in adlar if a in RT_KLIP])
        ikinci = ("an EXAMPLE sprite sheet of a different character (a cat) that already has the same rows. It only shows the layout, "
                  "the frame timing and how much legs and body change from frame to frame" if ornek else "an empty grid")
        acilar_var = any(x.name.lower().startswith(f"{key}_acilar.") for x in y["ham"].glob(f"{key}_acilar.*"))
        acilar_notu = ("Attached image 3 is a turnaround reference of the same character (front, three-quarter, side and back views). "
                       "Use it ONLY to keep the design identical from every angle; it is not a layout and not a pose. "
                       "While walking or moving the character is on all four legs with a horizontal body, upright only when sitting.\n" if acilar_var else "")
        ornek_notu = acilar_notu + ("Do NOT copy the cat, its colours or markings: draw " + ad + " in the same poses and motion, with its own anatomy. "
                      "Use image 2 exactly as the layout (same cells, same number of frames per row).\n" if ornek else "")
        liste = "\n".join(f"Row {i}: {a.replace('_', ' ')}, {n} frames. {klipler[a]['hareket']}" for i, (a, n) in enumerate(satirlar, 1))
        md = klasor / f"toplu_{pad}.md"
        ek = [f"Image 1: the approved look sheet of {ad} (uretim/ham/{key}_kimlik.jpeg)."]
        ek.append(f"Image 2: {(ornek or izg).name}.")
        if acilar_var:
            ek.append(f"Image 3: the turnaround reference (uretim/ham/{key}_acilar.jpeg).")
        md.write_text(
            "These are the instructions for ONE image generation. Attached with this file, in this order: " + " ".join(ek) + "\n\n"
            + PAKET_KOMUTU.format(ad=ad, kimlik=kim, n=len(satirlar), satirlar=liste, ikinci=ikinci, ornek_notu=ornek_notu) + "\n",
            encoding="utf-8")
        yazilan += [ornek or izg, md]
    return yazilan


def govde_hizasi_gerekir(dosya, tur):
    """Yalniz gidis dongulerinde ve havadaki kliplerde: digerleri poza basip bittigi icin kaydirilmaz."""
    import mufredat
    t = mufredat.mufredat_oku()["turler"]
    for k in t.get(tur, t["kedi"])["klipler"]:
        if k["dosya"] == dosya:
            return k["tip"] == "gidis" or "havada" in (k["bas"], k["son"])
    return False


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


def isle(key, kok=None, paketle_calistir=True, aralik=(3.0, 12.0)):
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

    def klip_isle(k, kareler, altlar, P, etiket):
        if palet is not None:
            kareler = [sheet_cikar.palete_yuvarla(f, palet) for f in kareler]
        w, h = meta.get("canvas", {}).get(EYLEM.get(k["ad"], k["ad"]), k["tuval"])
        buyuk = (max(f.shape[1] for f in kareler), max(f.shape[0] for f in kareler))
        if buyuk[1] < 0.35 * h and buyuk[0] < 0.35 * w:
            atlanan.append(f"UYARI {etiket}: kare {buyuk[0]}x{buyuk[1]}, tuvalin ({w}x{h}) cok kucuk kismi. Piksel periyodu yanlis bulunmus olabilir (bulunan {P:.2f}); --aralik ile daralt, ornek --aralik 2.8,3.8")
        if buyuk[0] > w or buyuk[1] > h:
            atlanan.append(f"{etiket}: kare {buyuk[0]}x{buyuk[1]} tuvale ({w}x{h}) sigmiyor (periyot {P:.2f}); komutu ya da --periyot'u gozden gecir")
            return
        oturan = sheet_cikar.tuvale_oturt(kareler, altlar, w, h, k["havada"])
        if govde_hizasi_gerekir(k["ad"], meta.get("tur")):
            oturan, kay = sheet_cikar.govdeye_hizala(oturan)
            if any(kay):
                atlanan.append(f"BILGI {etiket}: govde hizalandi, kare kaydirmalari {kay}")
        sheet_cikar.yaz(oturan, key, k["ad"], k["ms"], tek_yon=not k["yonlu"])
        islenen.append(k["ad"])

    paketler = tur.get("paketler", {})
    for ad, yol in ham.items():
        if ad in ("kimlik", "acilar"):  # referans sayfalari, klip degil
            continue
        if ad.startswith("paket_"):  # toplu sayfa: satir = klip
            pk = paketler.get(ad[len("paket_"):])
            if not pk:
                atlanan.append(f"{yol.name}: bu turde '{ad[6:]}' paketi yok")
                continue
            try:
                satirlar = sheet_cikar.satirlara_bol(str(yol), len(pk))
            except SystemExit as e:
                atlanan.append(f"{yol.name}: {e}")
                continue
            import tempfile
            for klip_ad, im in zip(pk, satirlar):
                k = klipler[klip_ad]
                with tempfile.TemporaryDirectory() as td:
                    gecici = Path(td) / "satir.png"
                    im.save(gecici)
                    try:
                        kareler, altlar, P = sheet_cikar.kareleri_cikar(str(gecici), k["kare"], aralik[0], aralik[1])
                    except SystemExit as e:
                        atlanan.append(f"{yol.name} / {klip_ad}: {e}")
                        continue
                klip_isle(k, kareler, altlar, P, f"{yol.name} / {klip_ad}")
            continue
        k = klipler.get(ad)
        if not k:
            atlanan.append(f"{yol.name}: bu turde '{ad}' klibi yok")
            continue
        kareler, altlar, P = sheet_cikar.kareleri_cikar(str(yol), k["kare"], aralik[0], aralik[1])
        klip_isle(k, kareler, altlar, P, yol.name)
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
        ad = key
        if (kd / "kedi.json").exists():
            z.write(kd / "kedi.json", "kedi.json")
            try:
                ad = json.loads((kd / "kedi.json").read_text(encoding="utf-8")).get("name", key)
            except ValueError:
                pass
        z.writestr("karakter.json", json.dumps({"ad": ad, "anahtar": key, "bicim": 1, "yapim": int(time.time())}, ensure_ascii=False))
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
    a.add_argument("--uzerine-yaz", action="store_true", dest="uzerine")
    a.add_argument("--boy-px", help="kimlik sayfasindaki sprite boyu (piksel), ornek 100 to 112")
    a.add_argument("--carpan", type=float, default=1.0, help="tuval carpani; 1.33 = kedilerden yaklasik bir buyuk")
    a.add_argument("--renk", help="simge ana rengi r,g,b")
    a.add_argument("--isaret", help="simge leke rengi r,g,b")
    b = sp.add_parser("isle")
    b.add_argument("anahtar")
    b.add_argument("--aralik", default="3,12", help="piksel periyodu arama araligi (sayfa piksel/oyun pikseli), ornek 2.8,3.8")
    c = sp.add_parser("disa-aktar")
    c.add_argument("anahtar")
    c.add_argument("--hedef")
    t = sp.add_parser("toplu", help="toplu sayfa komutlari ve izgara sablonu")
    t.add_argument("anahtar")
    t.add_argument("--paket")
    t.add_argument("--cikar", default="", help="paketten cikarilacak kliplar, virgullu (ornek: pati_vurma,yuvarlanma)")
    a = sp.add_parser("acilar", help="karakterin 5 acisi: tutarlilik referansi")
    a.add_argument("anahtar")
    sp.add_parser("liste")
    s = ap.parse_args(argv)
    rgb = lambda v: [int(x) for x in v.split(",")] if v else None
    if s.komut == "yeni":
        key, klasor = yeni(s.ad, s.tur, s.anahtar, s.kimlik, s.asimetrik, s.profil, rgb(s.renk), rgb(s.isaret), carpan=s.carpan, uzerine=s.uzerine, boy_px=s.boy_px)
        print(f"hazir: {key}\nkomutlar: {klasor}\nYAPILACAKLAR.md dosyasindan basla.")
    elif s.komut == "isle":
        islenen, atlanan, rapor, sonuc = isle(s.anahtar, aralik=tuple(float(x) for x in s.aralik.split(",")))
        print("islenen:", ", ".join(islenen) or "yok")
        for t in atlanan:
            print("ATLANDI:", t)
        for r in rapor:
            print("paket:", r)
        for sev, klip, kod, msg in sonuc:
            print(f"  {sev:6} {klip:20} {kod:10} {msg}")
        if not islenen:
            print("uretim/ham/ icinde islenecek dosya yok (ad bicimi: <anahtar>_<klip>.jpeg)")
    elif s.komut == "toplu":
        for p in toplu(s.anahtar, s.paket, cikar=tuple(x for x in s.cikar.split(",") if x)):
            print("yazildi:", p)
    elif s.komut == "acilar":
        for p in acilar(s.anahtar):
            print("yazildi:", p)
    elif s.komut == "disa-aktar":
        print("yazildi:", disa_aktar(s.anahtar, s.hedef))
    else:
        liste_yaz()
    return 0


if __name__ == "__main__":
    sys.exit(main())
