import json
import sys
from pathlib import Path

import pytest
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
import paketle  # noqa: E402

KEDILER = tuple(paketle.kediler())


def test_zemin_hizi_synthetic():
    # 3 piksel/kare sola kayan 1 piksellik ayak, 100 ms kare: 30 piksel/sn
    fw, n, g = 15, 5, 14
    img = Image.new("RGBA", (fw * n, 16), (0, 0, 0, 0))
    for i in range(n):
        img.putpixel((i * fw + (12 - 3 * i) % fw, g), (255, 255, 255, 255))
    assert paketle.zemin_hizi(img, fw, g, 100, "right") == 30.0


GERCEK = paketle.KEDILER  # depodaki paketler: testler burayi YALNIZ okur


@pytest.fixture(scope="module", autouse=True)
def uret(tmp_path_factory):
    """Paketler gecici klasore uretilir. Eskiden gercek kediler/ klasorune yaziyor ve 12 klip siliyordu."""
    paketle.KEDILER = tmp_path_factory.mktemp("kediler")
    assert paketle.main() == 0
    yield
    paketle.KEDILER = GERCEK


@pytest.mark.parametrize("kedi", ("hanim", "refik"))
def test_depodaki_paket_kaynaktan_aynen_uretilir(kedi):
    """Elle yamalanmis ya da eski kalmis paket burada yakalanir."""
    p, yeni = runtime(kedi)
    q = GERCEK / kedi / "paketler" / "temel"
    eski = json.loads((q / "runtime.json").read_text(encoding="utf-8"))["clips"]
    assert eski == yeni
    for ad, c in yeni.items():
        a, b = (Image.open(k / c["sheet"]).convert("RGBA") for k in (p, q))
        assert a.size == b.size and a.tobytes() == b.tobytes(), ad


def test_paketle_var_olan_klibi_sessizce_silmez(tmp_path, monkeypatch):
    onayli, hedef = tmp_path / "onayli", tmp_path / "kediler"
    onayli.mkdir()
    monkeypatch.setattr(paketle, "ONAYLI", onayli)
    monkeypatch.setattr(paketle, "KEDILER", hedef)
    sahte_sheet(onayli / "pamuk_oturma_nefes_sheet.png", 192, 96)
    sahte_sheet(onayli / "pamuk_yurume_sag_sheet.png", 768, 96)
    assert paketle.main(["pamuk"]) == 0
    (onayli / "pamuk_yurume_sag_sheet.png").unlink()
    assert paketle.main(["pamuk"]) == 1
    rt = hedef / "pamuk/paketler/temel/runtime.json"
    assert "walk_right" in json.loads(rt.read_text(encoding="utf-8"))["clips"]
    assert paketle.main(["pamuk", "--klip-silinsin"]) == 0
    assert "walk_right" not in json.loads(rt.read_text(encoding="utf-8"))["clips"]


def test_paketle_bos_karakter_yazmaz(tmp_path, monkeypatch):
    monkeypatch.setattr(paketle, "ONAYLI", tmp_path)
    monkeypatch.setattr(paketle, "KEDILER", tmp_path / "kediler")
    (tmp_path / "pamuk.pet.json").write_text('{"name": "Pamuk"}', encoding="utf-8")
    assert paketle.main() == 1
    assert not (tmp_path / "kediler/pamuk/paketler/temel").exists()


def test_duzelt_kaydirir_siralar_ve_kesmez():
    img = Image.new("RGBA", (32, 4), (0, 0, 0, 0))
    img.putpixel((1, 0), (9, 9, 9, 255))  # kare 1, x=1
    img.putpixel((16 + 8, 0), (7, 7, 7, 255))  # kare 2, x=8
    out, fw = paketle.duzelt(img, 16, {"sira": [2, 1, 2], "kaydir": -3})
    assert out.width == fw * 3 and fw == 32  # 1-3 < 0: kare genisledi, cizim kesilmedi
    orta = lambda i: [x - fw // 2 for x in range(fw) if out.getpixel((i * fw + x, 0))[3]]
    assert [orta(i) for i in range(3)] == [[-3], [-10], [-3]]  # 8-8-3, 1-8-3, 8-8-3


def runtime(kedi):
    p = paketle.KEDILER / kedi / "paketler" / "temel"
    return p, json.loads((p / "runtime.json").read_text(encoding="utf-8"))["clips"]


@pytest.mark.parametrize("kedi", KEDILER)
def test_frame_count_matches_width(kedi):
    p, clips = runtime(kedi)
    for ad, c in clips.items():
        w, h = Image.open(p / c["sheet"]).size
        assert w % c["frame_w"] == 0, ad
        assert (max(c["order"]) + 1 if "order" in c else c["frame_count"]) == w // c["frame_w"], ad
        assert h == c["frame_h"], ad


@pytest.mark.parametrize("kedi", KEDILER)
def test_all_clips_present(kedi):
    _, clips = runtime(kedi)
    clips = {k: v for k, v in clips.items() if "scene" not in v and k.rsplit("_", 1)[0] != "rim"}
    if not clips:
        pytest.skip(f"{kedi} bu calisma klasorunde paketlenmemis")
    ejderha = paketle.meta_oku(kedi).get("tur") == "ejderha"
    # Ejderha klipleri yalniz ejderha turunde beklenir; yoksa eksik sayilmaz.
    beklenen = {k for k in paketle.KLIPLER if not k.startswith(paketle.EJDERHA_ONEKLERI)}
    # Newer clips that a cat can live without: climbing to the post, the two low feather hits, and landing art (cats land with the pounce).
    beklenen = {k for k in beklenen if not k.startswith(("scratchin_", "landing_", "bat_", "pin_"))}
    beklenen -= {"sit_breath_left", "sit_blink_left"}  # yalniz oturusu yana bakan karakterlerde
    assert beklenen <= set(clips)
    # gaze_*: reach klibinin ilk karesinden turetilir.
    assert set(clips) <= set(paketle.KLIPLER) | {"gaze_left", "gaze_right"}
    if not ejderha:
        assert not any(k.startswith(paketle.EJDERHA_ONEKLERI) for k in clips)


def sahte_sheet(yol, w, h):
    Image.new("RGBA", (w, h), (200, 100, 50, 255)).save(yol)


def test_unknown_pet_is_packaged_with_generic_defaults(tmp_path, monkeypatch):
    onayli, kediler = tmp_path / "onayli", tmp_path / "kediler"
    onayli.mkdir()
    monkeypatch.setattr(paketle, "ONAYLI", onayli)
    monkeypatch.setattr(paketle, "KEDILER", kediler)
    sahte_sheet(onayli / "pamuk_oturma_nefes_sheet.png", 192, 96)  # 2 kare 96x96
    sahte_sheet(onayli / "pamuk_yurume_sag_sheet.png", 768, 96)  # 8 kare
    sahte_sheet(onayli / "pamuk_pati_vurma_sag_sheet.png", 768, 128)  # swat: 96x128 varsayilan
    assert paketle.kediler() == ["pamuk"]
    rapor = []
    paketle.paketle("pamuk", rapor)
    hedef = kediler / "pamuk" / "paketler" / "temel"
    clips = json.loads((hedef / "runtime.json").read_text(encoding="utf-8"))["clips"]
    assert set(clips) == {"sit_breath", "walk_right", "swat_right"}
    assert (clips["sit_breath"]["frame_w"], clips["sit_breath"]["frame_h"]) == (96, 96)
    assert clips["sit_breath"]["ground_y"] == 94
    assert clips["swat_right"]["ground_y"] == 126
    assert clips["walk_right"]["frame_count"] == 8
    bilgi = json.loads((kediler / "pamuk" / "kedi.json").read_text(encoding="utf-8"))
    assert bilgi == {"name": "Pamuk"}
    assert any("not drawn yet" in r for r in rapor)  # missing clips are reported, not an error


def test_pet_json_overrides_canvas_run_speed_and_info(tmp_path, monkeypatch):
    onayli, kediler = tmp_path / "onayli", tmp_path / "kediler"
    onayli.mkdir()
    monkeypatch.setattr(paketle, "ONAYLI", onayli)
    monkeypatch.setattr(paketle, "KEDILER", kediler)
    (onayli / "tavsan.pet.json").write_text(json.dumps({
        "name": "Tavşan", "profile": "tembel",
        "icon": {"body": [1, 2, 3], "mark": [4, 5, 6], "marks": [[1, 1]]},
        "run": {"speed": 150.0, "frame_ms": 60},
        "canvas": {"sit": [64, 64], "run": [[80, 80], [96, 96]]},
    }), encoding="utf-8")
    sahte_sheet(onayli / "tavsan_oturma_nefes_sheet.png", 128, 64)  # sit -> 64x64, 2 kare
    sahte_sheet(onayli / "tavsan_kosma_sag_sheet.png", 480, 96)  # run -> 96 yuksek secenek, 96 genis, 5 kare
    paketle.paketle("tavsan", [])
    hedef = kediler / "tavsan" / "paketler" / "temel"
    clips = json.loads((hedef / "runtime.json").read_text(encoding="utf-8"))["clips"]
    assert (clips["sit_breath"]["frame_w"], clips["sit_breath"]["frame_h"]) == (64, 64)
    assert clips["run_right"]["frame_h"] == 96 and clips["run_right"]["frame_w"] == 96
    assert clips["run_right"]["frame_ms"] == 60
    assert clips["run_right"]["ground_speed_px_s"] == 150.0
    bilgi = json.loads((kediler / "tavsan" / "kedi.json").read_text(encoding="utf-8"))
    assert bilgi["name"] == "Tavşan" and bilgi["profile"] == "tembel"
    assert bilgi["icon"]["marks"] == [[1, 1]]


def test_sheet_cikar_extracts_pixel_frames_and_places_them_on_the_ground(tmp_path, monkeypatch):
    import numpy as np
    import sheet_cikar

    monkeypatch.setattr(sheet_cikar, "ONAYLI", tmp_path / "onayli")
    monkeypatch.setattr(sheet_cikar, "TASLAK", tmp_path / "taslak")
    # 3 kare, her biri 12x10 "piksel", buyutme 7: macenta zemin ustunde kirmizi dikdortgen, ikincisi 3 piksel havada
    P, n, fw, fh = 7, 3, 20, 16
    sayfa = np.zeros((fh * P, fw * P * n, 3), np.uint8)
    sayfa[:] = (255, 0, 255)
    rng = np.random.default_rng(1)
    for i, kal in enumerate((0, 3, 0)):
        for y in range(10):
            for x in range(12):
                renk = (180 + int(rng.integers(0, 3)) * 20, 60 + (x * 11) % 120, 40 + (y * 17) % 120)
                x0, y0 = (i * fw + 4 + x) * P, (4 + y - kal) * P
                sayfa[y0:y0 + P, x0:x0 + P] = renk
    yol = tmp_path / "sayfa.png"
    Image.fromarray(sayfa).save(yol)
    kareler, altlar, periyot = sheet_cikar.kareleri_cikar(str(yol), n, 5, 9)
    assert abs(periyot - P) < 0.1
    assert all(k.shape[:2] == (10, 12) for k in kareler)
    cv = sheet_cikar.tuvale_oturt(kareler, altlar, 32, 24, havada=True)
    alt = [int(np.where(c[..., 3] > 0)[0].max()) for c in cv]
    assert alt[0] == alt[2] == 22 and alt[1] == 19  # zemin = H-2; ortadaki kare 3 piksel havada
    zeminde = sheet_cikar.tuvale_oturt(kareler, altlar, 32, 24, havada=False)
    assert all(int(np.where(c[..., 3] > 0)[0].max()) == 22 for c in zeminde)
    cikti = sheet_cikar.yaz(zeminde, "deneme", "yurume", 100)
    assert Image.open(cikti[0]).size == (32 * 3, 24) and Image.open(cikti[1]).size == (32 * 3, 24)
    tek = sheet_cikar.yaz(zeminde, "deneme", "oturma_nefes", 100, tek_yon=True)
    assert tek[0].name == "deneme_oturma_nefes_sheet.png" and Image.open(tek[0]).size == (32 * 3, 24)


def test_dogrula_flags_partial_alpha_edge_contact_islands_and_hard_loops():
    import numpy as np
    import dogrula

    def kare(x0=8, y1=30, al=255, ada=False, kenar=False):
        k = np.zeros((32, 32, 4), np.uint8)
        k[10:y1 + 1, x0:x0 + 8] = (200, 100, 50, al)
        if ada:
            k[2, 28] = (200, 100, 50, 255)
        if kenar:
            k[10:16, 0] = (200, 100, 50, 255)
        return k

    klip = {"ground_y": 30, "loop": True}
    temiz = [kare(), kare(), kare()]
    assert dogrula.klip_denetle("walk_right", klip, temiz) == []
    sev = {(s, c) for s, c, _ in dogrula.klip_denetle("walk_right", klip, [kare(al=128), kare(), kare()])}
    assert ("ERROR", "saydamlik") in sev
    sev = {(s, c) for s, c, _ in dogrula.klip_denetle("walk_right", klip, [kare(kenar=True), kare(), kare()])}
    assert ("WARN", "kenar") in sev
    sev = {(s, c) for s, c, _ in dogrula.klip_denetle("walk_right", klip, [kare(ada=True), kare(), kare()])}
    assert ("WARN", "adacik") in sev
    sert = [kare(x0=2), kare(x0=3), kare(x0=4), kare(x0=5)]  # her adim kucuk, son->ilk 3 piksellik ziplama
    sev = {(s, c) for s, c, _ in dogrula.klip_denetle("walk_right", klip, sert)}
    assert ("WARN", "dongu") in sev


def test_asymmetric_pet_gets_a_warning_for_mirrored_left_clips(tmp_path):
    import numpy as np
    import dogrula

    sag = [np.zeros((8, 8, 4), np.uint8) for _ in range(2)]
    sag[0][2:5, 1:3] = (9, 9, 9, 255)
    sol = [k[:, ::-1].copy() for k in sag]
    assert dogrula.ayna_mi(sag, sol)
    sol[0][6, 6] = (1, 1, 1, 255)  # elle duzeltilmis sol kare artik ayna degil
    assert not dogrula.ayna_mi(sag, sol)
    rt = {"walk_right": {}, "walk_left": {}}
    assert dogrula.asimetri_bulgulari(rt, {"walk_right": sag, "walk_left": [k[:, ::-1].copy() for k in sag]})[0][2] == "asimetri"
