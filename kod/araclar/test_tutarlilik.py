"""Consistency between the repository and its documents. A red test means one place was updated and another was not."""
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
    rows = set(re.findall(r"^\| \d \| (\w+) \|", read("rehber/06-klip-listesi.md"), re.M))
    clips = {re.sub(r"_(right|left)$", "", name) for name in paketle.KLIPLER}
    assert rows == clips | {"gaze"}, "rehber/06 and paketle.KLIPLER differ"


def test_built_in_characters_are_named_everywhere():
    names = [json.loads(read(f"kediler/{key}/kedi.json"))["name"] for key in built_in_keys()]
    assert names
    for doc in ("README.md", "README.tr.md", "LICENSE-ART.md", "NOTICE.md"):
        text = read(doc)
        assert not [n for n in names if n not in text], f"{doc} does not name every built-in character"


def test_every_kind_is_documented():
    for kind in (p.stem for p in ROOT.glob("rehber/turler/*.json")):
        for doc in ("rehber/08-karakter-ekle.md", "SKILL.md"):
            assert kind in read(doc), f"{doc} does not mention the kind {kind}"


def test_every_chapter_is_listed():
    index = read("rehber/README.md")
    for chapter in ROOT.glob("rehber/[0-9]*.md"):
        assert f"]({chapter.name})" in index, f"rehber/README.md does not list {chapter.name}"


def test_wizard_commands_are_in_the_guide():
    commands = re.findall(r'add_parser\(\s*"([\w-]+)"', read("kod/araclar/new_pet.py"))
    guide = read("rehber/08-karakter-ekle.md")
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
