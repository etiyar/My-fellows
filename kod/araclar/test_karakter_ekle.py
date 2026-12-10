import json
import sys
import zipfile
from pathlib import Path

import numpy as np
import pytest
from PIL import Image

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
    assert "cream tabby" in (klasor / "02_yurume.md").read_text(encoding="utf-8")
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
    assert "kedi.json" in adlar and "paketler/temel/runtime.json" in adlar
    assert "paketler/temel/sheets/sit_breath.png" in adlar


def test_isle_unknown_character_fails(kok):
    with pytest.raises(SystemExit):
        ke.isle("yok")
