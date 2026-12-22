"""Denetçinin denetimi: bilinen iyi klibe KASITLI hata konur, araç yakalamak zorundadır.
Araç bir hatayı kaçırırsa ya da temiz klipte uydurma bulgu verirse bu testler kırılır."""
import json
import shutil
import sys
from pathlib import Path

import numpy as np
import pytest
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
import mufredat  # noqa: E402
import paketle  # noqa: E402
import sheet_cikar  # noqa: E402

M = mufredat.mufredat_oku()
KEDILER = mufredat.KOK / "kediler"


@pytest.fixture
def kopya(tmp_path):
    shutil.copytree(KEDILER / "refik", tmp_path / "refik")
    return tmp_path / "refik"


def kodlar(klasor, klip):
    return {x["kod"] for x in mufredat.denetle(mufredat.Paket(klasor), M, yalniz=klip) if x["klip"] == klip}


def boz(klasor, klip, islem):
    """islem(kareler) -> kareler; sheet ve kare sayısı yeniden yazılır."""
    dip = klasor / "paketler/temel"
    rt = json.loads((dip / "runtime.json").read_text(encoding="utf-8"))
    v = rt["clips"][klip]
    a = np.array(Image.open(dip / v["sheet"]).convert("RGBA"))
    k = [a[:, i * v["frame_w"]:(i + 1) * v["frame_w"]].copy() for i in range(v["frame_count"])]
    k = islem(k)
    v["frame_count"] = len(k)
    Image.fromarray(np.concatenate(k, 1)).save(dip / v["sheet"])
    (dip / "runtime.json").write_text(json.dumps(rt), encoding="utf-8")


# ballhit_right: Refik'te temiz olduğu bilinen klip (yan oturmada başlar ve biter)
def test_temiz_klipte_bulgu_yok(kopya):
    assert kodlar(kopya, "ballhit_right") == set()


def test_kayma_yakalanir(kopya):
    boz(kopya, "ballhit_right", lambda k: [np.roll(f, 5, 1) for f in k])
    assert {"kayma-bas", "kayma-son"} <= kodlar(kopya, "ballhit_right")


@pytest.mark.parametrize("s", (0.85, 1.15))
def test_olcek_farki_yakalanir(kopya, s):
    def olcek(k):
        cikti = []
        for f in k:
            h, w = f.shape[:2]
            yy = np.round((np.arange(h) - (h - 2)) / s + h - 2).astype(int)
            xx = np.round((np.arange(w) - w / 2) / s + w / 2).astype(int)
            g = f[np.clip(yy, 0, h - 1)][:, np.clip(xx, 0, w - 1)].copy()
            g[yy < 0] = 0
            g[:, (xx < 0) | (xx >= w)] = 0
            cikti.append(g)
        return cikti
    boz(kopya, "ballhit_right", olcek)
    assert "olcek-bas" in kodlar(kopya, "ballhit_right")


def test_govde_sicramasi_yakalanir(kopya):
    boz(kopya, "yawn_right", lambda k: [np.roll(f, 12, 1) if i == 3 else f for i, f in enumerate(k)])
    assert {"sicrama-3", "sicrama-4"} <= kodlar(kopya, "yawn_right")


def test_yanlis_poz_yakalanir(kopya):
    dip = kopya / "paketler/temel/sheets"
    lie = np.array(Image.open(dip / "roll_right.png").convert("RGBA"))[:, 112 * 6:112 * 7]

    def degis(k):
        f = np.zeros_like(k[0])
        f[6:94] = lie[:88, 8:104]
        return [f] + k[1:]
    boz(kopya, "ballhit_right", degis)
    assert "poz-bas" in kodlar(kopya, "ballhit_right")


def test_kesik_cizim_yakalanir(kopya):
    def kes(k):
        k[2][40:60, 0] = (10, 10, 10, 255)
        return k
    boz(kopya, "ballhit_right", kes)
    assert "kesik-sol" in kodlar(kopya, "ballhit_right")


def test_eksik_klip_ve_kopru_yakalanir(kopya):
    rt = kopya / "paketler/temel/runtime.json"
    d = json.loads(rt.read_text(encoding="utf-8"))
    for y in ("left", "right"):
        d["clips"].pop(f"lie_{y}")
    rt.write_text(json.dumps(d), encoding="utf-8")
    b = {(x["klip"], x["kod"]) for x in mufredat.denetle(mufredat.Paket(kopya), M)}
    assert ("lie", "klip-yok") in b and ("yatma", "kopru-yok") in b and ("uyku_kivrik", "kopru-yok") in b


def test_borc_kapisi_yeni_bulguda_kirilir_duzelende_de_haber_verir(kopya, tmp_path):
    borc = tmp_path / "borc.json"
    arg = ["denetle", "refik", "--kok", str(tmp_path), "--borc", str(borc)]
    assert mufredat.main(arg + ["--borc-yaz"]) == 0
    assert mufredat.main(arg) == 0
    boz(kopya, "ballhit_right", lambda k: [np.roll(f, 5, 1) for f in k])
    assert mufredat.main(arg) == 1  # yeni kusur
    borc.write_text(json.dumps(json.loads(borc.read_text()) + ["refik/hayali/kayma-bas"]))
    shutil.copytree(KEDILER / "refik", tmp_path / "refik", dirs_exist_ok=True)
    assert mufredat.main(arg) == 1  # kapanan kusur listede bırakılamaz


def test_mufredat_ile_paketleyici_ayni_klipleri_bilir():
    """İki liste birbirinden koparsa klip sessizce kaybolur (yeme, içme, tırmalama böyle silinmişti)."""
    muf = {a: k for t in M["turler"].values() for k in t["klipler"] for a in mufredat.adlar(k)}
    assert set(muf) - {"gaze_right", "gaze_left"} == set(paketle.KLIPLER)
    for a, (ek, ms, _, _) in paketle.KLIPLER.items():
        assert ek.replace("_sheet", "").replace("_sag", "").replace("_sol", "") == muf[a]["dosya"], a
        if not a.startswith("run_"):  # koşu süresi karaktere özeldir
            assert ms == muf[a]["ms"], a


def test_mufredat_pozlari_tanimli_ve_klip_adlari_tekil():
    for t in M["turler"].values():
        assert len({k["ad"] for k in t["klipler"]}) == len(t["klipler"])
        for k in t["klipler"]:
            assert {k["bas"], k["son"]} <= set(M["pozlar"]) and str(k["ders"]) in M["dersler"]


def test_kesim_araci_kanat_ucu_yuzunden_govdeyi_kaydirmaz():
    """Ejderya uçuş hatası: 2. karede en alttaki parça yandaki kanat ucu."""
    rng = np.random.default_rng(3)
    govde = np.dstack([rng.integers(0, 255, (20, 24, 3), np.uint8), np.full((20, 24), 255, np.uint8)])

    def kare(kanat):
        g = np.zeros((30, 60, 4), np.uint8)
        g[4:24, 18:42] = govde
        g[(24 if kanat else 20):(30 if kanat else 24), (0 if kanat else 28):(4 if kanat else 32)] = (1, 1, 1, 255)
        return g if kanat else g[:24]
    ks = [kare(False), kare(True), kare(False)]
    eski = sheet_cikar.tuvale_oturt(ks, [24, 30, 24], 128, 64, havada=True)
    yeni, kay = sheet_cikar.govdeye_hizala(eski)
    assert abs(kay[1]) > 15

    def govde_x(f):  # gövdenin renkli sütunları
        return int(np.where((f[..., :3].astype(int).sum(2) > 30).any(0))[0].min())
    assert govde_x(eski[1]) != govde_x(eski[0]) and len({govde_x(f) for f in yeni}) == 1


def test_ana_sayfa_butun_kareleri_ayni_pikselle_tasir(tmp_path):
    p = mufredat.Paket(KEDILER / "refik")
    mufredat.sayfa(p, M, tmp_path / "s")
    at = json.loads((tmp_path / "s.json").read_text(encoding="utf-8"))
    s = np.array(Image.open(tmp_path / "s.png"))
    W, H = at["hucre"]
    assert set(at["klipler"]) == set(p.klipler)
    for ad, k in at["klipler"].items():
        for i in range(k["kare"]):
            h = s[k["satir"] * H:(k["satir"] + 1) * H, i * W:(i + 1) * W]
            assert (h[..., 3] > 0).sum() == (p.ham(ad, i)[..., 3] > 0).sum()


def test_bos_kare_yakalanir(kopya):
    boz(kopya, "yawn_right", lambda k: [np.zeros_like(f) if i == 3 else f for i, f in enumerate(k)])
    assert "bos-kare" in kodlar(kopya, "yawn_right")


def test_yedi_piksel_sicrama_yakalanir(kopya):
    boz(kopya, "yawn_right", lambda k: [np.roll(f, 7, 1) if i == 3 else f for i, f in enumerate(k)])
    assert "sicrama-3" in kodlar(kopya, "yawn_right")


def test_dikey_kayma_olcek_sanilmaz(kopya):
    boz(kopya, "ballhit_right", lambda k: [np.roll(f, -8, 0) for f in k])
    b = kodlar(kopya, "ballhit_right")
    assert "dikey-bas" in b and not any(x.startswith("olcek") for x in b)


def test_nefes_ve_olu_kare_yakalanir(kopya):
    rt = kopya / "paketler/temel/runtime.json"
    d = json.loads(rt.read_text(encoding="utf-8"))
    d["clips"]["sleep_right"]["frame_ms"] = 200
    rt.write_text(json.dumps(d), encoding="utf-8")
    assert "nefes-hizi" in kodlar(kopya, "sleep_right")
    boz(kopya, "stalk_right", lambda k: [k[0], k[0]] + k[2:])
    assert "olu-kare-1" in kodlar(kopya, "stalk_right")


def test_tek_yonlu_klip_yakalanir(kopya):
    rt = kopya / "paketler/temel/runtime.json"
    d = json.loads(rt.read_text(encoding="utf-8"))
    d["clips"].pop("walk_left")
    rt.write_text(json.dumps(d), encoding="utf-8")
    assert "yon-yok" in kodlar(kopya, "walk_left")


def test_kor_goz_aynasi_ve_gozle_bulunan_kusur_yakalanir(tmp_path):
    shutil.copytree(KEDILER / "hanim", tmp_path / "hanim")
    sag = np.array(Image.open(tmp_path / "hanim/paketler/temel/sheets/stalk_right.png").convert("RGBA"))
    boz(tmp_path / "hanim", "stalk_left", lambda k: [sag[:, i * (sag.shape[1] // 8):(i + 1) * (sag.shape[1] // 8)][:, ::-1] for i in range(8)])
    assert "ayna" in kodlar(tmp_path / "hanim", "stalk_left")
    assert "gozle" in kodlar(tmp_path / "hanim", "pounce_right")


def test_yana_bakan_tek_oturus_yakalanir(tmp_path):
    d = tmp_path / "ejder"
    shutil.copytree(KEDILER / "refik", d)
    k = json.loads((d / "kedi.json").read_text(encoding="utf-8"))
    (d / "kedi.json").write_text(json.dumps({**k, "tur": "ejderha"}), encoding="utf-8")
    b = {x["kod"] for x in mufredat.denetle(mufredat.Paket(d), M)}
    assert "yonlu-oturma" in b


def test_borctaki_klip_kotulesirse_kapi_kirilir(kopya, tmp_path):
    """Son denetçinin bulduğu açık: borçlu klip aynalanınca alarm çalmıyordu."""
    borc = tmp_path / "b.json"
    arg = ["denetle", "refik", "--kok", str(tmp_path), "--borc", str(borc)]
    mufredat.main(arg + ["--borc-yaz"])
    boz(kopya, "tail_left", lambda k: [f[:, ::-1] for f in k])
    assert mufredat.main(arg) == 1


def test_borc_yazmak_oteki_karakteri_silmez(kopya, tmp_path):
    borc = tmp_path / "b.json"
    borc.write_text('["hanim/x/y/KOD@1"]')
    mufredat.main(["denetle", "refik", "--kok", str(tmp_path), "--borc", str(borc), "--borc-yaz"])
    assert "hanim/x/y/KOD@1" in json.loads(borc.read_text())


def test_govde_hizasi_yalniz_gidis_ve_havadaki_kliplerde():
    import karakter_ekle
    g = karakter_ekle.govde_hizasi_gerekir
    assert g("ucus", "ejderha") and g("inis", "ejderha") and g("yurume", "dort_ayak")
    assert not g("pati_vurma", "dort_ayak") and not g("don", "dort_ayak")


@pytest.mark.parametrize("kural", ({"kayma": 3}, {"sira": [0, 1]}, {"sira": [9]}))
def test_gecersiz_duzeltme_reddedilir(kural):
    with pytest.raises(SystemExit):
        paketle.duzelt(Image.new("RGBA", (32, 4)), 16, kural)
