"""Packs the approved sheets into kediler/<character>/paketler/temel/."""
import json
import shutil
import numpy as np
import sys
from pathlib import Path

from PIL import Image

import boy
import scene_pack

KOK = Path(__file__).resolve().parents[2]
ONAYLI = KOK / "uretim" / "onayli"
KEDILER = KOK / "kediler"

# Default canvas sizes (w, h). Sizes for one character come from the "canvas" part of its
# <name>.pet.json and replace these. If a value is [[w,h],[w,h]], the first choice that matches
# the height of the sheet is used.
VARSAYILAN_TUVAL = {
    "default": [96, 96],
    "pair": [96, 96],
    "shock": [112, 112],
    "lick": [96, 96],
    "tail": [96, 96],
    "ear": [96, 96],
    "swat": [96, 128],  # it gets taller on its hind legs
    "reach": [96, 128],
    "stalk": [112, 96],
    "pounce": [112, 96],
    "roll": [112, 88],
    "lie": [112, 88],  # lying and sleeping, same canvas as rolling
    "sleepin": [112, 88],
    "sleep": [112, 88],
    "eat": [112, 96],
    "drink": [112, 96],
    "scratch": [96, 128],
    "held": [120, 136],
    "lift": [112, 120],
    "drop": [112, 112],
}
SINSI_HIZ = 35.0  # same as STALK_SPEED in the app
VARSAYILAN_KOSU = {"speed": 110.0, "frame_ms": 85}


def meta_oku(kedi):
    """uretim/onayli/<character>.pet.json: name, temperament, icon colours, run speed, canvas sizes."""
    yol = ONAYLI / f"{kedi}.pet.json"
    return json.loads(yol.read_text(encoding="utf-8")) if yol.exists() else {}


def kediler():
    """Characters to pack: those with a .pet.json file and those with a sheet in the approved folder."""
    adlar = {p.name[:-len(".pet.json")] for p in ONAYLI.glob("*.pet.json")}
    for p in ONAYLI.glob("*_sheet*.png"):
        adlar.add(p.name.split("_")[0].lower())
    return sorted(adlar)


# clip -> (file name part, ms per frame, loop, facing)
KLIPLER = {
    "sit_breath": ("oturma_nefes_sheet", 1000, True, "none"),
    "sit_blink": ("oturma_goz_kirpma_sheet", 150, False, "none"),
    # For characters that sit facing sideways (dragon), sitting facing left: the app uses it on its own if present.
    "sit_breath_left": ("oturma_nefes_sol_sheet", 1000, True, "left"),
    "sit_blink_left": ("oturma_goz_kirpma_sol_sheet", 150, False, "left"),
    "walk_right": ("yurume_sag_sheet", 110, True, "right"),
    "walk_left": ("yurume_sol_sheet", 110, True, "left"),
    # Run: 6 frame loop, body stays in place; the speed is fixed in the app (foot sliding cannot be measured, some frames are in the air).
    "run_right": ("kosma_sag_sheet", 80, True, "right"),
    "run_left": ("kosma_sol_sheet", 80, True, "left"),
    # Paw swat: from a side sit, up on the hind legs for two swats, back to the side sit (plays once).
    "swat_right": ("pati_vurma_sag_sheet", 130, False, "right"),
    "swat_left": ("pati_vurma_sol_sheet", 130, False, "left"),
    # Feather catch: from a side sit, up on the hind legs with a paw in the air, then the side sit again.
    "reach_right": ("tuy_yakalama_sag_sheet", 120, False, "right"),
    "reach_left": ("tuy_yakalama_sol_sheet", 120, False, "left"),
    # Feather at head height, sitting, and feather near the floor, pinned with both paws (prop_page.py feather).
    "bat_right": ("tuye_vurma_sag_sheet", 120, False, "right"),
    "bat_left": ("tuye_vurma_sol_sheet", 120, False, "left"),
    "pin_right": ("tuyu_tutma_sag_sheet", 120, False, "right"),
    "pin_left": ("tuyu_tutma_sol_sheet", 120, False, "left"),
    # Sneaking: 8 frame low walk loop, body stays in place; the speed is in the app (about 35 px/s).
    "stalk_right": ("sinsi_yuruyus_sag_sheet", 190, True, "right"),
    "stalk_left": ("sinsi_yuruyus_sol_sheet", 190, True, "left"),
    # Pounce: plays once, 8 frames, some in the air (the ground line is fixed); the app adds the forward movement.
    "pounce_right": ("atlama_sag_sheet", 130, False, "right"),
    "pounce_left": ("atlama_sol_sheet", 130, False, "left"),
    # Paw at a ball on the floor: lean from a side sit, one short low hit, back to the side sit (plays once).
    "ballhit_right": ("top_vurus_sag_sheet", 140, False, "right"),
    "ballhit_left": ("top_vurus_sol_sheet", 140, False, "left"),
    # Dragon: wing flap on the ground, fire breath, takeoff, flight, landing (app support later).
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
    # Pair actions: two cats play them at once, facing each other (pair_<name>_<direction> in the app), 8 frames, once.
    "pair_greet_right": ("selam_sag_sheet", 220, False, "right"),
    "pair_greet_left": ("selam_sol_sheet", 220, False, "left"),
    # Self care and pair actions (app: lick, tail, ear, pair_groom, pair_play). Plays once, 96x96.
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
    # Transition (bridge) clips: 4 frames, play once. The app plays them backwards when needed.
    "turn_right": ("don_sag_sheet", 150, False, "right"),
    "turn_left": ("don_sol_sheet", 150, False, "left"),
    "stand_right": ("kalk_sag_sheet", 150, False, "right"),
    "stand_left": ("kalk_sol_sheet", 150, False, "left"),
    "lie_right": ("yat_sag_sheet", 150, False, "right"),
    "lie_left": ("yat_sol_sheet", 150, False, "left"),
    # Sleep: curling up (4 frames, also played backwards) and the breathing loop (2 frames).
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
    # Carried by the mouse: hanging (0 straight, 1 legs left, 2 legs right, 3 blink; physics picks the frame), lifted, falling.
    "held_right": ("tutulma_sag_sheet", 1000, True, "right"),
    "held_left": ("tutulma_sol_sheet", 1000, True, "left"),
    "lift_right": ("kaldirma_sag_sheet", 200, False, "right"),
    "lift_left": ("kaldirma_sol_sheet", 200, False, "left"),
    "drop_right": ("dusus_sag_sheet", 200, False, "right"),
    "drop_left": ("dusus_sol_sheet", 200, False, "left"),
    # Landing on four feet after a fall: contact, crouch, rising.
    "landing_right": ("konma_sag_sheet", 140, False, "right"),
    "landing_left": ("konma_sol_sheet", 140, False, "left"),
    # Winged landing (dragon only): side glide, braking near the ground, reaching with the feet.
    "glide_right": ("suzulme_sag_sheet", 200, False, "right"),
    "glide_left": ("suzulme_sol_sheet", 200, False, "left"),
    "brake_right": ("frenleme_sag_sheet", 200, False, "right"),
    "brake_left": ("frenleme_sol_sheet", 200, False, "left"),
    "touch_right": ("degme_sag_sheet", 200, False, "right"),
    "touch_left": ("degme_sol_sheet", 200, False, "left"),
    # Fire pass (dragon). stream, blaze and smoke are effects without a body.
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
    # Objects: food and water bowl, scratching post.
    "eat_right": ("mama_yeme_sag_sheet", 220, True, "right"),
    "eat_left": ("mama_yeme_sol_sheet", 220, True, "left"),
    "drink_right": ("su_yeme_sag_sheet", 200, True, "right"),
    "drink_left": ("su_yeme_sol_sheet", 200, True, "left"),
    # Climbing up to the post (also played backwards). Drawn with the post by prop_page.py.
    "scratchin_right": ("direge_kalkma_sag_sheet", 150, False, "right"),
    "scratchin_left": ("direge_kalkma_sol_sheet", 150, False, "left"),
    "scratch_right": ("tirmalama_sag_sheet", 140, True, "right"),
    "scratch_left": ("tirmalama_sol_sheet", 140, True, "left"),
}

# Time per frame (ms): a movement starts and ends slowly and is fast in the middle. Clips not listed give every frame the same time.
# Ignored if the frame count differs (then use "duzeltme" > "sure" in <name>.pet.json).
SURELER = {
    "turn": [100, 180, 180, 90],
    "stand": [120, 180, 140, 100],
    "lie": [120, 180, 140, 160],
    "sit_blink": [60, 100, 90],
}

# Clips expected only for dragons; cats are not missing them.
EJDERHA_ONEKLERI = ("flap_", "breath_", "takeoff_", "fly_", "land_", "glide_", "brake_", "touch_",
                    "dive_", "strafe_", "stream_", "blaze_", "smoke_")


def tuval(meta, klip, yukseklik):
    """Frame size (w, h) of a clip. First "<action>_<variant>" (for example sleep_head), then "<action>", then default."""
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
    """Estimates the real body speed (game pixels per second) from how the standing feet slide
    in a walk sheet. Foot sliding is about 20% off."""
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
    """Moves frame_w x 80 frames into 96x96, centred and aligned to the bottom."""
    n = img.width // frame_w
    out = Image.new("RGBA", (96 * n, 96), (0, 0, 0, 0))
    for i in range(n):
        kare = img.crop((i * frame_w, 0, (i + 1) * frame_w, img.height))
        out.paste(kare, (i * 96 + (96 - frame_w) // 2, 96 - img.height))
    return out


def duzelt(img, fw, kural):
    """Corrections made while packing, without touching the approved drawing. From "duzeltme" in <name>.pet.json:
      "sira": [1, 2, 3, 3, 2, 1]  frame order (starts at 1; frames can be skipped or repeated)
      "kaydir": -10  or per frame [0, 0, -15]  move left or right (after the order)
      "sure": [100, 180, 180, 90]  ms per frame (for the frames after the order)
      "boy": 1.1 or per frame [1, 1, 1.1, 1.1]  resize (after order and move; boylandir() does it)
    If a move would cut the drawing, the frame gets wider on both sides. Returns (image, new frame width)."""
    bilinmeyen = set(kural) - {"sira", "kaydir", "sure", "boy"}
    kare_sayisi = img.width // fw
    if bilinmeyen or not all(1 <= i <= kare_sayisi for i in kural.get("sira", [])):
        raise SystemExit(f"duzeltme: this rule is not valid: {kural}. Use only sira, kaydir, sure, boy. This sheet has frames 1 to {kare_sayisi}.")
    a = np.array(img)
    kareler = [a[:, i * fw:(i + 1) * fw] for i in range(img.width // fw)]
    if "sira" in kural:
        kareler = [kareler[i - 1] for i in kural["sira"]]
    kay = kural.get("kaydir", 0)
    kay = kay if isinstance(kay, list) else [kay] * len(kareler)
    if len(kay) != len(kareler):
        raise SystemExit(f"duzeltme: there are {len(kareler)} frames but {len(kay)} shifts. Give one shift per frame in \"kaydir\".")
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
    """Frames whose drawing is cut at the frame edge. Resizing moves the cut away from the edge and the checker
    cannot see it, so it is found BEFORE resizing and written to runtime.json (the app ignores this field)."""
    a = np.array(img)[..., 3] > 30
    k = [a[:, i * fw:(i + 1) * fw] for i in range(img.width // fw)]
    o = {ad: [i + 1 for i, x in enumerate(k) if x[sut].sum() >= esik]
         for ad, sut in (("sol", np.s_[:, 0]), ("sag", np.s_[:, -1]), ("ust", np.s_[0]))}
    return {ad: v for ad, v in o.items() if v}


def boylandir(img, fw, ground_y, oran):
    """(image, frame width, frame height, ground_y, mean factor). Keeps the head the same size in every clip."""
    a = np.array(img)
    kareler = [a[:, i * fw:(i + 1) * fw] for i in range(img.width // fw)]
    oranlar = oran if isinstance(oran, list) else [oran] * len(kareler)
    if len(oranlar) != len(kareler) or not all(0.6 <= s <= 1.6 for s in oranlar):
        raise SystemExit(f"duzeltme boy is {oran}. Give one factor or {len(kareler)} factors, each between 0.6 and 1.6.")
    k, w, h, g = boy.klip_boyla(kareler, oranlar, ground_y)
    return Image.fromarray(np.concatenate(k, axis=1)), w, h, g, sum(oranlar) / len(oranlar)


def paketle(kedi, rapor, klip_silinsin=False):
    meta = meta_oku(kedi)
    kosu = {**VARSAYILAN_KOSU, **meta.get("run", {})}
    son = KEDILER / kedi / "paketler" / "temel"
    # Write to a side folder first and move it into place at the end: a run that stops halfway does not break the old pack.
    hedef = son.with_name("temel.yeni")
    if hedef.exists():
        shutil.rmtree(hedef)
    (hedef / "sheets").mkdir(parents=True)
    clips = {}
    tanimsiz = {k for k in meta.get("duzeltme", {}) if k not in KLIPLER and f"{k}_right" not in KLIPLER}
    if tanimsiz:
        raise SystemExit(f"{kedi}.pet.json: \"duzeltme\" names clips that do not exist: {', '.join(sorted(tanimsiz))}. Fix the names.")
    for klip, (ek, ms, loop, facing) in KLIPLER.items():
        src = dosya_bul(kedi, ek)
        if src is None and klip in ("sit_breath_left", "sit_blink_left"):
            continue
        if src is None:
            if klip.startswith(EJDERHA_ONEKLERI):
                if meta.get("tur") == "ejderha":
                    rapor.append(f"{kedi}/{klip}: not drawn yet ({ek})")
            elif klip.startswith(("run_", "swat_", "reach_", "bat_", "pin_", "stalk_", "pounce_", "ballhit_", "pair_", "lick_", "tail_", "ear_", "shock_", "eat_", "drink_", "scratch_", "scratchin_", "held_", "lift_", "drop_", "landing_")):
                rapor.append(f"{kedi}/{klip}: not drawn yet ({ek})")
            elif not klip.startswith(("sleepin_", "sleep_")) or "_flop_" not in klip and "_head_" not in klip:
                rapor.append(f"{kedi}/{klip}: not drawn yet ({ek})")
            continue
        img = Image.open(src).convert("RGBA")
        fw, fh = tuval(meta, klip, img.height)
        if img.height != fh:
            raise SystemExit(f"{src.name}: the height is {img.height} but it must be {fh}. Cut the sheet again with the right size.")
        if img.width % fw:
            raise SystemExit(f"{src.name}: the width {img.width} is not a multiple of the frame width {fw}. Cut the sheet again.")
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
            notu += " (corrected)"
        zemin, buyume, kesik, yuruyus = fh - 2, 1.0, {}, None
        if kural and "boy" in kural:
            kesik = kesikler(img, fw)
            if klip.startswith("walk"):  # speed is measured BEFORE resizing: resampled feet mislead the measurement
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
                raise SystemExit(f"{klip}: \"sure\" is {sure}. Give {n} times, one per frame, each from 1 to 60000 ms.")
        if sure and len(sure) == n:
            clips[klip]["frame_durations"] = list(sure)
        contact = meta.get("contact", {}).get(klip.rsplit("_", 1)[0])
        if contact:
            clips[klip]["contact_px"] = contact
        if klip.startswith("run_"):
            clips[klip]["ground_speed_px_s"] = round(float(kosu["speed"]) * buyume, 1)  # a longer step gives a higher speed
        if klip.startswith("stalk_") and buyume != 1.0:
            clips[klip]["ground_speed_px_s"] = round(SINSI_HIZ * buyume, 1)
        if klip.startswith("walk"):
            hiz = round(yuruyus * buyume, 1) if yuruyus else zemin_hizi(img, fw, zemin, ms, facing)
            if hiz:
                clips[klip]["ground_speed_px_s"] = hiz
        print(f"{kedi} {klip}: {fw}x{fh} x{n}{notu}")
    # The single "look up" frame: the first frame of the feather catch clip.
    for yon in ("right", "left"):
        reach = clips.get(f"reach_{yon}")
        if reach:
            ilk = Image.open(hedef / reach["sheet"]).crop((0, 0, reach["frame_w"], reach["frame_h"]))
            ilk.save(hedef / "sheets" / f"gaze_{yon}.png")
            clips[f"gaze_{yon}"] = {**reach, "sheet": f"sheets/gaze_{yon}.png", "frame_count": 1, "frame_ms": 550}
    if clips:
        scene_pack.add(kedi, hedef, clips)
    (hedef / "runtime.json").write_text(
        json.dumps({"clips": clips}, indent=2, ensure_ascii=False), encoding="utf-8")
    bilgi = {"name": meta.get("name", kedi.capitalize())}
    for alan in ("profile", "icon", "baslangicta_kapali", "size", "koklama"):
        if alan in meta:
            bilgi[alan] = meta[alan]
    # What was measured or decided for the finished pet stays: the place of the hat and the card.
    old = KEDILER / kedi / "kedi.json"
    if old.exists():
        bilgi.update({k: v for k, v in json.loads(old.read_text(encoding="utf-8")).items() if k in ("hat", "card")})
    if meta.get("asymmetric"):
        import dogrula  # same folder
        kc = {a: dogrula.kareleri_oku(hedef / k["sheet"], k["frame_w"], k["frame_count"]) for a, k in clips.items()}
        for _, ad, _, msg in dogrula.asimetri_bulgulari(clips, kc):
            rapor.append(f"{kedi}/{ad}: ASYMMETRY: {msg}")
    # Safety: never write an empty pack and never drop an existing clip without saying so.
    eski = set()
    if (son / "runtime.json").exists():
        eski = set(json.loads((son / "runtime.json").read_text(encoding="utf-8"))["clips"])
    kayip = sorted(eski - set(clips))
    if not clips or (kayip and not klip_silinsin):
        shutil.rmtree(hedef)
        neden = f"these clips would be deleted: {', '.join(kayip)}. If you mean it, run paketle.py with --klip-silinsin" if clips else "there are no clips; add the sheets first"
        rapor.append(f"{kedi}: NOT PACKED, the old pack is unchanged ({neden})")
        return False
    if son.exists():
        shutil.rmtree(son)
    hedef.rename(son)
    (KEDILER / kedi / "kedi.json").write_text(
        json.dumps(bilgi, ensure_ascii=False), encoding="utf-8")
    return True


def main(argv=()):
    """With no name, packs everyone. With names, only those: paketle.py hanim refik [--klip-silinsin]"""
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
