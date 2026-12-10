"""Onayli sheet'leri kediler/<kedi>/paketler/temel/ altina paketler."""
import json
import shutil
import numpy as np
import sys
from pathlib import Path

from PIL import Image

KOK = Path(__file__).resolve().parents[2]
ONAYLI = KOK / "uretim" / "onayli"
KEDILER = KOK / "kediler"
ISIMLER = {"hanim": "Hanım", "refik": "Refik"}
GROUND = {(96, 128): 126, (96, 96): 94, (80, 80): 78, (104, 80): 78, (112, 88): 86, (112, 80): 78, (112, 96): 94}

RUN_HIZ = {"refik": 120.0, "hanim": 95.0}
RUN_MS = {"refik": 80, "hanim": 90}  # Hanim biraz daha yavas kosar

# klip -> (dosya eki, kare ms, loop, facing)
KLIPLER = {
    "sit_breath": ("oturma_nefes_sheet", 500, True, "none"),
    "sit_blink": ("oturma_goz_kirpma_sheet", 150, False, "none"),
    "walk_right": ("yurume_sag_sheet", 110, True, "right"),
    "walk_left": ("yurume_sol_sheet", 110, True, "left"),
    # Kosma: 6 karelik dongu, govde yerinde; hiz motorda sabit (ayak kaymasi olculemez, havada kare var).
    "run_right": ("kosma_sag_sheet", 80, True, "right"),
    "run_left": ("kosma_sol_sheet", 80, True, "left"),
    # Pati vurma: yan oturuştan arka ayaklar üstüne kalkıp iki vuruş, yine yan oturuşa dönüş (tek sefer).
    "swat_right": ("pati_vurma_sag_sheet", 130, False, "right"),
    "swat_left": ("pati_vurma_sol_sheet", 130, False, "left"),
    # Sinsi yaklasma: 8 karelik alcak yurume dongusu, govde yerinde; hiz motorda (yaklasik 35 px/sn).
    "stalk_right": ("sinsi_yuruyus_sag_sheet", 190, True, "right"),
    "stalk_left": ("sinsi_yuruyus_sol_sheet", 190, True, "left"),
    # Atlama: tek sefer, 8 kare, havada kare var (zemin cizgisi sabit); yatay ilerlemeyi motor ekler.
    "pounce_right": ("atlama_sag_sheet", 130, False, "right"),
    "pounce_left": ("atlama_sol_sheet", 130, False, "left"),
    # Yerdeki topa pati atma: yan oturuştan eğilip yere yakın kısa vuruş, tekrar yan oturuş (tek sefer).
    "ballhit_right": ("top_vurus_sag_sheet", 140, False, "right"),
    "ballhit_left": ("top_vurus_sol_sheet", 140, False, "left"),
    "stretch_right": ("gerinme_sag_sheet", 300, True, "right"),
    "stretch_left": ("gerinme_sol_sheet", 300, True, "left"),
    "yawn_right": ("esneme_sag_sheet", 300, True, "right"),
    "yawn_left": ("esneme_sol_sheet", 300, True, "left"),
    "roll_right": ("yuvarlanma_sag_sheet", 220, True, "right"),
    "roll_left": ("yuvarlanma_sol_sheet", 220, True, "left"),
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
}

# (kedi, eylem) -> tuval (w, h). Yurume icin Hanim 80 yuksekse 96x96'ya tasinir.
def tuval(kedi, klip, yukseklik):
    eylem = klip.split("_")[0]
    if eylem == "swat":
        return (96, 128)  # arka ayak ustunde boy uzar
    if eylem in ("stalk", "pounce"):
        return (112, 96)
    if kedi == "hanim" and eylem in ("run", "ballhit"):
        return (112, 96)  # uzanma karesi 96 pikselden genis
    if kedi == "hanim" and eylem in ("sleepin", "sleep") and "_head_" in klip:
        return (112, 96)  # bas kalkik poz yatistan hem genis hem yuksek
    if kedi == "hanim" and eylem in ("sleepin", "sleep") and "_flop_" in klip:
        return (112, 80)  # yan yatis kivrik uykudan genis
    if eylem in ("lie", "sleepin", "sleep"):
        eylem = "roll"  # yatis ve uyku, yuvarlanmayla ayni tuval
    if kedi == "hanim":
        if eylem == "sit" or eylem == "yawn" or eylem == "turn":
            return (80, 80)
        if eylem == "stand":
            return (96, 96)
        if eylem == "walk":
            return (80, 80) if yukseklik == 80 else (96, 96)
        if eylem == "stretch":
            return (96, 96)
        if eylem == "roll":
            return (104, 80)
    else:
        if eylem == "roll":
            return (112, 88)
        return (96, 96)
    raise ValueError((kedi, klip))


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


def paketle(kedi, rapor):
    hedef = KEDILER / kedi / "paketler" / "temel"
    if hedef.exists():
        shutil.rmtree(hedef)
    (hedef / "sheets").mkdir(parents=True)
    clips = {}
    for klip, (ek, ms, loop, facing) in KLIPLER.items():
        src = dosya_bul(kedi, ek)
        if src is None:
            if klip.startswith(("run_", "swat_", "stalk_", "pounce_", "ballhit_")):
                rapor.append(f"{kedi}/{klip}: henuz uretilmedi ({ek})")
            elif not klip.startswith(("sleepin_", "sleep_")) or "_flop_" not in klip and "_head_" not in klip:
                rapor.append(f"{kedi}/{klip}: EKSIK ({ek})")
            continue
        img = Image.open(src).convert("RGBA")
        fw, fh = tuval(kedi, klip, img.height)
        if img.height != fh:
            raise SystemExit(f"{src.name}: yukseklik {img.height}, beklenen {fh}")
        if img.width % fw:
            raise SystemExit(f"{src.name}: genislik {img.width} % {fw} != 0")
        n = img.width // fw
        notu = ""
        if kedi == "hanim" and klip.startswith("walk") and fh == 80:
            img = pad_96(img, fw)
            fw, fh = 96, 96
            notu = " (80->96 padded)"
        if klip.startswith("run_"):
            ms = RUN_MS[kedi]
        ad = f"{klip}.png"
        img.save(hedef / "sheets" / ad)
        clips[klip] = {
            "sheet": f"sheets/{ad}", "frame_w": fw, "frame_h": fh,
            "frame_count": n, "ground_y": GROUND[(fw, fh)],
            "frame_ms": ms, "loop": loop, "facing": facing,
        }
        if klip.startswith("run_"):
            clips[klip]["ground_speed_px_s"] = RUN_HIZ[kedi]
        if klip.startswith("walk"):
            hiz = zemin_hizi(img, fw, GROUND[(fw, fh)], ms, facing)
            if hiz:
                clips[klip]["ground_speed_px_s"] = hiz
        print(f"{kedi} {klip}: {fw}x{fh} x{n}{notu}")
    (hedef / "runtime.json").write_text(
        json.dumps({"clips": clips}, indent=2, ensure_ascii=False), encoding="utf-8")
    (KEDILER / kedi / "kedi.json").write_text(
        json.dumps({"name": ISIMLER[kedi]}, ensure_ascii=False), encoding="utf-8")


def main():
    rapor = []
    for kedi in ISIMLER:
        paketle(kedi, rapor)
    for r in rapor:
        print(r)
    return 0


if __name__ == "__main__":
    sys.exit(main())
