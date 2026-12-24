"""Consistency between the repository and its documents. A red test means one place was updated and another was not."""
import ast
import json
import re
import subprocess
from pathlib import Path

import paketle

ROOT = Path(__file__).resolve().parents[2]


def read(path):
    return (ROOT / path).read_text(encoding="utf-8")


def built_in_keys():
    return re.findall(r"^!kediler/(\w+)/$", read(".gitignore"), re.M)


def test_clip_table_matches_the_packer():
    rows = set(re.findall(r"^\| \d \| (\w+) \|", read("rehber/06-clip-list.md"), re.M))
    clips = {re.sub(r"_(right|left)$", "", name) for name in paketle.KLIPLER}
    assert rows == clips | {"gaze"}, "rehber/06 and paketle.KLIPLER differ"


def test_guide_tables_match_the_curriculum():
    """If this fails, run: python kod/araclar/new_pet.py templates"""
    import new_pet
    for name in sorted({chapter for chapter, _ in new_pet.kilavuz_tablolari()}):
        text = read(f"rehber/{name}")
        assert new_pet.tablolu_metin(name, text) == text, f"rehber/{name} and rehber/mufredat.json differ"


def test_every_clip_and_page_is_described_once():
    data = json.loads(read("rehber/mufredat.json"))
    clips = [clip for kind in data["turler"].values() for clip in kind["klipler"]]
    described = [clip["ad"] for clip in clips if "use" in clip]
    assert sorted(described) == sorted({clip["ad"] for clip in clips})
    assert set(data["pages"]) == {"look"} | {page for kind in data["turler"].values() for page in kind["sablon"]["paketler"]}


def test_built_in_characters_are_named_everywhere():
    names = [json.loads(read(f"kediler/{key}/kedi.json"))["name"] for key in built_in_keys()]
    assert names
    for doc in ("README.md", "README.tr.md", "LICENSE-ART.md", "NOTICE.md"):
        text = read(doc)
        assert not [n for n in names if n not in text], f"{doc} does not name every built-in character"


def test_every_kind_is_documented():
    for kind in (p.stem for p in ROOT.glob("rehber/turler/*.json")):
        for doc in ("rehber/08-other-ways.md", "SKILL.md"):
            assert kind in read(doc), f"{doc} does not mention the kind {kind}"


def test_every_chapter_is_listed():
    index = read("rehber/README.md")
    for chapter in ROOT.glob("rehber/[0-9]*.md"):
        assert f"]({chapter.name})" in index, f"rehber/README.md does not list {chapter.name}"


def test_wizard_commands_are_in_the_guide():
    commands = re.findall(r'add_parser\(\s*"([\w-]+)"', read("kod/araclar/new_pet.py"))
    guide = "".join(p.read_text(encoding="utf-8") for p in ROOT.glob("rehber/*.md"))
    assert commands
    assert not [c for c in commands if f"new_pet.py {c}" not in guide]


def test_documents_use_the_english_names():
    """Old names keep working, but nobody should learn them. docs/ is the decision log and may name them."""
    import new_pet
    old = ["karakter_ekle.py", "YAPILACAKLAR", "_kimlik.jpeg", "_acilar.jpeg", "_paket_", "--tur ", "--kimlik ", "--duz-cizim", "--oturus-cm", "--olcek", "--aralik"]
    old += [f"`{name}`" for name in new_pet.OLD_PAGES] + [f"`{c}`" for c in ("yeni", "isle", "sayfa", "toplu", "acilar", "disa-aktar", "sablonlar")]
    for doc in ["AGENTS.md", "SKILL.md", *(p.relative_to(ROOT).as_posix() for p in ROOT.glob("rehber/*.md"))]:
        assert not [n for n in old if n in read(doc)], f"{doc} uses an old name"


def test_links_between_documents_work():
    broken = []
    for doc in ROOT.rglob("*.md"):
        if "target" in doc.parts:
            continue
        for link in re.findall(r"\]\(([^)#\s]+)", doc.read_text(encoding="utf-8")):
            if "://" not in link and not (doc.parent / link).exists():
                broken.append(f"{doc.relative_to(ROOT)}: {link}")
    assert not broken


def test_every_picture_has_a_stated_licence():
    text = read("LICENSE-ART.md")
    covered = [path for path in re.findall(r"`([\w./-]+/)`", text)]
    listed = subprocess.run(["git", "ls-files", "*.png", "*.jpg", "*.jpeg", "*.gif"], cwd=ROOT, capture_output=True, text=True)
    if listed.returncode == 0:
        pictures = listed.stdout.splitlines()
    else:  # the clean copy of gonder_oncesi.py has no .git and holds only tracked files
        pictures = [p.relative_to(ROOT).as_posix() for ext in ("png", "jpg", "jpeg", "gif") for p in ROOT.rglob(f"*.{ext}")]
    stray = [p for p in pictures if "target" not in p.split("/") and not p.startswith(tuple(covered))]
    assert covered and not stray, f"LICENSE-ART.md does not cover: {stray[:5]}"


WIZARD_TOOLS = ("new_pet", "sheet_cikar", "paketle", "dogrula", "kayma", "boy", "mufredat", "gonder_oncesi")
TURKISH_LETTERS = set("çğıöşüÇĞİÖŞÜ")
# Words as whole words: finding slugs like "klip-yok" and file names like "_paket_" do not count.
TURKISH_WORDS = re.compile(
    r"(?<![\w-])(yok|var|yazildi|bekleniyor\w*|beklenen|bulunamadi|kare|degil|gerekir|henuz|eksik|hazir|komutlar|islenen|"
    r"atlandi|paket|sayfa|satir|tuval|klibi|klip|kaydirma|piksel|hata|uyari|olmali|bilinmeyen|zaten|icin|bu|ve|ile|gore|sigmiyor|bak|kayma(?!\.py)|asimetri|yapilacaklar|onizleme|testleri|denetimi|toplam|yeni|bulgu|klipler|kliplerin|paketler|karakter|"
    r"hayvan\w*|dosya\w*|yalniz|govde|gozle|zemin|uygula\w*|varsayilan|ornek|yaz|yazar|doner)(?![\w-])", re.I)
# Names inside a text are not language: `quoted` or "quoted" words, paths, options, placeholders, check codes
# with their meaning after two spaces, the finding types EKSIK and BAK, the option value govde, and commands of a tool (mufredat.py sayfa, "sayfa: ...").
NAMES = re.compile(r"""`[^`]*`|"[^"]*"|\{\w*\}|--[\w-]+|\S*[/_]\S*|\b(?:EKSIK|BAK)\b|\bgovde(?= \(body\)| for clips)|\w*\.\w+|\w+(?=  )|(?<=\.py )\w+|\bsayfa(?=:)""")
LETTER_TABLE = "ığüşöçİĞÜŞÖÇ"  # anahtar_yap turns these into plain letters


def turkish(text):
    if text == LETTER_TABLE:
        return False
    single_name = " " not in text and not text.endswith(":")  # a key, a clip name, a stored value
    return bool(TURKISH_LETTERS & set(text)) or not single_name and bool(TURKISH_WORDS.search(NAMES.sub(" ", text)))


def test_the_language_check_sees_turkish():
    for text in ("Rust testleri", "yazildi:", "kayma, cizime bak", "toplam 3", "# Yapilacaklar", ": ASIMETRI: ", "önizleme", " tuvale sigmiyor (periyot"):
        assert turkish(text), text
    for text in ("klipler", "paketler/temel", "  zemin        ground: the frames", "run `isle` or kod/araclar/kayma.py", 'set "duzeltme" > "boy"'):
        assert not turkish(text), text


def test_wizard_tools_speak_english():
    """Messages, help, docstrings and data texts of the character tools are English. Caught by Turkish letters and common words."""
    found = []
    for name in WIZARD_TOOLS:
        for node in ast.walk(ast.parse(read(f"kod/araclar/{name}.py"))):
            if isinstance(node, ast.Constant) and isinstance(node.value, str) and turkish(node.value):
                found.append(f"{name}.py:{node.lineno}: {node.value[:60]!r}")

    def texts(value, key, where):
        if isinstance(value, dict):
            for k, v in value.items():
                texts(v, k, f"{where}.{k}")
        elif isinstance(value, list):
            for i, v in enumerate(value):
                texts(v, key, f"{where}[{i}]")
        elif isinstance(value, str) and (key in ("aciklama", "baslik", "not", "turetilen", "hareket", "use")
                                         or ".pages." in where
                                         or ".dersler." in where or ".pozlar." in where):
            # Hanım is the name of a built-in character, written the same in every language.
            if turkish(value.replace("Hanım", "")):
                found.append(f"{where}: {value[:60]!r}")
    for path in ["rehber/mufredat.json", *sorted(p.relative_to(ROOT).as_posix() for p in ROOT.glob("rehber/turler/*.json"))]:
        texts(json.loads(read(path)), "", path)
    assert not found, "Turkish text left:\n" + "\n".join(found)


def test_no_leftovers_of_a_merge():
    marker = re.compile(r"^(<{7}|>{7}) ", re.M)
    files = [p for ext in ("md", "py", "json", "yml", "rs", "kt", "kts", "toml") for p in ROOT.rglob(f"*.{ext}")
             if not {"target", "build", ".git"} & set(p.parts)]
    assert files and not [p.relative_to(ROOT).as_posix() for p in files if marker.search(p.read_text(encoding="utf-8", errors="replace"))]


def test_a_new_character_stays_out_of_git():
    """The privacy chapter promises this."""
    files = ["uretim/ham/pamuk_look.jpeg", "uretim/onayli/pamuk.pet.json", "uretim/promptlar/pamuk/page_look.txt",
             "uretim/taslak/pamuk_x.gif", "kediler/pamuk/kedi.json", "pamuk.karakter"]
    out = subprocess.run(["git", "check-ignore", "--no-index", *files], cwd=ROOT, capture_output=True, text=True)
    if out.returncode != 128:
        assert out.stdout.split() == files
