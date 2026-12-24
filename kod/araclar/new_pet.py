"""New character wizard: writes the art requests, processes the pictures you bring back, packs the character.

  python new_pet.py new "Pamuk" --kind cat --identity "cream tabby, notched left ear, green eyes"
  python new_pet.py page pamuk look       # one message (and one picture) for one page of art
  python new_pet.py process pamuk         # cuts, packs and checks what you put into uretim/ham/
  python new_pet.py export pamuk          # writes pamuk.karakter (one file)
  python new_pet.py list                  # kinds and their clips

Save generated art in uretim/ham/ as `<key>_look.jpeg` (the look sheet, also the colour reference),
`<key>_page_<page>.jpeg` (a page of clips) or `<key>_<clip>.jpeg` (one clip).

The Turkish names from before December 2026 (karakter_ekle.py, `yeni`, `--tur`, `pamuk_kimlik.jpeg` ...) still work.
The tables below are the only place where the old names are listed.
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


# Old name -> new name. Values stored in files (kind and profile in pet.json, clip names) keep their old
# spelling, because installed characters and the engine read them.
OLD_PAGES = {"kimlik": "look", "baslangic": "start", "dinlenme": "rest", "kucak": "held", "gecis": "turn", "bakim": "care",
             "oyun": "play", "sofra": "meal", "konma": "landing", "ejderha_a": "fire", "ejderha_b": "flight", "temel": "basic"}
OLD_SHEETS = {"kimlik": "look", "acilar": "angles"}
KINDS = {"cat": "dort_ayak", "four_legs": "dort_ayak", "dog": "kopek", "dragon": "ejderha", "two_legs": "iki_ayak", "object": "nesne"}
PROFILE_NAMES = {"calm": "sakin_nazli", "wild": "enerjik_deli", "balanced": "dengeli", "lazy": "tembel", "lively": "hareketli"}


def page_name(name):
    return OLD_PAGES.get(name, name)


def sheet_name(name):
    """Name part of a file in uretim/ham (without the character key), old spelling or new, in the new spelling."""
    for prefix in ("paket_", "page_"):
        if name.startswith(prefix):
            return "page_" + page_name(name[len(prefix):])
    return OLD_SHEETS.get(name, name)


def _klip_adlari():
    """(file name part -> action name in the app, file name part -> right clip in the pack). The only source is mufredat.json."""
    eylem, rt = {}, {}
    for t in json.loads(MUFREDAT.read_text(encoding="utf-8"))["turler"].values():
        for k in t["klipler"]:
            if "turetilen" in k:
                continue
            parca = k["ad"].split("_")
            # Canvas key: sit_breath -> sit, pair_greet -> pair, sleep styles stay separate (sleep_head).
            eylem[k["dosya"]] = k["ad"] if parca[0] in ("sleep", "sleepin") else parca[0]
            rt[k["dosya"]] = k["ad"] if k.get("yonsuz") else f"{k['ad']}_right"
    return eylem, rt


EYLEM, RT_KLIP = _klip_adlari()
GENERATED = "This file is made from rehber/mufredat.json by `new_pet.py templates`. Do not edit it by hand."
ORNEK_KARAKTER = "refik"  # example sheets are built from the real frames of this character
# Size measure: every character starts from its real sitting height (ground to top of head, cm). The measure is a cat:
# a cat sitting 40 cm tall is 80 game pixels. The default per kind is in the curriculum; give --sitting-cm for another breed.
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


def clip_name(part):
    """English words for a clip, from its name in the engine: yurume -> walk, oturma_goz_kirpma -> sit blink."""
    return re.sub(r"_right$", "", RT_KLIP.get(part, part)).replace("sleepin", "falling asleep").replace("ballhit", "ball hit").replace("_", " ")


def yollar(kok=None):
    k = Path(kok) if kok else KOK
    return {
        "kok": k, "turler": k / "rehber" / "turler", "onayli": k / "uretim" / "onayli",
        "ham": k / "uretim" / "ham", "promptlar": k / "uretim" / "promptlar", "kediler": k / "kediler",
    }


def tur_oku(tur, kok=None):
    tur = KINDS.get(tur, tur)
    p = yollar(kok)["turler"] / f"{tur}.json"
    if not p.exists():
        adlar = sorted(KINDS) + sorted(x.stem for x in yollar(kok)["turler"].glob("*.json") if x.stem not in KINDS.values())
        raise SystemExit(f"Unknown kind '{tur}'. Use one of these with --kind: {', '.join(adlar)}")
    t = json.loads(p.read_text(encoding="utf-8"))
    if "paketler" in t:  # a template of your own may still use the old page names
        t["paketler"] = {page_name(a): v for a, v in t["paketler"].items()}
    return t


def anahtar_yap(ad):
    tablo = str.maketrans("ığüşöçİĞÜŞÖÇ", "igusocIGUSOC")
    s = re.sub(r"[^a-z0-9]+", "", ad.translate(tablo).lower())
    if not s:
        raise SystemExit("The name needs at least one letter from a to z or a number. Or choose a folder name yourself with --key.")
    return s


def sablon_yap(tur):
    """Content of `rehber/turler/<file>.json` for one kind in the curriculum. A clip without a motion sentence is left out."""
    s = tur["sablon"]
    klipler = [{
        "ad": k["dosya"], "kare": k["kare"], "tuval": k["tuval"], "yonlu": not k.get("yonsuz", False),
        "zorunlu": k["zorunlu"], "havada": k.get("havada", False), "ms": k["ms"],
        "bas": k["bas"], "son": k["son"], "hareket": k["hareket"],
    } for k in tur["klipler"] if "hareket" in k]
    return {
        "tur": s["dosya"], "baslik": s["baslik"],
        "not": GENERATED,
        "klipler": klipler, "paketler": s["paketler"],
        **({"oturus_cm": s["oturus_cm"]} if "oturus_cm" in s else {}),
    }


def sablonlar(hedef=None):
    """Writes the template of every kind in the curriculum; a test keeps templates and curriculum the same."""
    hedef = Path(hedef) if hedef else KOK / "rehber" / "turler"
    yazilan = []
    for t in json.loads(MUFREDAT.read_text(encoding="utf-8"))["turler"].values():
        v = sablon_yap(t)
        yol = hedef / f"{v['tur']}.json"
        yol.write_text(json.dumps(v, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        yazilan.append(yol)
    return yazilan


def _tablo(basliklar, satirlar):
    return "\n".join(["| " + " | ".join(basliklar) + " |", "|" + "---|" * len(basliklar), *("| " + " | ".join(str(h) for h in s) + " |" for s in satirlar)])


def kilavuz_tablolari():
    """{(chapter file, marker name): Markdown table} of the guide tables that come from the curriculum."""
    m = json.loads(MUFREDAT.read_text(encoding="utf-8"))
    yazi = {k["ad"]: k["use"] for t in m["turler"].values() for k in t["klipler"] if "use" in k}
    ucan = m["turler"]["ejderha"]["klipler"]
    yerde = [k for ad, t in m["turler"].items() if ad != "ejderha" for k in t["klipler"]]

    def klipler(liste, haric=()):
        ilk = {}
        for k in liste:
            if k["ad"] not in haric:
                ilk.setdefault(k["ad"], k)
        return _tablo(["Lesson", "Engine name", "File name part", "Frames", "Used for"],
                      [(k["ders"], k["ad"], k["dosya"], k["kare"], yazi[k["ad"]]) for k in sorted(ilk.values(), key=lambda k: k["ders"])])

    ingilizce = {}
    for ad, dosya in KINDS.items():
        ingilizce.setdefault(dosya, ad)
    sayfa_satirlari = []
    for sayfa_adi, sonra in m["pages"].items():
        cesitler = {}  # the clips of this page -> the kinds that have exactly these
        for t in m["turler"].values():
            if sayfa_adi in t["sablon"]["paketler"]:
                cesitler.setdefault(", ".join(t["sablon"]["paketler"][sayfa_adi]), []).append(ingilizce[t["sablon"]["dosya"]])
        if sayfa_adi == "look":
            cesitler = {"five views of the character": [ingilizce[t["sablon"]["dosya"]] for t in m["turler"].values()]}
        sayfa_satirlari += [(f"`{sayfa_adi}`", ", ".join(c), k, sonra) for k, c in cesitler.items()]
    return {
        ("06-clip-list.md", "clips"): klipler(yerde),
        ("06-clip-list.md", "flying-clips"): klipler(ucan, {k["ad"] for k in yerde}),
        ("02-pages.md", "pages"): _tablo(["Page", "Kinds", "Clips (file name part)", "After it"], sayfa_satirlari),
    }


def tablolu_metin(dosya, metin):
    """The text of one chapter with its generated tables written again."""
    for (hedef, ad), tablo in kilavuz_tablolari().items():
        if hedef != dosya:
            continue
        metin, n = re.subn(rf"(<!-- generated: {ad} -->\n).*?(<!-- /generated -->)", lambda b: b[1] + tablo + "\n" + b[2], metin, flags=re.S)
        if n != 1:
            raise SystemExit(f"rehber/{dosya} needs exactly one pair of markers for the table '{ad}'")
    return metin


def tablolari_yaz():
    yazilan = []
    for dosya in sorted({d for d, _ in kilavuz_tablolari()}):
        yol = KOK / "rehber" / dosya
        yol.write_text(tablolu_metin(dosya, yol.read_text(encoding="utf-8")), encoding="utf-8")
        yazilan.append(yol)
    return yazilan


def kanvas_yaz(tur, carpan=1.0):
    """Turns the canvases of a kind template into the action names of the app (the first clip wins).
    `carpan` > 1: a character larger than the cats; sizes are rounded to multiples of 16."""
    def b(v):
        return max(16, int(round(v * carpan / 16.0)) * 16) if carpan != 1.0 else v
    cv = {}
    for k in tur["klipler"]:
        cv.setdefault(EYLEM.get(k["ad"], k["ad"]), [b(k["tuval"][0]), b(k["tuval"][1])])
    return cv


def yeni(ad, tur_adi, anahtar=None, kimlik="", asimetrik=False, profil="dengeli", renk=None, isaret=None, kok=None, carpan=None, uzerine=False, boy_px=None, oturus_cm=None):
    y = yollar(kok)
    tur_adi, profil = KINDS.get(tur_adi, tur_adi), PROFILE_NAMES.get(profil, profil)
    tur = tur_oku(tur_adi, kok)
    key = anahtar or anahtar_yap(ad)
    # A kind without a measure (like a dragon) gets no height stored and no size warning while processing.
    cm = oturus_cm or (carpan * KEDI_CM if carpan else tur.get("oturus_cm"))
    hedef_px = round((cm or KEDI_CM) * KEDI_PX / KEDI_CM)
    carpan = carpan or (cm or KEDI_CM) / KEDI_CM
    if profil not in PROFILLER:
        raise SystemExit(f"Unknown temperament. Use one of these with --profile: {', '.join(PROFILE_NAMES)}")
    pet = y["onayli"] / f"{key}.pet.json"
    if pet.exists() and not uzerine:
        raise SystemExit(f"{key} already exists: {pet}. To write its art requests again, add --overwrite. For a new character, pick another name.")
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
    boy = boy_px or f"{hedef_px - 16} to {hedef_px}"
    (klasor / "00_look.md").write_text(
        f"# {ad}: look sheet\n\nAttach your photos, send the request below and save the picture as `uretim/ham/{key}_look.jpeg`.\n"
        f"If you do not like it, change only one thing each time you try again.\n\n```\n{KIMLIK_KOMUTU.format(ad=ad, kimlik=kim, boy=boy)}\n```\n",
        encoding="utf-8")
    liste = ["# To do", "", f"- [ ] 00_look.md -> `uretim/ham/{key}_look.jpeg` (check that you like it)"]
    for i, k in enumerate(tur["klipler"], 1):
        yon = ", facing right" if k["yonlu"] else ""
        komut = KLIP_KOMUTU.format(ad=ad, kimlik=kim, klip=clip_name(k["ad"]), kare=k["kare"], yon=yon, hareket=k["hareket"])
        zor = "REQUIRED" if k["zorunlu"] else "optional"
        (klasor / f"{i:02d}_{k['ad']}.md").write_text(
            f"# {ad}: {k['ad']}, {clip_name(k['ad'])} ({zor})\n\nAttach the look sheet, send the request below and save the picture as "
            f"`uretim/ham/{key}_{k['ad']}.jpeg`.\nFrames: {k['kare']}, canvas: {meta['canvas'].get(EYLEM.get(k['ad'], k['ad']), k['tuval'])[0]}x{meta['canvas'].get(EYLEM.get(k['ad'], k['ad']), k['tuval'])[1]}.\n\n```\n{komut}\n```\n",
            encoding="utf-8")
        liste.append(f"- [ ] {i:02d}_{k['ad']}.md ({zor}) -> `uretim/ham/{key}_{k['ad']}.jpeg`")
    liste += ["", f"Then run: `python3 kod/araclar/new_pet.py process {key}`"]
    (klasor / "TODO.md").write_text("\n".join(liste) + "\n", encoding="utf-8")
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
    """Request and empty grid for a reference that shows the character from 5 angles at once."""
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
    md = klasor / "angles.md"
    md.write_text(
        f"These are the instructions for ONE image generation. Attached with this file, in this order: Image 1: the approved look sheet of {ad} "
        f"(uretim/ham/{key}_look.jpeg). Image 2: {izg.name}.\n\n" + ACILAR_KOMUTU.format(ad=ad, kimlik=kim) + "\n", encoding="utf-8")
    return [izg, md]


def izgara_yaz(hedef, satirlar, hucre=(160, 160)):
    """Empty grid on magenta: in each row one faint box per frame of the clip."""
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
    """Writes page requests and grid templates for a character made with `new`."""
    y = yollar(kok)
    meta = json.loads((y["onayli"] / f"{key}.pet.json").read_text(encoding="utf-8"))
    tur = tur_oku(meta.get("tur", "dort_ayak"), kok)
    klipler = {k["ad"]: k for k in tur["klipler"]}
    paketler = tur.get("paketler", {})
    paket_adi = page_name(paket_adi)
    if paket_adi and paket_adi not in paketler:
        raise SystemExit(f"There is no page called '{paket_adi}'. Use one of these: {', '.join(paketler)}")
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
                klasor / f"example_{pad}.png", y["kediler"] / ORNEK_KARAKTER,
                [(RT_KLIP[a], clip_name(a)) for a in adlar if a in RT_KLIP])
        ikinci = ("an EXAMPLE sprite sheet of a different character (a cat) that already has the same rows. It only shows the layout, "
                  "the frame timing and how much legs and body change from frame to frame" if ornek else "an empty grid")
        acilar_var = "angles" in ham_dosyalar(key, kok)
        acilar_notu = ("Attached image 3 is a turnaround reference of the same character (front, three-quarter, side and back views). "
                       "Use it ONLY to keep the design identical from every angle; it is not a layout and not a pose. "
                       "While walking or moving the character is on all four legs with a horizontal body, upright only when sitting.\n" if acilar_var else "")
        ornek_notu = acilar_notu + ("Do NOT copy the cat, its colours or markings: draw " + ad + " in the same poses and motion, with its own anatomy. "
                      "Use image 2 exactly as the layout (same cells, same number of frames per row).\n" if ornek else "")
        liste = "\n".join(f"Row {i}: {clip_name(a)}, {n} frames. {klipler[a]['hareket']}" for i, (a, n) in enumerate(satirlar, 1))
        md = klasor / f"grid_{pad}.md"
        ek = [f"Image 1: the approved look sheet of {ad} (uretim/ham/{key}_look.jpeg)."]
        ek.append(f"Image 2: {(ornek or izg).name}.")
        if acilar_var:
            ek.append(f"Image 3: the turnaround reference (uretim/ham/{key}_angles.jpeg).")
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

# The sheet above speaks of an animal (sitting, side view, natural anatomy): an object or a person needs other words.
KIMLIK_OBJECT = """Create one pixel-art reference sheet of {ad}, a wide landscape image. Look at every attached photo of {ad} first. If there is no photo, design {ad} from this description.
{ad}: {kimlik}.
Draw the SAME object five times in one row, all standing on the same ground line, all at the same scale, with clear empty space between them:
1. Seen from the front.
2. Seen from the side, facing right.
3. Seen from the side again, resting as it usually stands.
4. Three-quarter view from the front.
5. Seen from behind.
Keep it the real object: do not add a face, legs or arms that it does not have. Identical colours, markings and proportions in every view. Markings that are on one side stay on that side.
{stil}"""

KIMLIK_PERSON = """Create one pixel-art reference sheet of {ad}, a wide landscape image. Look at every attached photo of {ad} first. If there is no photo, design {ad} from this description.
{ad}: {kimlik}.
Draw the SAME person five times in one row, all feet on the same ground line, all at the same scale, with clear empty space between them:
1. Sitting, facing the viewer.
2. Sitting, side view, facing right.
3. Standing, relaxed, side view, facing right.
4. Standing, three-quarter view from the front.
5. Standing, seen from behind.
Natural human proportions. Identical face, hair, clothes, colours and proportions in every pose.
{stil}"""

KIMLIK_BY_KIND = {"nesne": KIMLIK_OBJECT, "iki_ayak": KIMLIK_PERSON}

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
    """Approved frame (RGBA array) for the pose `poz` in the pack, or None."""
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
    """ONE picture and ONE message for one round with Gemini. For `look` only a message (the person adds photos).

    The picture has the approved look on top and empty boxes below. If the start or end pose was approved before,
    that frame is already in its box: clips then connect through the same frame and keep the same size."""
    from PIL import Image, ImageDraw
    y, paket_adi = yollar(kok), page_name(paket_adi)
    meta_yol = y["onayli"] / f"{key}.pet.json"
    if not meta_yol.exists():
        raise SystemExit(f"There is no character called '{key}'. Make it first with: python3 kod/araclar/new_pet.py new \"Name\"")
    meta = json.loads(meta_yol.read_text(encoding="utf-8"))
    ad, kim = meta.get("name", key), meta.get("identity") or "see the reference"
    klasor = y["promptlar"] / key
    klasor.mkdir(parents=True, exist_ok=True)
    mesaj = klasor / f"page_{paket_adi}.txt"
    if paket_adi == "look":
        mesaj.write_text(KIMLIK_BY_KIND.get(meta.get("tur"), KIMLIK_SAYFASI).format(ad=ad, kimlik=kim, stil=STIL) + "\n", encoding="utf-8")
        return [mesaj]
    sablon = tur_oku(meta.get("tur", "dort_ayak"), kok)
    if paket_adi not in sablon.get("paketler", {}):
        raise SystemExit(f"There is no page called '{paket_adi}'. Use one of these: look, {', '.join(sablon.get('paketler', {}))}")
    kimlik = ham_dosyalar(key, kok).get("look")
    if kimlik is None:
        raise SystemExit(f"Make the look sheet first. The file uretim/ham/{key}_look.jpeg is missing. Run: python3 kod/araclar/new_pet.py page {key} look")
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
    # All boxes use the same pixel factor: the widest row fits the width, the sum of rows fits the height.
    GENIS, ALT, UST, PAY = 2048, 1152, 420, 12
    kat = min((GENIS - PAY) // max(k["kare"] * tuval(k)[0] for k in satirlar), (ALT - PAY) // sum(tuval(k)[1] for k in satirlar))
    kat = max(kat, 1)
    im = Image.new("RGB", (GENIS, UST + ALT), (255, 0, 255))
    d = ImageDraw.Draw(im)
    ref = Image.open(kimlik).convert("RGB")
    # Cut away the empty border so the character looks as large as possible in the reference.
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
    resim = klasor / f"page_{paket_adi}.png"
    im.save(resim)
    mesaj.write_text(TEK_SAYFA.format(ad=ad, kimlik=kim, n=len(satirlar), satirlar="\n".join(yazilar), onayli=onayli, stil=STIL) + "\n", encoding="utf-8")
    return [resim, mesaj]


def govde_hizasi_gerekir(dosya, tur):
    """Only for walking loops and clips in the air: the others start and end in a pose, so they are not moved."""
    import mufredat
    t = mufredat.mufredat_oku()["turler"]
    for k in next((v for v in t.values() if v["sablon"]["dosya"] == tur), t["kedi"])["klipler"]:
        if k["dosya"] == dosya:
            return k["tip"] == "gidis" or "havada" in (k["bas"], k["son"])
    return False


def ham_dosyalar(key, kok=None):
    """Files <key>_<name>.(jpeg|jpg|png) in uretim/ham: {name in the new spelling: path}.
    When the same sheet exists under its old and its new name, the new name wins.
    Later sheets overwrite clips of earlier ones, so the order is part of the result and does not depend on the spelling:
    pages first (the repair page `turn` after `start`), then single clips, because a single clip is drawn to replace one."""
    ham = yollar(kok)["ham"]
    if not ham.exists():
        return {}
    bulunan = []
    for p in sorted(ham.iterdir()):
        m = re.fullmatch(rf"{re.escape(key)}_(.+)\.(jpe?g|png)", p.name, re.I)
        if m:
            eski = m.group(1).lower()
            yeni_ad = sheet_name(eski)
            bulunan.append((eski == yeni_ad, yeni_ad, p))
    secilen = {ad: p for _, ad, p in sorted(bulunan, key=lambda b: b[0])}
    eski_sayfa, eski_tek = {v: k for k, v in OLD_PAGES.items()}, {v: k for k, v in OLD_SHEETS.items()}

    def sira(ad):
        if ad.startswith("page_"):
            return 0, eski_sayfa.get(ad[5:], ad[5:])
        return 1, eski_tek.get(ad, ad)
    return {ad: secilen[ad] for ad in sorted(secilen, key=sira)}


def _duz_satir(satir, k, hedef, sayfa_olcegi):
    """Turns one row of a smooth drawing into hard pixels. A row that starts sitting is scaled from its own
    first frame (Gemini changes size from row to row); in the turn every frame is sitting, so each one is
    scaled on its own."""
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
    """A lying or curled up animal has no foot point: lined up by the feet, the body slides left and right.
    In frames facing right the back end (leftmost pixel) stays where it is in the first lying frame.
    `boylar`: size factors applied while packing; resizing works from the canvas middle, so they are undone here first."""
    import numpy as np

    def sol(f):
        return int(np.nonzero(f[..., 3].any(0))[0][0])
    ilk = zincir["yat"][0]
    kayma = sol(ilk) - ilk.shape[1] // 2  # relative to the canvas middle: clips may have different canvas widths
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
        raise SystemExit(f"There is no character called '{key}'. Make it first with: python3 kod/araclar/new_pet.py new \"Name\"")
    meta = json.loads(meta_yol.read_text(encoding="utf-8"))
    tur = tur_oku(meta.get("tur", "dort_ayak"), kok)
    klipler = {k["ad"]: k for k in tur["klipler"]}
    ham = ham_dosyalar(key, kok)
    palet = None
    if "look" in ham:
        palet = sheet_cikar.palet_oku(str(ham["look"]))
    islenen, atlanan = [], []
    zincir = {}  # lying chain in smooth mode: {clip: (frames, clip definition)}

    kaynak = {}  # clip -> picture it was cut from

    def klip_isle(k, kareler, altlar, P, etiket):
        if palet is not None:
            kareler = [sheet_cikar.palete_yuvarla(f, palet) for f in kareler]
        w, h = meta.get("canvas", {}).get(EYLEM.get(k["ad"], k["ad"]), k["tuval"])
        buyuk = (max(f.shape[1] for f in kareler), max(f.shape[0] for f in kareler))
        if buyuk[1] < 0.35 * h and buyuk[0] < 0.35 * w:
            atlanan.append(f"WARNING {etiket}: the drawing is {buyuk[0]}x{buyuk[1]}, very small for the {w}x{h} canvas. The pixel size may be wrong (found {P:.2f}). Narrow it, for example --period 2.8,3.8. If the drawing has no hard pixels, use --smooth")
        # A long animal standing sideways (dog) may not fit the template canvas: if the height fits, the canvas gets wider.
        # Frames are centred on the foot point: with a long tail the width needed is more than the frame width.
        if duz_cizim and EYLEM.get(k["ad"]) != "walk":
            gerek = max(int(2 * max(sheet_cikar.ayak_x(f), f.shape[1] - sheet_cikar.ayak_x(f))) for f in kareler)
        else:
            gerek = buyuk[0]
        if duz_cizim and buyuk[1] <= h and gerek > w - 32 and meta.get("canvas"):
            w = (gerek + 48 + 15) // 16 * 16
            meta["canvas"][EYLEM.get(k["ad"], k["ad"])] = [w, h]
            meta_yol.write_text(json.dumps(meta, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
            atlanan.append(f"NOTE {etiket}: the canvas was made wider, {w}x{h}")
        if buyuk[0] > w or buyuk[1] > h:
            atlanan.append(f"{etiket}: the drawing is {buyuk[0]}x{buyuk[1]} and does not fit the {w}x{h} canvas (pixel size {P:.2f}). Ask for the picture again or change --period")
            return
        yuruyus = duz_cizim and EYLEM.get(k["ad"]) == "walk"
        oturan = sheet_cikar.tuvale_oturt(kareler, altlar, w, h, k["havada"], govde_ortasi=yuruyus)
        if not yuruyus and govde_hizasi_gerekir(k["ad"], meta.get("tur")):
            oturan, kay = sheet_cikar.govdeye_hizala(oturan)
            if any(kay):
                atlanan.append(f"NOTE {etiket}: the body was lined up, frame shifts {kay}")
        if k["ad"] == "oturma_nefes" and meta.get("oturus_cm"):
            ys = (oturan[0][..., 3] > 0).any(1).nonzero()[0]
            verilen = meta.get("duzeltme", {}).get("sit_breath", {}).get("boy", 1)  # a correction that is already in the pet file
            verilen = verilen[0] if isinstance(verilen, list) else verilen
            cizilen, hedef = int(ys[-1] - ys[0] + 1), round(meta["oturus_cm"] * KEDI_PX / KEDI_CM)
            boy = round(cizilen * verilen)
            if abs(boy - hedef) > 0.08 * hedef:
                oran = hedef / cizilen
                cure = (f"In the pet.json file set \"duzeltme\" > \"sit_breath\" > \"boy\" to {oran:.2f}, and the same for the other clips of this picture (rehber/10-size.md)"
                        if 0.6 <= oran <= 1.6 else "That is too far off to resize. Check the pixel size with --period, or ask for the picture again")
                atlanan.append(f"WARNING size: sitting is {boy} pixels tall but should be {hedef}. {cure}")
        if duz_cizim and k["ad"] in YATMA_ZINCIRI:
            zincir[k["ad"]] = (oturan, k)
        sheet_cikar.yaz(oturan, key, k["ad"], k["ms"], tek_yon=not k["yonlu"])
        dosya = etiket.split(" / ")[0]
        if k["ad"] in kaynak:
            atlanan.append(f"NOTE {k['ad']} is in two pictures, {kaynak[k['ad']]} and {dosya}. {dosya} was used. If that is wrong, move it out of uretim/ham and run process again")
        else:
            islenen.append(k["ad"])
        kaynak[k["ad"]] = dosya

    paketler = tur.get("paketler", {})
    periyot = None
    if duz_cizim:
        # Gemini gives every sheet in a different scale: the scale comes from the sitting in the first frame of the sheet.
        # The start and rest pages begin sitting; the others need --ratio.
        hedef = (meta.get("oturus_cm") or KEDI_CM) * KEDI_PX / KEDI_CM
        periyot = 4
    gecici_klasor = tempfile.TemporaryDirectory()
    for ad, yol in ham.items():
        if ad in ("look", "angles"):  # reference sheets, not clips
            continue
        sayfa_olcegi = olcek
        if duz_cizim:
            if palet is not None:  # drop the pink shades from the edges of the look sheet from the palette
                palet = palet[np.minimum(palet[:, 0], palet[:, 2]).astype(int) - palet[:, 1] <= 40]
            if sayfa_olcegi is None:
                if ad not in ("page_start", "page_rest", "page_turn"):
                    atlanan.append(f"{yol.name}: with --smooth this page also needs --ratio. Run process again and add it")
                    continue
                pk = paketler.get(ad[len("page_"):])
                if not pk:
                    atlanan.append(f"{yol.name}: this kind has no page called '{ad[len('page_'):]}'. Check the file name")
                    continue
                try:
                    satir = sheet_cikar.satirlara_bol(str(yol), len(pk))[0]
                    kutu, fg = sheet_cikar.kutular(np.asarray(satir).astype(float), klipler[pk[0]]["kare"])
                except SystemExit as e:
                    atlanan.append(f"{yol.name}: {e}")
                    continue
                ys = fg[kutu[0]].any(1).nonzero()[0]
                sayfa_olcegi = float(hedef / (ys[-1] - ys[0] + 1))
            if not ad.startswith("page_"):
                from PIL import Image
                piksel = Path(gecici_klasor.name) / f"{key}_{ad}.png"
                sheet_cikar.duz_cizimi_pikselle(Image.open(yol), sayfa_olcegi).save(piksel)
                yol = piksel
        if ad.startswith("page_"):  # page sheet: one row is one clip
            pk = paketler.get(ad[len("page_"):])
            if not pk:
                atlanan.append(f"{yol.name}: this kind has no page called '{ad[len('page_'):]}'. Check the file name")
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
            if page_name(ad) in paketler:
                atlanan.append(f"{yol.name}: a page needs the word page in its name. Rename it to {key}_page_{page_name(ad)}{yol.suffix}")
            else:
                atlanan.append(f"{yol.name}: this kind has no clip called '{ad}'. A page is called {key}_page_<page>{yol.suffix}. For clip names run: python3 kod/araclar/new_pet.py list")
            continue
        try:
            kareler, altlar, P = sheet_cikar.kareleri_cikar(str(yol), k["kare"], aralik[0], aralik[1], periyot)
        except (SystemExit, OSError) as e:  # OSError: the file is damaged or not a picture
            atlanan.append(f"{yol.name}: {e}")
            continue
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
        # Clips in the air are moved into place; a jump that cannot be fixed is reported loudly (kayma.py).
        kd = y["kediler"] / key
        rapor += [f"{key}/{ad}: moved {d:+d} px sideways" for ad, d in kayma.duzelt(kd)]
        rapor += [f"JUMP {key}/{ad}: jumps {d:+d} px compared with {ref}. Check the drawing" for ad, ref, d in kayma.sapmalar(kd)]
    sonuc = []
    if paketle_calistir and islenen:
        sonuc, _ = dogrula.hayvan_denetle(key)
    return islenen, atlanan, rapor, sonuc


def disa_aktar(key, hedef=None, kok=None):
    """Writes the folder kediler/<key>/ into the file <key>.karakter (a zip)."""
    y = yollar(kok)
    kd = y["kediler"] / key
    rt = kd / "paketler" / "temel" / "runtime.json"
    if not rt.exists():
        raise SystemExit(f"{key} is not packed yet. Run this first: python3 kod/araclar/new_pet.py process {key}")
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
    print("Kinds and their clips: name, frames, frame size. * = required")
    ingilizce = {dosya: ad for ad, dosya in reversed(KINDS.items())}
    for p in sorted(yollar(kok)["turler"].glob("*.json")):
        t = tur_oku(p.stem, kok)
        print(f"\n{ingilizce.get(p.stem, p.stem)}: {t['baslik']}")
        for k in t["klipler"]:
            print(f"   {'*' if k['zorunlu'] else ' '} {k['ad']:20} {clip_name(k['ad']):16} {k['kare']:2} frames  {k['tuval'][0]}x{k['tuval'][1]}")
        print(f"   pages: look, {', '.join(t.get('paketler', {}))}")
        if t.get("not") and t["not"] != GENERATED:
            print(f"   ({t['not']})")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sp = ap.add_subparsers(dest="typed", required=True, metavar="command")

    def command(parser, name):
        parser.set_defaults(command=name)
        return parser

    def option(parser, name, old, **kw):
        """An option and its old Turkish spelling. The old one works but is not shown in --help."""
        dest = name[2:].replace("-", "_")
        parser.add_argument(name, dest=dest, **kw)
        kw = {k: v for k, v in kw.items() if k not in ("help", "default")}
        parser.add_argument(old, dest=dest, default=argparse.SUPPRESS, help=argparse.SUPPRESS, **kw)

    p = command(sp.add_parser("new", aliases=["yeni"], help="start a character: pet file and one art request per clip"), "new")
    p.add_argument("name")
    option(p, "--kind", "--tur", default="cat", help=f"{', '.join(KINDS)}, or a template of your own in rehber/turler")
    option(p, "--key", "--anahtar", help="folder name; made from the name if left out")
    option(p, "--identity", "--kimlik", default="", help="colours, markings and which side they are on")
    option(p, "--asymmetric", "--asimetrik", action="store_true", help="one-sided marking (patch, eye, ear): warn about mirrored clips")
    option(p, "--profile", "--profil", default="balanced", choices=[*PROFILE_NAMES, *PROFILLER], metavar="PROFILE",
           help=f"temperament: {', '.join(PROFILE_NAMES)}")
    option(p, "--overwrite", "--uzerine-yaz", action="store_true", help="write the requests again for an existing character")
    option(p, "--height-px", "--boy-px", help="sprite height asked for in the look request, for example 100 to 112")
    option(p, "--scale", "--carpan", type=float, help="canvas factor; worked out from the sitting height if left out")
    option(p, "--sitting-cm", "--oturus-cm", type=float, help="real sitting height, ground to top of the head; a cat is 40")
    option(p, "--color", "--renk", help="icon main colour r,g,b")
    option(p, "--mark", "--isaret", help="icon marking colour r,g,b")

    p = command(sp.add_parser("page", aliases=["sayfa"], help="one picture and one message for one page of art (look, start, rest, held...)"), "page")
    p.add_argument("key")
    p.add_argument("page")

    p = command(sp.add_parser("process", aliases=["isle"], help="cut, pack and check the art in uretim/ham"), "process")
    p.add_argument("key")
    option(p, "--period", "--aralik", default="3,12", help="search range for the pixel size (sheet pixels per game pixel), for example 2.8,3.8")
    option(p, "--smooth", "--duz-cizim", action="store_true", help="the art has no hard pixels: shrink it to real size and make pixels")
    option(p, "--ratio", "--olcek", type=float, help="with --smooth: game pixels per sheet pixel")

    p = command(sp.add_parser("export", aliases=["disa-aktar"], help="write <key>.karakter, one file to share"), "export")
    p.add_argument("key")
    option(p, "--to", "--hedef", help="target file")

    p = command(sp.add_parser("grid", aliases=["toplu"], help="older way: one request and one grid per page"), "grid")
    p.add_argument("key")
    option(p, "--page", "--paket", help="only this page")
    option(p, "--skip", "--cikar", default="", help="clips to leave out, separated by commas (for example pati_vurma,yuvarlanma)")

    p = command(sp.add_parser("angles", aliases=["acilar"], help="older way: request for five views, used as a reference"), "angles")
    p.add_argument("key")
    command(sp.add_parser("templates", aliases=["sablonlar"], help="write rehber/turler and the guide tables again from the curriculum"), "templates")
    command(sp.add_parser("list", aliases=["liste"], help="kinds and their clips"), "list")

    s = ap.parse_args(argv)
    rgb = lambda v: [int(x) for x in v.split(",")] if v else None
    if s.command == "new":
        key, klasor = yeni(s.name, s.kind, s.key, s.identity, s.asymmetric, s.profile, rgb(s.color), rgb(s.mark), carpan=s.scale,
                           uzerine=s.overwrite, boy_px=s.height_px, oturus_cm=s.sitting_cm)
        print(f"Ready: {key}\nNext: python3 kod/araclar/new_pet.py page {key} look\n(To draw single clips instead of pages, see {klasor / 'TODO.md'})")
    elif s.command == "process":
        islenen, atlanan, rapor, sonuc = isle(s.key, aralik=tuple(float(x) for x in s.period.split(",")),
                                             duz_cizim=s.smooth, olcek=s.ratio)
        print("processed:", ", ".join(islenen) or "none")
        for t in atlanan:
            print(t if t.startswith(("WARNING", "NOTE")) else f"SKIPPED: {t}")
        kisa = lambda ad: re.sub(r"_(right|left)$", "", ad)
        cizilmemis = [kisa(r.split(":")[0].split("/")[1]) for r in rapor if "not drawn yet" in r]
        ayna = {kisa(klip) for _, klip, kod, _ in sonuc if kod == "asimetri"}
        for r in rapor:
            if "not drawn yet" not in r and "ASYMMETRY" not in r:
                print("pack:", r)
        if cizilmemis:
            print("not drawn yet:", ", ".join(dict.fromkeys(cizilmemis)))
        if ayna:
            print(f"NOTE one sided mark: {len(ayna)} left facing clips are mirror copies, so the mark is on the wrong side there. "
                  "You can leave it, or see rehber/03-process.md")
        for sev, klip, kod, msg in (x for x in sonuc if x[2] != "asimetri"):
            print(f"  {sev:6} {klip:20} {kod:10} {msg}")
        if not islenen:
            print(f"Nothing was processed. Save your pictures in uretim/ham/ with the names that the page command prints, for example {s.key}_page_start.jpeg, then run process again.")
    elif s.command == "grid":
        for p in toplu(s.key, s.page, cikar=tuple(x for x in s.skip.split(",") if x)):
            print("wrote:", p)
    elif s.command == "page":
        for p in sayfa(s.key, s.page):
            print("wrote:", p)
        ad = page_name(s.page)
        gonder = "your photos and the message" if ad == "look" else "the picture and the message"
        print(f"Send {gonder} to your image generator. Save its result as uretim/ham/{s.key}_{'look' if ad == 'look' else 'page_' + ad}.jpeg")
    elif s.command == "templates":
        for p in sablonlar() + tablolari_yaz():
            print("wrote:", p)
    elif s.command == "angles":
        for p in acilar(s.key):
            print("wrote:", p)
    elif s.command == "export":
        print("wrote:", disa_aktar(s.key, s.to))
    else:
        liste_yaz()
    return 0


if __name__ == "__main__":
    sys.exit(main())
