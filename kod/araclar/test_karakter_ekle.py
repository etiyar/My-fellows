import json
import sys
import zipfile
from pathlib import Path

import numpy as np
import pytest
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).parent))
import karakter_ekle as ke  # noqa: E402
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
    assert (klasor / "00_kimlik.md").exists() and (klasor / "YAPILACAKLAR.md").exists()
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
    yazilan = ke.toplu(key, "baslangic")
    adlar = [p.name for p in yazilan]
    assert "izgara_2-3-4-4-8.png" in adlar and "toplu_baslangic.md" in adlar
    ig = [p for p in yazilan if p.name == "izgara_2-3-4-4-8.png"][0]
    assert ig.parent.name == "_izgaralar"  # izgaralar karakterden bagimsiz, ortak klasorde
    izg = Image.open(ig)
    assert izg.size == (8 * 160, 5 * 160)  # 8 kare en genis satir, 5 satir
    md = [p for p in yazilan if p.suffix == ".md"][0].read_text(encoding="utf-8")
    assert "Row 5: yurume, 8 frames" in md and md.startswith("These are the instructions")
    assert "uretim/ham" in md.split("\n")[0] or "izgara_2-3-4-4-8.png" in md.split("\n")[0]
    assert "paket_baslangic.jpeg" not in md  # md yalniz prompt: kaydetme talimati icermez
    with pytest.raises(SystemExit):
        ke.toplu(key, "yok")


def test_isle_cuts_a_multi_row_sheet_into_clips(kok):
    key, _ = ke.yeni("Pamuk", "nesne")  # nesne/temel: oturma_nefes 2 kare, yurume 6 kare
    sahte_paket(kok / "uretim" / "ham" / "pamuk_paket_temel.png", [2, 6])
    islenen, atlanan, rapor, sonuc = ke.isle(key)
    assert islenen == ["oturma_nefes", "yurume"], atlanan
    rt = json.loads((kok / "kediler" / "pamuk" / "paketler" / "temel" / "runtime.json").read_text())["clips"]
    assert rt["sit_breath"]["frame_count"] == 2 and rt["walk_right"]["frame_count"] == 6


def test_isle_reports_wrong_row_count(kok):
    key, _ = ke.yeni("Pamuk", "nesne")
    sahte_paket(kok / "uretim" / "ham" / "pamuk_paket_temel.png", [2])  # 2 satir bekleniyor, 1 var
    islenen, atlanan, rapor, sonuc = ke.isle(key)
    assert islenen == [] and any("satir" in a for a in atlanan)


def test_sablonlar_mufredatla_ayni(tmp_path):
    """rehber/turler mufredattan uretilir. Kirilirsa: python kod/araclar/karakter_ekle.py sablonlar"""
    for p in ke.sablonlar(tmp_path):
        assert p.read_text(encoding="utf-8") == (KOK / "rehber" / "turler" / p.name).read_text(encoding="utf-8"), p.name


def test_dort_sayfa_yasayan_karaktere_yeter():
    """Motorun istedigi butun zorunlu klipler ve tasima, ilk uc pakette."""
    for t in json.loads(ke.MUFREDAT.read_text(encoding="utf-8"))["turler"].values():
        ilk = {a for p in ("baslangic", "dinlenme", "kucak") for a in t["sablon"]["paketler"][p]}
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
    (mesaj,) = ke.sayfa(key, "kimlik")
    assert "golden retriever" in mesaj.read_text(encoding="utf-8")
    with pytest.raises(SystemExit):
        ke.sayfa(key, "baslangic")  # once kimlik
    Image.new("RGB", (640, 200), (255, 0, 255)).save(kok / "uretim" / "ham" / "bal_kimlik.png")
    resim, mesaj = ke.sayfa(key, "baslangic")
    yazi = mesaj.read_text(encoding="utf-8")
    assert "Row 5: 8 frames" in yazi and "already hold" not in yazi
    # Onayli paket varsa kopru kliplerin iki ucu hazir gelir.
    import shutil
    shutil.copytree(KOK / "kediler" / "refik", kok / "kediler" / "bal")
    resim, mesaj = ke.sayfa(key, "dinlenme")
    yazi = mesaj.read_text(encoding="utf-8")
    assert "row 1 box 1, row 1 box 4, row 2 box 1, row 2 box 4" in yazi
    im = np.asarray(Image.open(resim))
    assert im.shape[1] == 2048 and (im[430:] != (255, 0, 255)).any(-1).mean() > 0.02
