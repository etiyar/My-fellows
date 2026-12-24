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
import tempfile
import re
import sys
import time
import zipfile
from pathlib import Path

KOK = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))

MUFREDAT = KOK / "rehber" / "mufredat.json"


def _klip_adlari():
    """(dosya eki -> motorun eylem adi, dosya eki -> paketteki sag klip). Tek kaynak mufredat.json."""
    eylem, rt = {}, {}
    for t in json.loads(MUFREDAT.read_text(encoding="utf-8"))["turler"].values():
        for k in t["klipler"]:
            if "turetilen" in k:
                continue
            parca = k["ad"].split("_")
            # Tuval anahtari: sit_breath -> sit, pair_greet -> pair, uyku tarzlari ayri kalir (sleep_head).
            eylem[k["dosya"]] = k["ad"] if parca[0] in ("sleep", "sleepin") else parca[0]
            rt[k["dosya"]] = k["ad"] if k.get("yonsuz") else f"{k['ad']}_right"
    return eylem, rt


EYLEM, RT_KLIP = _klip_adlari()
ORNEK_KARAKTER = "refik"  # ornek sayfalar bu karakterin gercek karelerinden kurulur
# Boy olcusu: her karakter gercek oturus yuksekligiyle (yerden bas ustune, cm) baslar. Olcu kedidir:
# 40 cm oturan kedi 80 oyun pikselidir. Turun varsayilani mufredattadir, cins farkliysa --oturus-cm verilir.
KEDI_CM, KEDI_PX = 40, 80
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


def sablon_yap(tur):
    """Mufredattaki bir turden `rehber/turler/<dosya>.json` icerigi. Hareket cumlesi olmayan klip sablona girmez."""
    s = tur["sablon"]
    klipler = [{
        "ad": k["dosya"], "kare": k["kare"], "tuval": k["tuval"], "yonlu": not k.get("yonsuz", False),
        "zorunlu": k["zorunlu"], "havada": k.get("havada", False), "ms": k["ms"],
        "bas": k["bas"], "son": k["son"], "hareket": k["hareket"],
    } for k in tur["klipler"] if "hareket" in k]
    return {
        "tur": s["dosya"], "baslik": s["baslik"],
        "not": "Bu dosya rehber/mufredat.json dosyasindan uretilir: `karakter_ekle.py sablonlar`. Elle degistirme.",
        "klipler": klipler, "paketler": s["paketler"],
        **({"oturus_cm": s["oturus_cm"]} if "oturus_cm" in s else {}),
    }


def sablonlar(hedef=None):
    """Mufredattaki her turun sablonunu yazar; sablon ile mufredat ayri dusemez (test karsilastirir)."""
    hedef = Path(hedef) if hedef else KOK / "rehber" / "turler"
    yazilan = []
    for t in json.loads(MUFREDAT.read_text(encoding="utf-8"))["turler"].values():
        v = sablon_yap(t)
        yol = hedef / f"{v['tur']}.json"
        yol.write_text(json.dumps(v, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        yazilan.append(yol)
    return yazilan


def kanvas_yaz(tur, carpan=1.0):
    """Tur sablonundaki tuvalleri motorun eylem adlarina cevirir (ilk klip kazanir).
    `carpan` > 1: karakter kedilerden buyuk olsun; olculer 16'nin katina yuvarlanir."""
    def b(v):
        return max(16, int(round(v * carpan / 16.0)) * 16) if carpan != 1.0 else v
    cv = {}
    for k in tur["klipler"]:
        cv.setdefault(EYLEM.get(k["ad"], k["ad"]), [b(k["tuval"][0]), b(k["tuval"][1])])
    return cv


def yeni(ad, tur_adi, anahtar=None, kimlik="", asimetrik=False, profil="dengeli", renk=None, isaret=None, kok=None, carpan=None, uzerine=False, boy_px=None, oturus_cm=None):
    y = yollar(kok)
    tur = tur_oku(tur_adi, kok)
    key = anahtar or anahtar_yap(ad)
    # Olcusu olmayan turde (ejderha gibi) boy yazilmaz, islemede de uyari verilmez.
    cm = oturus_cm or (carpan * KEDI_CM if carpan else tur.get("oturus_cm"))
    hedef_px = round((cm or KEDI_CM) * KEDI_PX / KEDI_CM)
    carpan = carpan or (cm or KEDI_CM) / KEDI_CM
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
        **({"oturus_cm": round(cm)} if cm else {}),
        **({"koklama": True} if tur_adi == "kopek" else {}),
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
        f"Beğenmedigin her tur icin yalniz bir seyi degistir.\n\n```\n{KIMLIK_KOMUTU.format(ad=ad, kimlik=kim, boy=boy_px or f"{hedef_px - 16} to {hedef_px}")}\n```\n",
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


KIMLIK_SAYFASI = """Create one pixel-art reference sheet of {ad}, a wide landscape image. Look at every attached photo of {ad} first. If there is no photo, design {ad} from this description.
{ad}: {kimlik}.
Draw the SAME character five times in one row, all feet on the same ground line, all at the same scale, with clear empty space between them:
1. Sitting, facing the viewer.
2. Sitting, side view, facing right.
3. Standing on the ground, relaxed, side view, facing right.
4. Standing, three-quarter view from the front.
5. Standing, seen from behind.
Natural anatomy, like a real animal observed from life, not a toy and not a cartoon. Identical colours, markings and proportions in every pose. Markings that are on one side of the body stay on that side.
{stil}"""

STIL = """Style: hard square pixels of one constant size, a 1 pixel dark outline, a few flat shades, no anti-aliasing, no blur, no gradient, no shadow.
Background: one flat colour, pure magenta #FF00FF, also between the legs. No text, no numbers, no lines, no extra objects. Nothing touches the edge of the image."""

TEK_SAYFA = """Create one pixel-art sprite sheet of {ad}, a wide landscape image. {ad}: {kimlik}.
The attached image has two parts.
TOP PART, above the white line: the approved look of {ad}. It defines the design, the colours, the markings, the proportions and the level of realism. Do not draw this part again.
BOTTOM PART, below the white line: an empty layout with {n} rows. Every box is one animation frame.
Your result is ONLY the bottom part, filled in: {n} rows, from top to bottom, left to right, with exactly this number of frames:
{satirlar}
{onayli}Rules:
- The same character in every frame: same design, colours and markings, natural anatomy.
- The head of {ad} has the same size in every frame of every row. The character never grows or shrinks.
- In each row the character stays in the middle of its box and all feet stand on the same ground line, unless the row says it is in the air.
- Nothing touches the edge of its box. Ears, paws and tail tips are complete.
- The box lines are only a guide: do not draw them.
{stil}"""


def _onayli_kare(paket, tur, poz):
    """Pakette `poz` icin onayli kare (RGBA dizi) ya da None."""
    klip, i = tur.get("poz_ref", {}).get(poz, (None, 0))
    for ad in (klip, f"{klip}_right"):
        if ad in paket.klipler:
            return paket.ham(ad, i)
    return None


def _kirp(a):
    import numpy as np
    ys, xs = np.where(a[..., 3] > 0)
    return a[ys.min():ys.max() + 1, xs.min():xs.max() + 1] if len(ys) else None


def sayfa(key, paket_adi, kok=None):
    """Bir Gemini turu icin TEK resim ve TEK mesaj. `kimlik` icin yalniz mesaj (kisi fotograflarini ekler).

    Resmin ustunde onayli gorunum, altinda bos kutular durur. Baslangic ya da bitis pozu daha once onaylandiysa
    o kare kutusunda hazir gelir: klipler birbirine ayni kareden baglanir ve boy degismez."""
    from PIL import Image, ImageDraw
    y = yollar(kok)
    meta_yol = y["onayli"] / f"{key}.pet.json"
    if not meta_yol.exists():
        raise SystemExit(f"{key} yok. Once: karakter_ekle.py yeni")
    meta = json.loads(meta_yol.read_text(encoding="utf-8"))
    ad, kim = meta.get("name", key), meta.get("identity") or "see the reference"
    klasor = y["promptlar"] / key
    klasor.mkdir(parents=True, exist_ok=True)
    mesaj = klasor / f"sayfa_{paket_adi}.txt"
    if paket_adi == "kimlik":
        mesaj.write_text(KIMLIK_SAYFASI.format(ad=ad, kimlik=kim, stil=STIL) + "\n", encoding="utf-8")
        return [mesaj]
    sablon = tur_oku(meta.get("tur", "dort_ayak"), kok)
    if paket_adi not in sablon.get("paketler", {}):
        raise SystemExit(f"paket yok: {paket_adi}. Paketler: kimlik, {', '.join(sablon.get('paketler', {}))}")
    kimlik = ham_dosyalar(key, kok).get("kimlik")
    if kimlik is None:
        raise SystemExit(f"once kimlik sayfasi: uretim/ham/{key}_kimlik.jpeg yok")
    klipler = {k["ad"]: k for k in sablon["klipler"]}
    satirlar = [klipler[a] for a in sablon["paketler"][paket_adi]]
    muf = next((t for t in json.loads(MUFREDAT.read_text(encoding="utf-8"))["turler"].values()
                if t["sablon"]["dosya"] == sablon["tur"]), {})
    paket = None
    if (y["kediler"] / key / "paketler" / "temel" / "runtime.json").exists():
        import mufredat
        paket = mufredat.Paket(y["kediler"] / key)

    def tuval(k):
        v = meta.get("canvas", {}).get(EYLEM.get(k["ad"], k["ad"]), k["tuval"])
        return v[-1] if isinstance(v[0], list) else v
    # Butun kutular ayni piksel katiyla: genislik en genis satira, yukseklik satirlarin toplamina sigar.
    GENIS, ALT, UST, PAY = 2048, 1152, 420, 12
    kat = min((GENIS - PAY) // max(k["kare"] * tuval(k)[0] for k in satirlar), (ALT - PAY) // sum(tuval(k)[1] for k in satirlar))
    kat = max(kat, 1)
    im = Image.new("RGB", (GENIS, UST + ALT), (255, 0, 255))
    d = ImageDraw.Draw(im)
    ref = Image.open(kimlik).convert("RGB")
    # Kenar boslugunu at: karakter referansta olabildigince buyuk gorunsun.
    import numpy as np
    import sheet_cikar
    dolu = ~sheet_cikar.macenta(np.asarray(ref).astype(float))
    ys, xs = np.where(dolu.sum(1) > 8)[0], np.where(dolu.sum(0) > 8)[0]
    if len(ys) and len(xs):
        ref = ref.crop((max(xs[0] - 20, 0), max(ys[0] - 20, 0), xs[-1] + 21, ys[-1] + 21))
    if ref.width < GENIS - 40 and ref.height < UST - 40:
        b = min((GENIS - 40) / ref.width, (UST - 40) / ref.height)
        ref = ref.resize((int(ref.width * b), int(ref.height * b)), Image.LANCZOS)
    ref.thumbnail((GENIS - 40, UST - 40), Image.LANCZOS)
    im.paste(ref, ((GENIS - ref.width) // 2, 16))
    d.rectangle([0, UST - 6, GENIS, UST - 1], fill=(255, 255, 255))
    bosluk = (ALT - kat * sum(tuval(k)[1] for k in satirlar)) // (len(satirlar) + 1)
    ust, hazir, yazilar = UST + bosluk, [], []
    for r, k in enumerate(satirlar, 1):
        w, h = (v * kat for v in tuval(k))
        sol = (GENIS - w * k["kare"]) // 2
        for i in range(k["kare"]):
            d.rectangle([sol + i * w + 2, ust + 2, sol + (i + 1) * w - 3, ust + h - 3], outline=(205, 0, 205), width=2)
        for poz, i in {k.get("bas"): 0, k.get("son"): k["kare"] - 1}.items() if k.get("bas") != k.get("son") else [(k.get("bas"), 0)]:
            kare = _onayli_kare(paket, muf, poz) if paket and k["kare"] > 1 else None
            kare = None if kare is None else _kirp(kare)
            if kare is None or kare.shape[1] * kat > w or kare.shape[0] * kat > h:
                continue
            g = Image.fromarray(kare).resize((kare.shape[1] * kat, kare.shape[0] * kat), Image.NEAREST)
            im.paste(g, (sol + i * w + (w - g.width) // 2, ust + h - 2 * kat - g.height), g)
            hazir.append(f"row {r} box {i + 1}")
        n = k["kare"]
        yazilar.append(f"Row {r}: {n} frame{'s' if n > 1 else ''}. {k['hareket']}")
        ust += h + bosluk
    onayli = (f"Some boxes already hold an approved sprite ({', '.join(hazir)}). Copy these exactly: same pose, same pixels, same size. "
              "They set the scale of the whole sheet, and the other frames of the row connect to them.\n") if hazir else ""
    resim = klasor / f"sayfa_{paket_adi}.png"
    im.save(resim)
    mesaj.write_text(TEK_SAYFA.format(ad=ad, kimlik=kim, n=len(satirlar), satirlar="\n".join(yazilar), onayli=onayli, stil=STIL) + "\n", encoding="utf-8")
    return [resim, mesaj]


def govde_hizasi_gerekir(dosya, tur):
    """Yalniz gidis dongulerinde ve havadaki kliplerde: digerleri poza basip bittigi icin kaydirilmaz."""
    import mufredat
    t = mufredat.mufredat_oku()["turler"]
    for k in next((v for v in t.values() if v["sablon"]["dosya"] == tur), t["kedi"])["klipler"]:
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


def _duz_satir(satir, k, hedef, sayfa_olcegi):
    """Duz cizimin bir satirini sert piksele cevirir. Oturarak baslayan satir kendi ilk karesinden
    olceklenir (Gemini satirdan satira boy degistirir); donuste butun kareler oturustur, her biri ayri
    olceklenir."""
    import numpy as np
    from PIL import Image

    import sheet_cikar
    if not str(k.get("bas", "")).endswith("oturma"):
        return sheet_cikar.duz_cizimi_pikselle(satir, sayfa_olcegi)
    kutu, fg = sheet_cikar.kutular(np.asarray(satir).astype(float), k["kare"])
    boylar = []
    for o in kutu:
        ys = fg[o].any(1).nonzero()[0]
        boylar.append(ys[-1] - ys[0] + 1)
    if k["dosya" if "dosya" in k else "ad"] != "don":
        return sheet_cikar.duz_cizimi_pikselle(satir, float(hedef / boylar[0]))
    parcalar = [sheet_cikar.duz_cizimi_pikselle(satir.crop((max(o[1].start - 6, 0), max(o[0].start - 6, 0),
                o[1].stop + 6, min(o[0].stop + 6, satir.height))), float(hedef / b)) for o, b in zip(kutu, boylar)]
    ara, alt = 64, max(x.height for x in parcalar)
    cikti = Image.new("RGB", (sum(x.width for x in parcalar) + ara * (len(parcalar) + 1), alt + ara), (255, 0, 255))
    x = ara
    for g in parcalar:
        cikti.paste(g, (x, alt - g.height + ara // 2))
        x += g.width + ara
    return cikti


YATMA_ZINCIRI = ("yat", "uyku_kivrik_kopru", "uyku_kivrik_nefes")


def yatma_zincirini_hizala(zincir, boylar=None):
    """Yatan ve kivrilan hayvanin ayak noktasi yoktur: ayaktan hizalanirsa govde her karede saga sola kayar.
    Saga bakan karelerde arka uc (soldaki en uc piksel) yatmanin ilk karesindeki yerde sabit kalir.
    `boylar`: paketlerken uygulanacak boy katsayilari; boylama tuval ortasina gore oldugu icin onceden telafi edilir."""
    import numpy as np

    def sol(f):
        return int(np.nonzero(f[..., 3].any(0))[0][0])
    ilk = zincir["yat"][0]
    kayma = sol(ilk) - ilk.shape[1] // 2  # tuval ortasina gore: kliplerin tuval eni farkli olabilir
    cikti = {}
    for ad, kareler in zincir.items():
        cikti[ad] = []
        hedef_kayma = round(kayma / (boylar or {}).get(ad, 1))
        for f in kareler:
            xs = np.nonzero(f[..., 3].any(0))[0]
            govde = f[:, xs[0]:xs[-1] + 1]
            x0 = max(0, min(f.shape[1] - govde.shape[1], f.shape[1] // 2 + hedef_kayma))
            yeni = np.zeros_like(f)
            yeni[:, x0:x0 + govde.shape[1]] = govde
            cikti[ad].append(yeni)
    return cikti


def isle(key, kok=None, paketle_calistir=True, aralik=(3.0, 12.0), duz_cizim=False, olcek=None):
    import numpy as np

    import dogrula
    import kayma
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
    zincir = {}  # duz cizimde yatma zinciri: {klip: (kareler, klip tanimi)}

    def klip_isle(k, kareler, altlar, P, etiket):
        if palet is not None:
            kareler = [sheet_cikar.palete_yuvarla(f, palet) for f in kareler]
        w, h = meta.get("canvas", {}).get(EYLEM.get(k["ad"], k["ad"]), k["tuval"])
        buyuk = (max(f.shape[1] for f in kareler), max(f.shape[0] for f in kareler))
        if buyuk[1] < 0.35 * h and buyuk[0] < 0.35 * w:
            atlanan.append(f"UYARI {etiket}: kare {buyuk[0]}x{buyuk[1]}, tuvalin ({w}x{h}) cok kucuk kismi. Piksel periyodu yanlis bulunmus olabilir (bulunan {P:.2f}); --aralik ile daralt, ornek --aralik 2.8,3.8; cizim sert piksel degilse --duz-cizim")
        # Yandan duran uzun govdeli hayvan (kopek) sablon tuvaline sigmayabilir: yukseklik sigiyorsa tuval genisler.
        # Kare ayak noktasindan ortalanir: kuyrugu uzun karede gereken genislik kare eninden fazladir.
        if duz_cizim and EYLEM.get(k["ad"]) != "walk":
            gerek = max(int(2 * max(sheet_cikar.ayak_x(f), f.shape[1] - sheet_cikar.ayak_x(f))) for f in kareler)
        else:
            gerek = buyuk[0]
        if duz_cizim and buyuk[1] <= h and gerek > w - 32 and meta.get("canvas"):
            w = (gerek + 48 + 15) // 16 * 16
            meta["canvas"][EYLEM.get(k["ad"], k["ad"])] = [w, h]
            meta_yol.write_text(json.dumps(meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
            atlanan.append(f"BILGI {etiket}: tuval genisletildi, {w}x{h}")
        if buyuk[0] > w or buyuk[1] > h:
            atlanan.append(f"{etiket}: kare {buyuk[0]}x{buyuk[1]} tuvale ({w}x{h}) sigmiyor (periyot {P:.2f}); komutu ya da --periyot'u gozden gecir")
            return
        yuruyus = duz_cizim and EYLEM.get(k["ad"]) == "walk"
        oturan = sheet_cikar.tuvale_oturt(kareler, altlar, w, h, k["havada"], govde_ortasi=yuruyus)
        if not yuruyus and govde_hizasi_gerekir(k["ad"], meta.get("tur")):
            oturan, kay = sheet_cikar.govdeye_hizala(oturan)
            if any(kay):
                atlanan.append(f"BILGI {etiket}: govde hizalandi, kare kaydirmalari {kay}")
        if k["ad"] == "oturma_nefes" and meta.get("oturus_cm"):
            ys = (oturan[0][..., 3] > 0).any(1).nonzero()[0]
            boy, hedef = ys[-1] - ys[0] + 1, round(meta["oturus_cm"] * KEDI_PX / KEDI_CM)
            if abs(boy - hedef) > 0.08 * hedef:
                atlanan.append(f"UYARI boy: oturus {boy} piksel, hedef {hedef}. duzeltme > boy katsayisi {hedef / boy:.2f} (rehber/10-boy.md)")
        if duz_cizim and k["ad"] in YATMA_ZINCIRI:
            zincir[k["ad"]] = (oturan, k)
        sheet_cikar.yaz(oturan, key, k["ad"], k["ms"], tek_yon=not k["yonlu"])
        islenen.append(k["ad"])

    paketler = tur.get("paketler", {})
    periyot = None
    if duz_cizim:
        # Gemini her sayfayi baska olcekte verir: olcek, sayfanin ilk karesindeki oturustan bulunur.
        # Baslangic ve dinlenme sayfalari oturarak baslar; digerleri icin --olcek gerekir.
        hedef = (meta.get("oturus_cm") or KEDI_CM) * KEDI_PX / KEDI_CM
        periyot = 4
    gecici_klasor = tempfile.TemporaryDirectory()
    for ad, yol in ham.items():
        if ad in ("kimlik", "acilar"):  # referans sayfalari, klip degil
            continue
        sayfa_olcegi = olcek
        if duz_cizim:
            if palet is not None:  # kimlik sayfasinin kenarindan gelen pembe tonlar paletten atilir
                palet = palet[np.minimum(palet[:, 0], palet[:, 2]).astype(int) - palet[:, 1] <= 40]
            if sayfa_olcegi is None:
                if ad not in ("paket_baslangic", "paket_dinlenme", "paket_gecis"):
                    atlanan.append(f"{yol.name}: duz cizimde bu sayfa icin --olcek gerekir")
                    continue
                pk = paketler[ad[len("paket_"):]]
                try:
                    satir = sheet_cikar.satirlara_bol(str(yol), len(pk))[0]
                    kutu, fg = sheet_cikar.kutular(np.asarray(satir).astype(float), klipler[pk[0]]["kare"])
                except SystemExit as e:
                    atlanan.append(f"{yol.name}: {e}")
                    continue
                ys = fg[kutu[0]].any(1).nonzero()[0]
                sayfa_olcegi = float(hedef / (ys[-1] - ys[0] + 1))
            if not ad.startswith("paket_"):
                from PIL import Image
                piksel = Path(gecici_klasor.name) / f"{key}_{ad}.png"
                sheet_cikar.duz_cizimi_pikselle(Image.open(yol), sayfa_olcegi).save(piksel)
                yol = piksel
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
            for klip_ad, im in zip(pk, satirlar):
                k = klipler[klip_ad]
                with tempfile.TemporaryDirectory() as td:
                    gecici = Path(td) / "satir.png"
                    try:
                        (_duz_satir(im, k, hedef, sayfa_olcegi) if duz_cizim else im).save(gecici)
                    except SystemExit as e:
                        atlanan.append(f"{yol.name} / {klip_ad}: {e}")
                        continue
                    try:
                        kareler, altlar, P = sheet_cikar.kareleri_cikar(str(gecici), k["kare"], aralik[0], aralik[1], periyot)
                    except SystemExit as e:
                        atlanan.append(f"{yol.name} / {klip_ad}: {e}")
                        continue
                klip_isle(k, kareler, altlar, P, f"{yol.name} / {klip_ad}")
            continue
        k = klipler.get(ad)
        if not k:
            atlanan.append(f"{yol.name}: bu turde '{ad}' klibi yok")
            continue
        kareler, altlar, P = sheet_cikar.kareleri_cikar(str(yol), k["kare"], aralik[0], aralik[1], periyot)
        klip_isle(k, kareler, altlar, P, yol.name)
    if "yat" in zincir:
        duz = meta.get("duzeltme", {})
        boylar = {a: b for a in zincir if isinstance(b := duz.get(EYLEM.get(a, a), {}).get("boy"), (int, float))}
        for ad, kareler in yatma_zincirini_hizala({a: v[0] for a, v in zincir.items()}, boylar).items():
            k = zincir[ad][1]
            sheet_cikar.yaz(kareler, key, ad, k["ms"], tek_yon=not k["yonlu"])
    rapor = []
    if paketle_calistir and islenen:
        paketle.paketle(key, rapor)
        # Havadaki klipler yerine oturtulur; duzeltilemeyen sicrama yuksek sesle soylenir (kayma.py).
        kd = y["kediler"] / key
        rapor += [f"{key}/{ad}: {d:+d} px yana kaydirildi" for ad, d in kayma.duzelt(kd)]
        rapor += [f"KAYMA {key}/{ad}: {ref} klibine gore {d:+d} px sicriyor, cizime bak" for ad, ref, d in kayma.sapmalar(kd)]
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
    a.add_argument("--carpan", type=float, help="tuval carpani; verilmezse oturus boyundan hesaplanir")
    a.add_argument("--oturus-cm", type=float, dest="oturus_cm", help="gercek oturus yuksekligi (yerden bas ustune); kedi 40")
    a.add_argument("--renk", help="simge ana rengi r,g,b")
    a.add_argument("--isaret", help="simge leke rengi r,g,b")
    b = sp.add_parser("isle")
    b.add_argument("anahtar")
    b.add_argument("--aralik", default="3,12", help="piksel periyodu arama araligi (sayfa piksel/oyun pikseli), ornek 2.8,3.8")
    b.add_argument("--duz-cizim", action="store_true", dest="duz_cizim", help="resim sert piksel degil (yumusak cizim): gercek boya indirip piksele cevir")
    b.add_argument("--olcek", type=float, help="duz cizimde oyun pikseli / sayfa pikseli")
    c = sp.add_parser("disa-aktar")
    c.add_argument("anahtar")
    c.add_argument("--hedef")
    t = sp.add_parser("toplu", help="toplu sayfa komutlari ve izgara sablonu")
    t.add_argument("anahtar")
    t.add_argument("--paket")
    t.add_argument("--cikar", default="", help="paketten cikarilacak kliplar, virgullu (ornek: pati_vurma,yuvarlanma)")
    g = sp.add_parser("sayfa", help="bir Gemini turu icin tek resim ve tek mesaj (kimlik, baslangic, dinlenme, kucak...)")
    g.add_argument("anahtar")
    g.add_argument("paket")
    sp.add_parser("sablonlar", help="rehber/turler dosyalarini mufredattan yeniden uretir")
    a = sp.add_parser("acilar", help="karakterin 5 acisi: tutarlilik referansi")
    a.add_argument("anahtar")
    sp.add_parser("liste")
    s = ap.parse_args(argv)
    rgb = lambda v: [int(x) for x in v.split(",")] if v else None
    if s.komut == "yeni":
        key, klasor = yeni(s.ad, s.tur, s.anahtar, s.kimlik, s.asimetrik, s.profil, rgb(s.renk), rgb(s.isaret), carpan=s.carpan, uzerine=s.uzerine, boy_px=s.boy_px, oturus_cm=s.oturus_cm)
        print(f"hazir: {key}\nkomutlar: {klasor}\nYAPILACAKLAR.md dosyasindan basla.")
    elif s.komut == "isle":
        islenen, atlanan, rapor, sonuc = isle(s.anahtar, aralik=tuple(float(x) for x in s.aralik.split(",")),
                                             duz_cizim=s.duz_cizim, olcek=s.olcek)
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
    elif s.komut == "sayfa":
        for p in sayfa(s.anahtar, s.paket):
            print("yazildi:", p)
        print(f"Gemini ciktisi: uretim/ham/{s.anahtar}_{'kimlik' if s.paket == 'kimlik' else 'paket_' + s.paket}.jpeg")
    elif s.komut == "sablonlar":
        for p in sablonlar():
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
