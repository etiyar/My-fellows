import json
import sys
import zipfile
from pathlib import Path

import numpy as np
import pytest
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).parent))
import new_pet as ke  # noqa: E402
import dogrula  # noqa: E402
import paketle  # noqa: E402
import sheet_cikar  # noqa: E402

KOK = Path(__file__).resolve().parents[2]


@pytest.fixture()
def kok(tmp_path, monkeypatch):
    (tmp_path / "rehber").mkdir()
    import shutil
    shutil.copytree(KOK / "rehber" / "turler", tmp_path / "rehber" / "turler")
    monkeypatch.setattr(ke, "KOK", tmp_path)
    monkeypatch.setattr(paketle, "ONAYLI", tmp_path / "uretim" / "onayli")
    monkeypatch.setattr(paketle, "KEDILER", tmp_path / "kediler")
    monkeypatch.setattr(sheet_cikar, "ONAYLI", tmp_path / "uretim" / "onayli")
    monkeypatch.setattr(sheet_cikar, "TASLAK", tmp_path / "uretim" / "taslak")
    monkeypatch.setattr(dogrula, "ONAYLI", tmp_path / "uretim" / "onayli")
    monkeypatch.setattr(dogrula, "KEDILER", tmp_path / "kediler")
    monkeypatch.setattr(dogrula, "TASLAK", tmp_path / "uretim" / "taslak")
    return tmp_path


def sahte_sayfa(yol, n=2, P=7, fw=20, fh=16):
    sayfa = np.zeros((fh * P, fw * P * n, 3), np.uint8)
    sayfa[:] = (255, 0, 255)
    rng = np.random.default_rng(3)
    for i in range(n):
        for y in range(10):
            for x in range(12):
                renk = (180 + int(rng.integers(0, 3)) * 20, 60 + (x * 11) % 120, 40 + (y * 17) % 120)
                x0, y0 = (i * fw + 4 + x) * P, (4 + y) * P
                sayfa[y0:y0 + P, x0:x0 + P] = renk
    Image.fromarray(sayfa).save(yol)


def test_anahtar_yap():
    assert ke.anahtar_yap("Şimşek Çavuş") == "simsekcavus"
    with pytest.raises(SystemExit):
        ke.anahtar_yap("!!!")


def test_yeni_writes_pet_json_and_prompts(kok):
    key, klasor = ke.yeni("Pamuk", "dort_ayak", kimlik="cream tabby", asimetrik=True)
    assert key == "pamuk"
    meta = json.loads((kok / "uretim" / "onayli" / "pamuk.pet.json").read_text(encoding="utf-8"))
    assert meta["name"] == "Pamuk" and meta["asymmetric"] is True
    assert meta["canvas"]["swat"] == [96, 128] and meta["canvas"]["walk"] == [96, 96]
    assert (klasor / "00_look.md").exists() and (klasor / "TODO.md").exists()
    assert "cream tabby" in (klasor / "05_yurume.md").read_text(encoding="utf-8")
    with pytest.raises(SystemExit):
        ke.yeni("Pamuk", "dort_ayak")  # ayni anahtar iki kez olmaz
    with pytest.raises(SystemExit):
        ke.yeni("X", "yok_boyle_tur")


def test_isle_packages_and_exports(kok):
    key, _ = ke.yeni("Pamuk", "nesne")
    sahte_sayfa(kok / "uretim" / "ham" / "pamuk_oturma_nefes.png")
    sahte_sayfa(kok / "uretim" / "ham" / "pamuk_bilinmeyen.png")
    islenen, atlanan, rapor, sonuc = ke.isle(key)
    assert islenen == ["oturma_nefes"]
    assert any("bilinmeyen" in a for a in atlanan)
    rt = json.loads((kok / "kediler" / "pamuk" / "paketler" / "temel" / "runtime.json").read_text())
    assert "sit_breath" in rt["clips"]
    dosya = ke.disa_aktar(key)
    with zipfile.ZipFile(dosya) as z:
        adlar = z.namelist()
    assert "kedi.json" in adlar and "karakter.json" in adlar and "paketler/temel/runtime.json" in adlar
    assert "paketler/temel/sheets/sit_breath.png" in adlar


def test_isle_unknown_character_fails(kok):
    with pytest.raises(SystemExit):
        ke.isle("yok")


def sahte_paket(yol, kareler_per_satir, P=7, fw=20, fh=16):
    cols = max(kareler_per_satir)
    sayfa = np.zeros((fh * P * len(kareler_per_satir), fw * P * cols, 3), np.uint8)
    sayfa[:] = (255, 0, 255)
    rng = np.random.default_rng(5)
    for r, n in enumerate(kareler_per_satir):
        for i in range(n):
            for y in range(10):
                for x in range(12):
                    renk = (180 + int(rng.integers(0, 3)) * 20, 60 + (x * 11) % 120, 40 + (y * 17) % 120)
                    x0, y0 = (i * fw + 4 + x) * P, (r * fh + 4 + y) * P
                    sayfa[y0:y0 + P, x0:x0 + P] = renk
    Image.fromarray(sayfa).save(yol)


def test_toplu_writes_grid_and_prompt(kok):
    key, _ = ke.yeni("Pamuk", "dort_ayak")
    yazilan = ke.toplu(key, "start")
    adlar = [p.name for p in yazilan]
    assert "izgara_2-3-4-4-8.png" in adlar and "grid_start.md" in adlar
    ig = [p for p in yazilan if p.name == "izgara_2-3-4-4-8.png"][0]
    assert ig.parent.name == "_izgaralar"  # izgaralar karakterden bagimsiz, ortak klasorde
    izg = Image.open(ig)
    assert izg.size == (8 * 160, 5 * 160)  # 8 kare en genis satir, 5 satir
    md = [p for p in yazilan if p.suffix == ".md"][0].read_text(encoding="utf-8")
    assert "Row 5: walk, 8 frames" in md and md.startswith("These are the instructions")
    assert "uretim/ham" in md.split("\n")[0] or "izgara_2-3-4-4-8.png" in md.split("\n")[0]
    assert "page_start.jpeg" not in md  # md yalniz prompt: kaydetme talimati icermez
    with pytest.raises(SystemExit):
        ke.toplu(key, "yok")


def test_isle_cuts_a_multi_row_sheet_into_clips(kok):
    key, _ = ke.yeni("Pamuk", "nesne")  # nesne/temel: oturma_nefes 2 kare, yurume 6 kare
    sahte_paket(kok / "uretim" / "ham" / "pamuk_page_basic.png", [2, 6])
    islenen, atlanan, rapor, sonuc = ke.isle(key)
    assert islenen == ["oturma_nefes", "yurume"], atlanan
    rt = json.loads((kok / "kediler" / "pamuk" / "paketler" / "temel" / "runtime.json").read_text())["clips"]
    assert rt["sit_breath"]["frame_count"] == 2 and rt["walk_right"]["frame_count"] == 6


def test_isle_reports_wrong_row_count(kok):
    key, _ = ke.yeni("Pamuk", "nesne")
    sahte_paket(kok / "uretim" / "ham" / "pamuk_page_basic.png", [2])  # 2 rows expected, 1 present
    islenen, atlanan, rapor, sonuc = ke.isle(key)
    assert islenen == [] and any("rows" in a for a in atlanan)


def test_sablonlar_mufredatla_ayni(tmp_path):
    """rehber/turler mufredattan uretilir. Kirilirsa: python kod/araclar/new_pet.py templates"""
    for p in ke.sablonlar(tmp_path):
        assert p.read_text(encoding="utf-8") == (KOK / "rehber" / "turler" / p.name).read_text(encoding="utf-8"), p.name


def test_dort_sayfa_yasayan_karaktere_yeter():
    """Motorun istedigi butun zorunlu klipler ve tasima, ilk uc pakette."""
    for t in json.loads(ke.MUFREDAT.read_text(encoding="utf-8"))["turler"].values():
        ilk = {a for p in ("start", "rest", "held") for a in t["sablon"]["paketler"][p]}
        uc = {"havalanma", "ucus", "inis"}  # ucanin kendi sayfasi
        assert {k["dosya"] for k in t["klipler"] if k["zorunlu"]} - uc <= ilk
        assert {"tutulma", "kaldirma", "dusus"} <= ilk


def test_boy_gercek_olcuden_baslar(kok):
    """Varsayilan boy kediye oranlidir: 40 cm oturan kedi 80 piksel, 60 cm kopek 1,5 kati."""
    def meta(ad, tur, **kw):
        key, _ = ke.yeni(ad, tur, kimlik="x", **kw)
        return json.loads((kok / "uretim" / "onayli" / f"{key}.pet.json").read_text(encoding="utf-8"))
    kedi, kopek, iri = meta("Miu", "dort_ayak"), meta("Karabas", "kopek"), meta("Koca", "kopek", oturus_cm=80)
    assert (kedi["oturus_cm"], kopek["oturus_cm"], iri["oturus_cm"]) == (40, 60, 80)
    w = lambda m: m["canvas"]["sit"][0]
    assert w(kopek) / w(kedi) == pytest.approx(1.5, abs=0.1) and w(iri) / w(kedi) == pytest.approx(2.0, abs=0.1)


def test_duz_cizim_gercek_boya_iner():
    """Yumusak kenarli cizim: sert piksele doner, periyot tam 4 olur, zemin rengi kenara bulasmaz."""
    import sheet_cikar
    buyuk = Image.new("RGB", (800, 800), (255, 0, 255))
    ImageDraw.Draw(buyuk).ellipse((100, 100, 699, 699), fill=(220, 170, 100))
    a = np.asarray(sheet_cikar.duz_cizimi_pikselle(buyuk.resize((400, 400), Image.LANCZOS), 0.5))
    assert a.shape == (800, 800, 3) and (a[::4, ::4].repeat(4, 0).repeat(4, 1) == a).all()
    on = a[~sheet_cikar.macenta(a.astype(float))].astype(int)
    assert abs(len(np.where((a != (255, 0, 255)).any(-1).any(1))[0]) / 4 - 150) <= 2
    assert np.abs(on - (220, 170, 100)).max() < 40


def test_duz_cizim_donuste_her_kare_ayni_boya_gelir():
    """Gemini yan oturusu kucuk cizerse donus sirasinda karakter kuculmesin."""
    import sheet_cikar
    satir = Image.new("RGB", (1200, 400), (255, 0, 255))
    for i, boy in enumerate((300, 280, 260, 250)):
        ImageDraw.Draw(satir).rectangle((100 + i * 250, 350 - boy, 200 + i * 250, 350), fill=(220, 170, 100))
    g = ke._duz_satir(satir, {"ad": "don", "bas": "on_oturma", "kare": 4}, 150, 1.0)
    kutu, fg = sheet_cikar.kutular(np.asarray(g).astype(float), 4)
    boylar = [len(fg[o].any(1).nonzero()[0]) / 4 for o in kutu]
    assert max(boylar) - min(boylar) <= 2 and abs(boylar[0] - 150) <= 2


def test_tek_resim_tek_mesaj(kok):
    # carpan 1: asagida kopru karesi olarak kedi kareleri kullaniliyor.
    key, _ = ke.yeni("Bal", "kopek", kimlik="golden retriever", carpan=1.0)
    (mesaj,) = ke.sayfa(key, "look")
    assert "golden retriever" in mesaj.read_text(encoding="utf-8")
    with pytest.raises(SystemExit):
        ke.sayfa(key, "start")  # once kimlik
    Image.new("RGB", (640, 200), (255, 0, 255)).save(kok / "uretim" / "ham" / "bal_look.png")
    resim, mesaj = ke.sayfa(key, "start")
    yazi = mesaj.read_text(encoding="utf-8")
    assert "Row 5: 8 frames" in yazi and "already hold" not in yazi
    # Onayli paket varsa kopru kliplerin iki ucu hazir gelir.
    import shutil
    shutil.copytree(KOK / "kediler" / "refik", kok / "kediler" / "bal")
    resim, mesaj = ke.sayfa(key, "rest")
    yazi = mesaj.read_text(encoding="utf-8")
    assert "row 1 box 1, row 1 box 4, row 2 box 1, row 2 box 4" in yazi
    im = np.asarray(Image.open(resim))
    assert im.shape[1] == 2048 and (im[430:] != (255, 0, 255)).any(-1).mean() > 0.02


def agac(kok):
    """{path: bytes} of everything below kok except the copied templates."""
    return {p.relative_to(kok).as_posix(): p.read_bytes() for p in kok.rglob("*") if p.is_file() and "turler" not in p.parts}


def test_old_and_new_spelling_write_the_same_files(kok):
    """Every old command and option gives the same result as the new one."""
    import shutil
    look = kok.parent / "look.png"
    Image.new("RGB", (640, 200), (255, 0, 255)).save(look)

    def calistir(yeni, look_adi, *devam):
        for d in ("uretim", "kediler"):
            shutil.rmtree(kok / d, ignore_errors=True)
        ke.main(yeni)
        shutil.copy(look, kok / "uretim" / "ham" / look_adi)
        for komut in devam:
            ke.main(komut)
        sonuc = agac(kok)
        sonuc.pop(f"uretim/ham/{look_adi}")
        return sonuc
    eski = calistir(["yeni", "Bal", "--tur", "kopek", "--anahtar", "bal", "--kimlik", "golden", "--asimetrik", "--profil", "enerjik_deli",
                     "--boy-px", "90 to 100", "--oturus-cm", "70", "--renk", "1,2,3", "--isaret", "4,5,6"], "bal_kimlik.png",
                    ["sayfa", "bal", "kimlik"], ["sayfa", "bal", "baslangic"], ["acilar", "bal"],
                    ["toplu", "bal", "--paket", "oyun", "--cikar", "top_vurus"])
    yeni = calistir(["new", "Bal", "--kind", "dog", "--key", "bal", "--identity", "golden", "--asymmetric", "--profile", "wild",
                     "--height-px", "90 to 100", "--sitting-cm", "70", "--color", "1,2,3", "--mark", "4,5,6"], "bal_look.png",
                    ["page", "bal", "look"], ["page", "bal", "start"], ["angles", "bal"],
                    ["grid", "bal", "--page", "play", "--skip", "top_vurus"])
    assert eski == yeni
    assert {"uretim/promptlar/bal/page_start.png", "uretim/promptlar/bal/grid_play.md"} <= set(yeni)
    meta = json.loads(yeni["uretim/onayli/bal.pet.json"])
    assert (meta["tur"], meta["profile"]) == ("kopek", "enerjik_deli")  # stored values keep the spelling the engine reads


def test_art_saved_under_old_names_is_still_read(kok):
    key, _ = ke.yeni("Pamuk", "object")
    ham = kok / "uretim" / "ham"
    sahte_paket(ham / "pamuk_paket_temel.png", [2, 6])
    assert ke.isle(key)[0] == ["oturma_nefes", "yurume"]
    for ad in ("pamuk_kimlik.png", "pamuk_look.png", "pamuk_paket_kucak.jpeg", "pamuk_acilar.jpg"):
        (ham / ad).write_bytes(b"")
    bulunan = {a: p.name for a, p in ke.ham_dosyalar(key).items()}
    assert bulunan == {"page_basic": "pamuk_paket_temel.png", "look": "pamuk_look.png", "page_held": "pamuk_paket_kucak.jpeg",
                       "angles": "pamuk_acilar.jpg"}


def test_own_template_with_old_page_names_works(kok):
    yol = kok / "rehber" / "turler" / "nesne.json"
    t = json.loads(yol.read_text(encoding="utf-8"))
    t["paketler"] = {"temel": t["paketler"]["basic"]}
    yol.write_text(json.dumps(t), encoding="utf-8")
    assert list(ke.tur_oku("object")["paketler"]) == ["basic"]


def test_every_kind_has_an_english_name():
    assert set(ke.KINDS.values()) == {p.stem for p in (KOK / "rehber" / "turler").glob("*.json")}
    assert set(ke.PROFILE_NAMES.values()) == set(ke.PROFILLER)


def test_the_old_script_name_works():
    import subprocess
    s = subprocess.run([sys.executable, str(KOK / "kod" / "araclar" / "karakter_ekle.py"), "liste"], capture_output=True, text=True)
    assert s.returncode == 0 and "yurume" in s.stdout, s.stderr


def test_sheet_order_does_not_depend_on_the_spelling(kok):
    """Later sheets overwrite clips of earlier ones: a repair page must come after the start page under any name."""
    ham = kok / "uretim" / "ham"
    ham.mkdir(parents=True)
    eski = ["don", "kimlik", "paket_baslangic", "paket_gecis", "yat"]
    yeni = ["don", "look", "page_start", "page_turn", "yat"]
    sira = ["page_start", "page_turn", "don", "look", "yat"]  # a single clip is drawn to replace the one on a page
    for karisim in (eski, yeni, eski[:3] + yeni[3:], yeni[:3] + eski[3:]):
        for p in ham.iterdir():
            p.unlink()
        for ad in karisim:
            (ham / f"bal_{ad}.png").write_bytes(b"")
        assert list(ke.ham_dosyalar("bal")) == sira


def test_every_option_reaches_its_function(kok, monkeypatch):
    """Old and new spelling of every option of new, process and export arrive with the same value."""
    gelen = []
    monkeypatch.setattr(ke, "yeni", lambda *a, **k: gelen.append((a, k)) or ("x", Path("y")))
    monkeypatch.setattr(ke, "isle", lambda *a, **k: gelen.append((a, k)) or ([], [], [], []))
    monkeypatch.setattr(ke, "disa_aktar", lambda *a, **k: gelen.append((a, k)))
    for eski, yeni in (
        (["yeni", "Bal", "--carpan", "1.5", "--uzerine-yaz"], ["new", "Bal", "--scale", "1.5", "--overwrite"]),
        (["isle", "bal", "--aralik", "2.8,3.8", "--duz-cizim", "--olcek", "0.4"], ["process", "bal", "--period", "2.8,3.8", "--smooth", "--ratio", "0.4"]),
        (["disa-aktar", "bal", "--hedef", "a.karakter"], ["export", "bal", "--to", "a.karakter"]),
    ):
        gelen.clear()
        ke.main(eski), ke.main(yeni)
        assert gelen[0] == gelen[1]
        if yeni[0] == "new":
            assert gelen[0][1]["carpan"] == 1.5 and gelen[0][1]["uzerine"] is True
        if yeni[0] == "process":
            assert gelen[0][1] == {"aralik": (2.8, 3.8), "duz_cizim": True, "olcek": 0.4}
        if yeni[0] == "export":
            assert gelen[0][0] == ("bal", "a.karakter")
    gelen.clear()
    ke.main(["process", "bal"])
    assert gelen[0][1] == {"aralik": (3.0, 12.0), "duz_cizim": False, "olcek": None}


def test_smooth_page_is_scaled_from_its_first_sitting_frame(kok):
    """start, rest and turn need no --ratio. Other pages say that they do."""
    key, _ = ke.yeni("Bal", "dog", kimlik="x")
    ham = kok / "uretim" / "ham"
    sayfa = Image.new("RGB", (1600, 900), (255, 0, 255))
    d = ImageDraw.Draw(sayfa)
    for r in range(2):  # page turn: don and yat, 4 frames each
        for c in range(4):
            d.ellipse((100 + c * 380, 60 + r * 440, 300 + c * 380, 360 + r * 440), fill=(220, 170, 100))
    sayfa.save(ham / "bal_page_turn.png")
    sayfa.save(ham / "bal_page_held.png")
    islenen, atlanan, _, _ = ke.isle(key, duz_cizim=True, paketle_calistir=False)
    assert islenen == ["don", "yat"], atlanan
    assert [a for a in atlanan if "bal_page_held.png" in a and "--ratio" in a]


def test_the_sheet_cutter_runs_from_the_command_line(kok, monkeypatch):
    ham = kok / "uretim" / "ham"
    ham.mkdir(parents=True)
    (kok / "uretim" / "onayli").mkdir()
    sahte_sayfa(ham / "x_yurume.png")
    monkeypatch.setattr(sys, "argv", ["sheet_cikar.py", str(ham / "x_yurume.png"), "x", "yurume", "2", "--aralik", "3,12"])
    sheet_cikar.main()
    assert (kok / "uretim" / "onayli" / "x_yurume_sag_sheet.png").exists()


def test_one_bad_picture_does_not_stop_the_others(kok, capsys):
    key, _ = ke.yeni("Pamuk", "object")
    ham = kok / "uretim" / "ham"
    Image.new("RGB", (300, 100), (255, 0, 255)).save(ham / "pamuk_oturma_nefes.png")  # nothing drawn
    (ham / "pamuk_gerinme.png").write_bytes(b"not a picture")
    sahte_sayfa(ham / "pamuk_yurume.png", n=6)
    assert ke.main(["process", key]) == 0
    yazi = capsys.readouterr().out
    assert "processed: yurume" in yazi and "SKIPPED: pamuk_oturma_nefes.png" in yazi
    assert "SKIPPED: WARNING" not in yazi and "SKIPPED: NOTE" not in yazi


def test_a_clip_in_two_pictures_is_reported(kok):
    key, _ = ke.yeni("Pamuk", "object")
    ham = kok / "uretim" / "ham"
    sahte_paket(ham / "pamuk_page_basic.png", [2, 6])
    sahte_sayfa(ham / "pamuk_yurume.png", n=6)
    islenen, atlanan, _, _ = ke.isle(key)
    assert islenen == ["oturma_nefes", "yurume"]
    assert [a for a in atlanan if "yurume is in two pictures, pamuk_page_basic.png and pamuk_yurume.png" in a]


def test_messages_a_stranger_stumbled_over(kok, capsys):
    key, _ = ke.yeni("Pamuk", "object", asimetrik=True)
    ham = kok / "uretim" / "ham"
    sahte_paket(ham / "pamuk_page_basic.png", [2, 6])
    (ham / "pamuk_basic.png").write_bytes(b"")  # a page saved without the word page
    ke.main(["process", key])
    yazi = capsys.readouterr().out
    assert "Rename it to pamuk_page_basic.png" in yazi
    assert yazi.count("one sided mark") == 1 and "asimetri" not in yazi and "ASYMMETRY" not in yazi
    assert yazi.count("not drawn yet") == 1
    ke.main(["list"])
    yazi = capsys.readouterr().out
    assert "\ncat: " in yazi and "yurume" in yazi and "walk" in yazi and "Do not edit" not in yazi


def test_size_warning_ends_when_the_correction_is_written(kok):
    key, _ = ke.yeni("Pamuk", "cat")
    im = Image.new("RGB", (60 * 7 * 2, 70 * 7), (255, 0, 255))
    rng = np.random.default_rng(1)
    for i in range(2):
        for y in range(60):
            for x in range(30):
                x0, y0 = (i * 60 + 10 + x) * 7, (5 + y) * 7
                im.paste((int(rng.integers(90, 200)), 60 + x * 3, 40 + y), (x0, y0, x0 + 7, y0 + 7))
    im.save(kok / "uretim" / "ham" / "pamuk_oturma_nefes.png")
    uyari = lambda: [a for a in ke.isle(key, paketle_calistir=False, aralik=(6, 8))[1] if a.startswith("WARNING size")]
    assert "60 pixels tall but should be 80" in uyari()[0] and "1.33" in uyari()[0]
    pet = kok / "uretim" / "onayli" / "pamuk.pet.json"
    meta = json.loads(pet.read_text(encoding="utf-8"))
    meta["duzeltme"] = {"sit_breath": {"boy": 1.33}}
    pet.write_text(json.dumps(meta), encoding="utf-8")
    assert uyari() == []


@pytest.mark.parametrize("kind, expected, absent", [
    ("nesne", "SAME object", "natural anatomy"),
    ("iki_ayak", "SAME person", "like a real animal"),
    ("dort_ayak", "like a real animal", "SAME object"),
])
def test_look_message_speaks_of_what_the_pet_is(kok, kind, expected, absent):
    key, _ = ke.yeni("Toto", kind, kimlik="x")
    text = ke.sayfa(key, "look")[0].read_text(encoding="utf-8")
    assert expected.lower() in text.lower()
    assert absent.lower() not in text.lower()
