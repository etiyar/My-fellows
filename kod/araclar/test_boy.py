"""Boy kuralı: baş her harekette aynı boyda, pikseller bozulmadan."""
import json
import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).parent))
import boy  # noqa: E402
import mufredat  # noqa: E402

KEDI = ("hanim", "refik")


def paket(k):
    return mufredat.Paket(mufredat.KOK / "kediler" / k)


@pytest.mark.parametrize("k", KEDI)
def test_olcu_bilinen_orani_bulur(k):
    """Ölçünün kendisi sınanır: boyunu bildiğimiz karede doğru sayıyı vermeli."""
    p, o = paket(k), boy.Olcu(paket(k), boy.kart_oku(k))
    for klip, i in (("turn_right", 3), ("walk_right", 0)):
        v = p.klipler[klip]
        for s in (0.75, 0.9, 1.0, 1.15, 1.3):
            (b,), *_ = boy.klip_boyla([p.ham(klip, i)], [s], v["ground_y"])
            olc, hata = o.kare(b)
            assert abs(olc - s) <= 0.035 and hata <= boy.GUVEN, (klip, s, olc, hata)


@pytest.mark.parametrize("k", KEDI)
def test_bas_her_harekette_ayni_boyda(k):
    sapan, _, orta = boy.denetle(paket(k))
    assert not sapan, sapan
    # Sayı alınamayan klip sessizce geçmesin: temel hareketler mutlaka ölçülmüş olmalı.
    for klip in ("walk", "run", "stalk", "pounce", "stand", "lie", "yawn", "stretch"):
        for yon in ("right", "left"):
            assert f"{klip}_{yon}" in orta, f"{klip}_{yon} ölçülemedi"


def test_yanlis_boylu_klip_yakalanir():
    p = paket("hanim")
    v = p.klipler["walk_right"]
    n, w, h = v["frame_count"], v["frame_w"], v["frame_h"]
    kareler, w2, h2, g2 = boy.klip_boyla([p.ham("walk_right", i) for i in range(n)], [0.88] * n, v["ground_y"])
    p._s["walk_right"] = np.concatenate(kareler, axis=1)
    p.klipler["walk_right"] = {**v, "frame_w": w2, "frame_h": h2, "ground_y": g2}
    p.klipler = {a: p.klipler[a] for a in ("turn_right", "walk_right", "run_right")}
    kart = boy.kart_oku("hanim")
    kart["olculer"] = {"oturan": kart["olculer"]["oturan"]}
    assert [x[0] for x in boy.denetle(p, kart)[0]] == ["walk_right"]


def test_olculemeyen_klip_degisince_kapi_kirilir(tmp_path):
    """Sayı alınamayan klip sessizce geçmez: gözle onaylanan görüntüye kilitlidir."""
    b = mufredat.boy_denetle(paket("hanim"), boy.kart_oku("hanim"))
    x = next(q for q in b if q["klip"] == "eat_right" and q["kod"] == "boy-gozle")
    borc = json.loads((mufredat.KOK / "rehber/mufredat_borc.json").read_text(encoding="utf-8"))
    assert mufredat.anahtar(x) in borc
    p = paket("hanim")
    p.ham("eat_right", 0)
    p._s["eat_right"] = p._s["eat_right"].copy()
    p._s["eat_right"][:, :, :3] //= 2
    y = next(q for q in mufredat.boy_denetle(p, boy.kart_oku("hanim")) if q["klip"] == "eat_right")
    assert mufredat.anahtar(y) not in borc


@pytest.mark.parametrize("k", KEDI)
def test_hiz_boyla_ayni_oranda_buyur(k):
    """Adım büyüyünce hız da büyümeli, yoksa ayak kayar."""
    import paketle
    from PIL import Image
    p, kural = paket(k), paketle.meta_oku(k)["duzeltme"]
    for yon in ("right", "left"):
        v = p.klipler[f"walk_{yon}"]
        r = kural.get(f"walk_{yon}") or kural["walk"]
        img = Image.open(paketle.dosya_bul(k, f"yurume_{'sag' if yon == 'right' else 'sol'}_sheet")).convert("RGBA")
        fw = paketle.tuval(paketle.meta_oku(k), f"walk_{yon}", img.height)[0]
        if img.height == 80:
            img, fw = paketle.pad_96(img, fw), 96
        img, fw = paketle.duzelt(img, fw, r)
        ham = paketle.zemin_hizi(img, fw, img.height - 2, v["frame_ms"], yon)
        assert abs(v["ground_speed_px_s"] / ham - r["boy"]) < 0.01


@pytest.mark.parametrize("s", (0.78, 1.1, 1.33))
def test_boylama_yeni_renk_uretmez_zemini_korur(s):
    p = paket("refik")
    v = p.klipler["walk_right"]
    k = p.ham("walk_right", 0)
    (b,), w, h, g = boy.klip_boyla([k], [s], v["ground_y"])
    renk = lambda a: {tuple(x) for x in a[a[..., 3] > 0]}
    assert renk(b) <= renk(k), "ara renk doğdu"
    assert set(np.unique(b[..., 3])) <= {0, 255}
    alt = lambda a: np.where((a[..., 3] > 0).any(1))[0][-1]
    assert abs((alt(b) - g) - (alt(k) - v["ground_y"])) <= 1, "ayak zeminden koptu"
    yuk = lambda a: np.ptp(np.where((a[..., 3] > 0).any(1))[0]) + 1
    assert abs(yuk(b) / yuk(k) - s) < 0.03


def test_birebir_boylama_pikseli_degistirmez():
    p = paket("hanim")
    v = p.klipler["turn_right"]
    k = p.ham("turn_right", 3)
    (b,), w, h, g = boy.klip_boyla([k], [1], v["ground_y"])
    x = (w - v["frame_w"]) // 2
    y = g - v["ground_y"]
    assert np.array_equal(b[y:y + v["frame_h"], x:x + v["frame_w"]], np.where(k[..., 3:] > 30, k, 0))


def test_kesik_cizim_boylaninca_gizlenmez():
    """Kare büyüyünce kesik kuyruk kenardan uzaklaşır; bilgi pakette taşınmalı ve denetçi görmeli."""
    r = json.loads((mufredat.KOK / "kediler/hanim/paketler/temel/runtime.json").read_text(encoding="utf-8"))["clips"]
    assert r["run_right"]["kesik"]["sol"]
    b = mufredat.denetle(paket("hanim"), mufredat.mufredat_oku(), yalniz="run_right")
    assert any(x["klip"] == "run_right" and x["kod"] == "kesik-sol" for x in b)
