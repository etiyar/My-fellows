"""Ana sayfa: İngilizce ve Türkçe hali aynı kalmalı, görseller ve bağlantılar yerinde olmalı."""
import re
from pathlib import Path

import pytest

KOK = Path(__file__).resolve().parents[2]
EN, TR = ((KOK / f).read_text(encoding="utf-8") for f in ("README.md", "README.tr.md"))


def iskelet(m):
    """Dilden bağımsız düzen: başlıklar, görseller, listeler, tablolar, kalın soru satırları."""
    m = re.sub(r"_(en|tr)\.svg", ".svg", m)
    return re.findall(r"^## |^\d\. |^\| |<details>|docs/img/[\w.]+|^\*\*(?=.*<br>$)", m, re.M)


def test_iki_dil_ayni_duzende():
    assert iskelet(EN) == iskelet(TR), "README.md ile README.tr.md ayrıştı: birine eklenen öbürüne de eklenir"
    assert len(iskelet(EN)) > 40


def test_dil_secenegi_en_ustte():
    assert "README.tr.md" in EN[:600] and "README.md" in TR[:600]


@pytest.mark.parametrize("metin", [EN, TR], ids=["en", "tr"])
def test_yerel_baglantilar_var(metin):
    for yol in re.findall(r'(?:src|href)="([^"]+)"|\]\(([^)]+)\)', metin):
        yol = yol[0] or yol[1]
        if not yol.startswith("http"):
            assert (KOK / yol).exists(), yol
