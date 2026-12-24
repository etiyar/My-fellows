"""Onayli sheet'leri kediler/<kedi>/paketler/temel/ altina paketler."""
import json
import shutil
import numpy as np
import sys
from pathlib import Path

from PIL import Image

import boy

KOK = Path(__file__).resolve().parents[2]
ONAYLI = KOK / "uretim" / "onayli"
KEDILER = KOK / "kediler"

# Genel varsayilan tuvaller (w, h). Bir hayvana ozel boyutlar onun <ad>.pet.json dosyasindaki
# "canvas" bolumunden gelir ve bunlarin uzerine yazar. Bir deger [[w,h],[w,h]] ise sheet'in
# yuksekligine uyan ilk secenek alinir.
VARSAYILAN_TUVAL = {
    "default": [96, 96],
    "pair": [96, 96],
    "shock": [112, 112],
    "lick": [96, 96],
    "tail": [96, 96],
    "ear": [96, 96],
    "swat": [96, 128],  # arka ayak ustunde boy uzar
    "reach": [96, 128],
    "stalk": [112, 96],
    "pounce": [112, 96],
    "roll": [112, 88],
    "lie": [112, 88],  # yatis ve uyku, yuvarlanmayla ayni tuval
    "sleepin": [112, 88],
    "sleep": [112, 88],
    "eat": [112, 96],
    "drink": [112, 96],
    "scratch": [96, 128],
    "held": [120, 136],
    "lift": [112, 120],
    "drop": [112, 112],
}
SINSI_HIZ = 35.0  # motordaki STALK_SPEED ile ayni
VARSAYILAN_KOSU = {"speed": 110.0, "frame_ms": 85}


def meta_oku(kedi):
    """uretim/onayli/<kedi>.pet.json: ad, profil, simge renkleri, kosu hizi, tuval boyutlari."""
    yol = ONAYLI / f"{kedi}.pet.json"
    return json.loads(yol.read_text(encoding="utf-8")) if yol.exists() else {}


def kediler():
    """Paketlenecek hayvanlar: .pet.json dosyasi olanlar ve onayli klasorde sheet'i olanlar."""
    adlar = {p.name[:-len(".pet.json")] for p in ONAYLI.glob("*.pet.json")}
    for p in ONAYLI.glob("*_sheet*.png"):
        adlar.add(p.name.split("_")[0].lower())
    return sorted(adlar)


# klip -> (dosya eki, kare ms, loop, facing)
KLIPLER = {
    "sit_breath": ("oturma_nefes_sheet", 1000, True, "none"),
    "sit_blink": ("oturma_goz_kirpma_sheet", 150, False, "none"),
    # Oturusu yana bakan karakterlerde (ejderha) sola bakan oturus: varsa motor kendiliginden kullanir.
    "sit_breath_left": ("oturma_nefes_sol_sheet", 1000, True, "left"),
    "sit_blink_left": ("oturma_goz_kirpma_sol_sheet", 150, False, "left"),
    "walk_right": ("yurume_sag_sheet", 110, True, "right"),
    "walk_left": ("yurume_sol_sheet", 110, True, "left"),
    # Kosma: 6 karelik dongu, govde yerinde; hiz motorda sabit (ayak kaymasi olculemez, havada kare var).
    "run_right": ("kosma_sag_sheet", 80, True, "right"),
    "run_left": ("kosma_sol_sheet", 80, True, "left"),
    # Pati vurma: yan oturuştan arka ayaklar üstüne kalkıp iki vuruş, yine yan oturuşa dönüş (tek sefer).
    "swat_right": ("pati_vurma_sag_sheet", 130, False, "right"),
    "swat_left": ("pati_vurma_sol_sheet", 130, False, "left"),
    # Tuy yakalama: yan oturustan arka ayaklar ustune kalkip havada pati, yine yan oturus.
    "reach_right": ("tuy_yakalama_sag_sheet", 120, False, "right"),
    "reach_left": ("tuy_yakalama_sol_sheet", 120, False, "left"),
    # Sinsi yaklasma: 8 karelik alcak yurume dongusu, govde yerinde; hiz motorda (yaklasik 35 px/sn).
    "stalk_right": ("sinsi_yuruyus_sag_sheet", 190, True, "right"),
    "stalk_left": ("sinsi_yuruyus_sol_sheet", 190, True, "left"),
    # Atlama: tek sefer, 8 kare, havada kare var (zemin cizgisi sabit); yatay ilerlemeyi motor ekler.
    "pounce_right": ("atlama_sag_sheet", 130, False, "right"),
    "pounce_left": ("atlama_sol_sheet", 130, False, "left"),
    # Yerdeki topa pati atma: yan oturuştan eğilip yere yakın kısa vuruş, tekrar yan oturuş (tek sefer).
    "ballhit_right": ("top_vurus_sag_sheet", 140, False, "right"),
    "ballhit_left": ("top_vurus_sol_sheet", 140, False, "left"),
    # Ejderha: yerde kanat cirpma, ates ufleme, havalanma, ucus, inis (motor destegi sonra).
    "flap_right": ("kanat_cirpma_sag_sheet", 100, True, "right"),
    "flap_left": ("kanat_cirpma_sol_sheet", 100, True, "left"),
    "breath_right": ("ates_ufleme_sag_sheet", 140, False, "right"),
    "breath_left": ("ates_ufleme_sol_sheet", 140, False, "left"),
    "takeoff_right": ("havalanma_sag_sheet", 130, False, "right"),
    "takeoff_left": ("havalanma_sol_sheet", 130, False, "left"),
    "fly_right": ("ucus_sag_sheet", 110, True, "right"),
    "fly_left": ("ucus_sol_sheet", 110, True, "left"),
    "land_right": ("inis_sag_sheet", 150, False, "right"),
    "land_left": ("inis_sol_sheet", 150, False, "left"),
    "stretch_right": ("gerinme_sag_sheet", 300, True, "right"),
    "stretch_left": ("gerinme_sol_sheet", 300, True, "left"),
    "yawn_right": ("esneme_sag_sheet", 300, True, "right"),
    "yawn_left": ("esneme_sol_sheet", 300, True, "left"),
    "roll_right": ("yuvarlanma_sag_sheet", 220, True, "right"),
    "roll_left": ("yuvarlanma_sol_sheet", 220, True, "left"),
    # Eslesli eylemler: iki kedi ayni anda birbirine donuk oynatir (motorda pair_<ad>_<yon>), 8 kare, tek sefer.
    "pair_greet_right": ("selam_sag_sheet", 220, False, "right"),
    "pair_greet_left": ("selam_sol_sheet", 220, False, "left"),
    # Kendi kendine bakim ve eslesli eylemler (motor: lick, tail, ear, pair_groom, pair_play). Tek sefer, 96x96.
    "shock_right": ("sok_sag_sheet", 80, False, "right"),
    "shock_left": ("sok_sol_sheet", 80, False, "left"),
    "lick_right": ("yalanma_sag_sheet", 170, False, "right"),
    "lick_left": ("yalanma_sol_sheet", 170, False, "left"),
    "tail_right": ("kuyruk_sag_sheet", 150, False, "right"),
    "tail_left": ("kuyruk_sol_sheet", 150, False, "left"),
    "ear_right": ("kulak_sag_sheet", 160, False, "right"),
    "ear_left": ("kulak_sol_sheet", 160, False, "left"),
    "pair_groom_right": ("birbirini_yalama_sag_sheet", 260, False, "right"),
    "pair_groom_left": ("birbirini_yalama_sol_sheet", 260, False, "left"),
    "pair_play_right": ("oyun_kavgasi_sag_sheet", 210, False, "right"),
    "pair_play_left": ("oyun_kavgasi_sol_sheet", 210, False, "left"),
    # Gecis (kopru) klipleri: 4 kare, tek sefer. Ters oynatma motorda yapilir.
    "turn_right": ("don_sag_sheet", 150, False, "right"),
    "turn_left": ("don_sol_sheet", 150, False, "left"),
    "stand_right": ("kalk_sag_sheet", 150, False, "right"),
    "stand_left": ("kalk_sol_sheet", 150, False, "left"),
    "lie_right": ("yat_sag_sheet", 150, False, "right"),
    "lie_left": ("yat_sol_sheet", 150, False, "left"),
    # Uyku: kivrilma gecisi (4 kare, ters oynatilir) ve nefes dongusu (2 kare).
    "sleepin_right": ("uyku_kivrik_kopru_sag_sheet", 200, False, "right"),
    "sleepin_left": ("uyku_kivrik_kopru_sol_sheet", 200, False, "left"),
    "sleep_right": ("uyku_kivrik_nefes_sag_sheet", 1200, True, "right"),
    "sleep_left": ("uyku_kivrik_nefes_sol_sheet", 1200, True, "left"),
    "sleepin_flop_right": ("uyku_flop_kopru_sag_sheet", 200, False, "right"),
    "sleepin_flop_left": ("uyku_flop_kopru_sol_sheet", 200, False, "left"),
    "sleep_flop_right": ("uyku_flop_nefes_sag_sheet", 1200, True, "right"),
    "sleep_flop_left": ("uyku_flop_nefes_sol_sheet", 1200, True, "left"),
    "sleepin_head_right": ("uyku_head_kopru_sag_sheet", 200, False, "right"),
    "sleepin_head_left": ("uyku_head_kopru_sol_sheet", 200, False, "left"),
    "sleep_head_right": ("uyku_head_nefes_sag_sheet", 1200, True, "right"),
    "sleep_head_left": ("uyku_head_nefes_sol_sheet", 1200, True, "left"),
    # Fareyle tasima: elde asili (0 duz, 1 ayaklar solda, 2 sagda, 3 goz kirpma; kareyi fizik secer), kaldirilma, dusus.
    "held_right": ("tutulma_sag_sheet", 1000, True, "right"),
    "held_left": ("tutulma_sol_sheet", 1000, True, "left"),
    "lift_right": ("kaldirma_sag_sheet", 200, False, "right"),
    "lift_left": ("kaldirma_sol_sheet", 200, False, "left"),
    "drop_right": ("dusus_sag_sheet", 200, False, "right"),
    "drop_left": ("dusus_sol_sheet", 200, False, "left"),
    # Kanatli inis (yalniz ejderha): yana suzulme, yere yakin frenleme, ayak uzatma.
    "glide_right": ("suzulme_sag_sheet", 200, False, "right"),
    "glide_left": ("suzulme_sol_sheet", 200, False, "left"),
    "brake_right": ("frenleme_sag_sheet", 200, False, "right"),
    "brake_left": ("frenleme_sol_sheet", 200, False, "left"),
    "touch_right": ("degme_sag_sheet", 200, False, "right"),
    "touch_left": ("degme_sol_sheet", 200, False, "left"),
    # Ates gecisi (ejderha). stream, blaze, smoke govdesiz efekttir.
    "dive_right": ("ates_dalis_sag_sheet", 270, False, "right"),
    "dive_left": ("ates_dalis_sol_sheet", 270, False, "left"),
    "strafe_right": ("ates_tarama_sag_sheet", 180, True, "right"),
    "strafe_left": ("ates_tarama_sol_sheet", 180, True, "left"),
    "stream_right": ("ates_akisi_sag_sheet", 90, True, "right"),
    "stream_left": ("ates_akisi_sol_sheet", 90, True, "left"),
    "blaze_right": ("alev_sag_sheet", 90, True, "right"),
    "blaze_left": ("alev_sol_sheet", 90, True, "left"),
    "smoke_right": ("duman_sag_sheet", 360, False, "right"),
    "smoke_left": ("duman_sol_sheet", 360, False, "left"),
    # Objeler: mama ve su kabi, tirmalama diregi.
    "eat_right": ("mama_yeme_sag_sheet", 220, True, "right"),
    "eat_left": ("mama_yeme_sol_sheet", 220, True, "left"),
    "drink_right": ("su_yeme_sag_sheet", 200, True, "right"),
    "drink_left": ("su_yeme_sol_sheet", 200, True, "left"),
    "scratch_right": ("tirmalama_sag_sheet", 140, True, "right"),
    "scratch_left": ("tirmalama_sol_sheet", 140, True, "left"),
}

# Kare basina sure (ms): hareket yavas girer ve cikar, ortasi hizli gecer. Yazilmayan klipte her kare esit surer.
# Kare sayisi tutmayan karakterde yok sayilir (o zaman <ad>.pet.json "duzeltme" > "sure" kullan).
SURELER = {
    "turn": [100, 180, 180, 90],
    "stand": [120, 180, 140, 100],
    "lie": [120, 180, 140, 160],
    "sit_blink": [60, 100, 90],
}

# Yalniz ejderha turunde beklenen kliplar; kedilerde eksik sayilmaz.
EJDERHA_ONEKLERI = ("flap_", "breath_", "takeoff_", "fly_", "land_", "glide_", "brake_", "touch_",
                    "dive_", "strafe_", "stream_", "blaze_", "smoke_")


def tuval(meta, klip, yukseklik):
    """Klibin kare boyutu (w, h). Once "<eylem>_<varyant>" (ornek sleep_head), sonra "<eylem>", sonra default."""
    tablo = {**VARSAYILAN_TUVAL, **meta.get("canvas", {})}
    parcalar = klip.split("_")
    adaylar = []
    if len(parcalar) > 2 and parcalar[1] in ("head", "flop"):
        adaylar.append(f"{parcalar[0]}_{parcalar[1]}")
    adaylar += [parcalar[0], "default"]
    for ad in adaylar:
        if ad in tablo:
            v = tablo[ad]
            if v and isinstance(v[0], list):
                v = next((o for o in v if o[1] == yukseklik), v[-1])
            return tuple(v)
    raise ValueError(klip)


def zemin_hizi(img, fw, ground_y, ms, facing):
    """Yuruyus sheet'inde basan ayaklarin zeminde kaymasindan govdenin gercek
    hizini (oyun pikseli/sn) tahmin eder. Ayak kayma payi yaklasik %20."""
    a = np.array(img.convert("RGBA"))[:, :, 3] > 0
    n = a.shape[1] // fw
    bant = [a[ground_y - 4:ground_y + 1, i * fw:(i + 1) * fw].sum(0).astype(float) for i in range(n)]
    aralik = range(-12, 1) if facing == "right" else range(0, 13)
    kaymalar = []
    for i in range(n):
        x, y = bant[i], bant[(i + 1) % n]
        en_iyi = max(aralik, key=lambda s: (np.roll(x, s) * y).sum())
        if en_iyi != 0:
            kaymalar.append(abs(en_iyi))
    if not kaymalar:
        return None
    return round(float(np.mean(kaymalar)) * 1000.0 / ms, 1)


def dosya_bul(kedi, ek):
    adaylar = sorted(ONAYLI.glob(f"{kedi}_{ek.replace('_sheet', '')}_sheet*.png"))
    return adaylar[-1] if adaylar else None


def pad_96(img, frame_w):
    """frame_w x 80 kareleri 96x96'ya ortalayip alta hizalayarak tasir."""
    n = img.width // frame_w
    out = Image.new("RGBA", (96 * n, 96), (0, 0, 0, 0))
    for i in range(n):
        kare = img.crop((i * frame_w, 0, (i + 1) * frame_w, img.height))
        out.paste(kare, (i * 96 + (96 - frame_w) // 2, 96 - img.height))
    return out


def duzelt(img, fw, kural):
    """Onayli cizime dokunmadan paketleme sirasinda duzeltme. <ad>.pet.json icindeki "duzeltme" bolumunden:
      "sira": [1, 2, 3, 3, 2, 1]  kare sirasi (1'den baslar; kare atlanabilir ya da tekrar edebilir)
      "kaydir": -10  ya da kare basina [0, 0, -15]  yatay kaydirma (sira uygulandiktan sonra)
      "sure": [100, 180, 180, 90]  kare basina ms (sira uygulandiktan sonraki karelere)
      "boy": 1.1 ya da kare basina [1, 1, 1.1, 1.1]  boylama (sira ve kaydirmadan sonra; boylandir() uygular)
    Kaydirma cizimi kesecekse kare iki yandan esit genisletilir. (goruntu, yeni kare genisligi) doner."""
    bilinmeyen = set(kural) - {"sira", "kaydir", "sure", "boy"}
    kare_sayisi = img.width // fw
    if bilinmeyen or not all(1 <= i <= kare_sayisi for i in kural.get("sira", [])):
        raise SystemExit(f"duzeltme: gecersiz kural {kural} ({kare_sayisi} kare; bilinen alanlar: sira, kaydir, sure, boy)")
    a = np.array(img)
    kareler = [a[:, i * fw:(i + 1) * fw] for i in range(img.width // fw)]
    if "sira" in kural:
        kareler = [kareler[i - 1] for i in kural["sira"]]
    kay = kural.get("kaydir", 0)
    kay = kay if isinstance(kay, list) else [kay] * len(kareler)
    if len(kay) != len(kareler):
        raise SystemExit(f"duzeltme: {len(kareler)} kare var, {len(kay)} kaydirma verildi")
    pay = 0
    for k, d in zip(kareler, kay):
        xs = np.where((k[..., 3] > 0).any(0))[0]
        if d and len(xs):
            pay = max(pay, -(xs[0] + d), xs[-1] + d - (fw - 1))
    pay = (int(pay) + 7) // 8 * 8
    yeni = fw + 2 * pay
    out = np.zeros((a.shape[0], yeni * len(kareler), 4), np.uint8)
    for i, (k, d) in enumerate(zip(kareler, kay)):
        genis = np.zeros((a.shape[0], yeni + 2 * abs(d), 4), np.uint8)
        x = abs(d) + pay + d
        genis[:, x:x + fw] = k
        out[:, i * yeni:(i + 1) * yeni] = genis[:, abs(d):abs(d) + yeni]
    return Image.fromarray(out), yeni


def kesikler(img, fw, esik=4):
    """Cizimi kare kenarinda kesilmis kareler. Boylama kareyi buyutunce kesik yer kenardan uzaklasir ve
    denetci goremez; bu yuzden boylamadan ONCE bulunup runtime.json'a yazilir (motor bu alani okumaz)."""
    a = np.array(img)[..., 3] > 30
    k = [a[:, i * fw:(i + 1) * fw] for i in range(img.width // fw)]
    o = {ad: [i + 1 for i, x in enumerate(k) if x[sut].sum() >= esik]
         for ad, sut in (("sol", np.s_[:, 0]), ("sag", np.s_[:, -1]), ("ust", np.s_[0]))}
    return {ad: v for ad, v in o.items() if v}


def boylandir(img, fw, ground_y, oran):
    """(goruntu, kare genisligi, kare yuksekligi, ground_y, ortalama oran). Bas her klipte ayni boyda olsun diye."""
    a = np.array(img)
    kareler = [a[:, i * fw:(i + 1) * fw] for i in range(img.width // fw)]
    oranlar = oran if isinstance(oran, list) else [oran] * len(kareler)
    if len(oranlar) != len(kareler) or not all(0.6 <= s <= 1.6 for s in oranlar):
        raise SystemExit(f"duzeltme boy: {oran}; {len(kareler)} kare var, her oran 0.6 ile 1.6 arasinda olmali")
    k, w, h, g = boy.klip_boyla(kareler, oranlar, ground_y)
    return Image.fromarray(np.concatenate(k, axis=1)), w, h, g, sum(oranlar) / len(oranlar)


def paketle(kedi, rapor, klip_silinsin=False):
    meta = meta_oku(kedi)
    kosu = {**VARSAYILAN_KOSU, **meta.get("run", {})}
    son = KEDILER / kedi / "paketler" / "temel"
    # Once yan klasore yazilir, bitince yerine tasinir: yarida kalan bir calistirma eski paketi bozmaz.
    hedef = son.with_name("temel.yeni")
    if hedef.exists():
        shutil.rmtree(hedef)
    (hedef / "sheets").mkdir(parents=True)
    clips = {}
    tanimsiz = {k for k in meta.get("duzeltme", {}) if k not in KLIPLER and f"{k}_right" not in KLIPLER}
    if tanimsiz:
        raise SystemExit(f"{kedi}.pet.json duzeltme: boyle klip yok: {', '.join(sorted(tanimsiz))}")
    for klip, (ek, ms, loop, facing) in KLIPLER.items():
        src = dosya_bul(kedi, ek)
        if src is None and klip in ("sit_breath_left", "sit_blink_left"):
            continue
        if src is None:
            if klip.startswith(EJDERHA_ONEKLERI):
                if meta.get("tur") == "ejderha":
                    rapor.append(f"{kedi}/{klip}: henuz uretilmedi ({ek})")
            elif klip.startswith(("run_", "swat_", "reach_", "stalk_", "pounce_", "ballhit_", "pair_", "lick_", "tail_", "ear_", "shock_", "eat_", "drink_", "scratch_", "held_", "lift_", "drop_")):
                rapor.append(f"{kedi}/{klip}: henuz uretilmedi ({ek})")
            elif not klip.startswith(("sleepin_", "sleep_")) or "_flop_" not in klip and "_head_" not in klip:
                rapor.append(f"{kedi}/{klip}: EKSIK ({ek})")
            continue
        img = Image.open(src).convert("RGBA")
        fw, fh = tuval(meta, klip, img.height)
        if img.height != fh:
            raise SystemExit(f"{src.name}: yukseklik {img.height}, beklenen {fh}")
        if img.width % fw:
            raise SystemExit(f"{src.name}: genislik {img.width} % {fw} != 0")
        n = img.width // fw
        notu = ""
        if meta.get("pad_walk_80_to_96") and klip.startswith("walk") and fh == 80:
            img = pad_96(img, fw)
            fw, fh = 96, 96
            notu = " (80->96 padded)"
        if klip.startswith("run_"):
            ms = kosu["frame_ms"]
        duzeltme = meta.get("duzeltme", {})
        kural = duzeltme.get(klip) or duzeltme.get(klip.rsplit("_", 1)[0])
        if kural:
            img, fw = duzelt(img, fw, kural)
            n = img.width // fw
            notu += " (duzeltme)"
        zemin, buyume, kesik, yuruyus = fh - 2, 1.0, {}, None
        if kural and "boy" in kural:
            kesik = kesikler(img, fw)
            if klip.startswith("walk"):  # hız boylamadan ÖNCE ölçülür: yeniden örneklenen ayak ölçüyü yanıltıyor
                yuruyus = zemin_hizi(img, fw, zemin, ms, facing)
            img, fw, fh, zemin, buyume = boylandir(img, fw, zemin, kural["boy"])
        ad = f"{klip}.png"
        img.save(hedef / "sheets" / ad)
        clips[klip] = {
            "sheet": f"sheets/{ad}", "frame_w": fw, "frame_h": fh,
            "frame_count": n, "ground_y": zemin,
            "frame_ms": ms, "loop": loop, "facing": facing,
        }
        if kesik:
            clips[klip]["kesik"] = kesik
        sure = SURELER.get(klip.rsplit("_", 1)[0], SURELER.get(klip))
        if kural and "sure" in kural:
            sure = kural["sure"]
            if len(sure) != n or not all(1 <= s <= 60000 for s in sure):
                raise SystemExit(f"{klip}: sure {sure}, kare sayisi {n}")
        if sure and len(sure) == n:
            clips[klip]["frame_durations"] = list(sure)
        if klip.startswith("run_"):
            clips[klip]["ground_speed_px_s"] = round(float(kosu["speed"]) * buyume, 1)  # buyuyen adim, buyuyen hiz
        if klip.startswith("stalk_") and buyume != 1.0:
            clips[klip]["ground_speed_px_s"] = round(SINSI_HIZ * buyume, 1)
        if klip.startswith("walk"):
            hiz = round(yuruyus * buyume, 1) if yuruyus else zemin_hizi(img, fw, zemin, ms, facing)
            if hiz:
                clips[klip]["ground_speed_px_s"] = hiz
        print(f"{kedi} {klip}: {fw}x{fh} x{n}{notu}")
    # "Yukari bakma" tek karesi: tuy yakalama klibinin ilk karesi.
    for yon in ("right", "left"):
        reach = clips.get(f"reach_{yon}")
        if reach:
            ilk = Image.open(hedef / reach["sheet"]).crop((0, 0, reach["frame_w"], reach["frame_h"]))
            ilk.save(hedef / "sheets" / f"gaze_{yon}.png")
            clips[f"gaze_{yon}"] = {**reach, "sheet": f"sheets/gaze_{yon}.png", "frame_count": 1, "frame_ms": 550}
    (hedef / "runtime.json").write_text(
        json.dumps({"clips": clips}, indent=2, ensure_ascii=False), encoding="utf-8")
    bilgi = {"name": meta.get("name", kedi.capitalize())}
    for alan in ("profile", "icon", "baslangicta_kapali", "koklama"):
        if alan in meta:
            bilgi[alan] = meta[alan]
    if meta.get("asymmetric"):
        import dogrula  # ayni klasorde
        kc = {a: dogrula.kareleri_oku(hedef / k["sheet"], k["frame_w"], k["frame_count"]) for a, k in clips.items()}
        for _, ad, _, msg in dogrula.asimetri_bulgulari(clips, kc):
            rapor.append(f"{kedi}/{ad}: ASIMETRI: {msg}")
    # Emniyet: bos paket yazilmaz, var olan bir klip sessizce silinmez.
    eski = set()
    if (son / "runtime.json").exists():
        eski = set(json.loads((son / "runtime.json").read_text(encoding="utf-8"))["clips"])
    kayip = sorted(eski - set(clips))
    if not clips or (kayip and not klip_silinsin):
        shutil.rmtree(hedef)
        neden = f"su klipler silinecekti: {', '.join(kayip)}. Bilerek siliyorsan --klip-silinsin" if clips else "hic klip yok"
        rapor.append(f"{kedi}: PAKETLENMEDI, eski paket duruyor ({neden})")
        return False
    if son.exists():
        shutil.rmtree(son)
    hedef.rename(son)
    (KEDILER / kedi / "kedi.json").write_text(
        json.dumps(bilgi, ensure_ascii=False), encoding="utf-8")
    return True


def main(argv=()):
    """Arguman yoksa hepsi; ad verilirse yalniz o karakterler: paketle.py hanim refik [--klip-silinsin]"""
    argv = list(argv)
    silinsin = "--klip-silinsin" in argv
    adlar = [a for a in argv if not a.startswith("--")] or kediler()
    rapor = []
    tamam = [paketle(kedi, rapor, silinsin) for kedi in adlar]
    for r in rapor:
        print(r)
    return 0 if all(tamam) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
