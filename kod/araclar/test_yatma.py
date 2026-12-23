"""Yatma zinciri: govdenin arka ucu yerinde kalir (duz cizimle yapilan karakterler)."""
import json
from pathlib import Path

import numpy as np
import pytest
from PIL import Image

KOK = Path(__file__).resolve().parents[2]
ZINCIR = ("lie", "sleepin", "sleep")


@pytest.mark.parametrize("yon", ["right", "left"])
def test_bal_yatarken_ve_uyurken_kaymaz(yon):
    paket = KOK / "kediler" / "bal" / "paketler" / "temel"
    klipler = json.loads((paket / "runtime.json").read_text(encoding="utf-8"))["clips"]
    uclar = {}
    for ad in ZINCIR:
        k = klipler[f"{ad}_{yon}"]
        sayfa = np.array(Image.open(paket / k["sheet"]).convert("RGBA"))
        for i in range(k["frame_count"]):
            xs = np.nonzero(sayfa[:, i * k["frame_w"]:(i + 1) * k["frame_w"], 3].any(0))[0]
            uc = xs[0] if yon == "right" else xs[-1] + 1
            uclar[f"{ad} {i}"] = int(uc) - k["frame_w"] // 2
    assert max(uclar.values()) - min(uclar.values()) <= 2, sorted(set(uclar.items()), key=lambda x: x[1])
