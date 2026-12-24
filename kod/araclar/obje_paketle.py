#!/usr/bin/env python3
"""uretim/objeler/obje_*.png (obje_kes.py ciktisi) -> kedi-core/data/objeler/ (oyun icine gomulen obje sayfalari + objeler.json).

Tum kareler ayni tuval boyutundadir; tuvalin alt orta noktasi objenin zemine bastigi nokta.
Boyut (`olcek`): objenin mantiksal pikselinin karakter pikseline orani (Gemini ciktisi karakterden buyuk cizildi).
`front_y`: bu satirdan asagisi karakterin UZERINE cizilir (kutunun on duvari, yatagin on kenari).
"""
import json
from pathlib import Path
from PIL import Image

K = Path(__file__).resolve().parents[1]
SRC = K / "uretim" / "objeler"
OUT = K / "kedi-core" / "data" / "objeler"
OUT.mkdir(parents=True, exist_ok=True)


def yukle(ad):
    return Image.open(SRC / f"obje_{ad}.png").convert("RGBA")


def sayfa(kareler, hiza="alt"):
    w = max(k.width for k in kareler)
    h = max(k.height for k in kareler)
    s = Image.new("RGBA", (w * len(kareler), h), (0, 0, 0, 0))
    for i, k in enumerate(kareler):
        x = i * w + (w - k.width) // 2
        y = h - k.height if hiza == "alt" else (h - k.height) // 2
        s.alpha_composite(k, (x, y))
    return s, w, h


NESNELER = [
    # id, etiket, rol, kareler, kare_ms, olcek, front_y, hiza
    ("yatak", "Yatak", "bed", ["yatak"], 1000, 1.0, 20, "alt"),
    ("kutu", "Karton kutu", "box", ["kutu"], 1000, 1.0, 14, "alt"),
    ("mama", "Mama kabı", "food", ["mama_dolu", "mama_bos"], 1000, 0.6, None, "alt"),
    ("su", "Su kabı", "water", ["su_dolu", "su_bos"], 1000, 0.6, None, "alt"),
    ("direk", "Tırmalama direği", "scratch", ["direk"], 1000, 1.0, None, "alt"),
    ("gunes", "Güneş lekesi", "sun", ["gunes"], 1000, 1.0, None, "alt"),
    ("kelebek", "Kelebek", "butterfly", ["kelebek1", "kelebek2", "kelebek3", "kelebek4"], 140, 0.8, None, "orta"),
    ("yumak", "Yumak (top)", "ball", ["yumak"], 1000, 0.36, None, "alt"),
]

# How high the pet stands inside the object (game pixels above the ground).
SEAT = {"yatak": 17, "kutu": 21}

liste = []
for id_, etiket, rol, kareler, ms, olcek, front_y, hiza in NESNELER:
    s, w, h = sayfa([yukle(k) for k in kareler], hiza)
    s.save(OUT / f"{id_}.png")
    liste.append({"id": id_, "label": etiket, "role": rol, "sheet": f"{id_}.png", "frame_w": w, "frame_h": h,
                  "frame_count": len(kareler), "frame_ms": ms, "scale": olcek, "front_y": front_y, **({"seat": SEAT[id_]} if id_ in SEAT else {})})
    print(id_, w, h, len(kareler))
json.dump({"objects": liste}, open(OUT / "objeler.json", "w"), indent=2, ensure_ascii=False)
