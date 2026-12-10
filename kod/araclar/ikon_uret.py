"""Uygulama ikonunu (kedi-win/ikon/ikon.ico) 16x16 piksel tasarimdan uretir.

  python ikon_uret.py

16x16'lik tek bir piksel tasarim, 16/32/48/64/128/256 boyutlarina tam sayi katiyla buyutulur
(her boyutta keskin pikseller). Ayni klasore ikon.rc ve bir onizleme PNG'si de yazilir.
"""
from pathlib import Path

from PIL import Image

HEDEF = Path(__file__).resolve().parents[1] / "kedi-win" / "ikon"

# . saydam, T zemin, D zemin golgesi, C yuz, I kontur, P kulak ici, K goz, N burun, W bigik
TASARIM = [
    "..TTTTTTTTTTTT..",
    ".TTTTTTTTTTTTTT.",
    "TTITTTTTTTTTTITT",
    "TTIIITTTTTTIIITT",
    "TTIPPIIIIIIPPITT",
    "TTIPCCCCCCCCPITT",
    "TTICCCCCCCCCCITT",
    "TTICCKCCCCKCCITT",
    "TTICCKCCCCKCCITT",
    "TTICCCCNNCCCCITT",
    "TTIWCCCCCCCCWITT",
    "TTTICCCCCCCCITTT",
    "TTTTIIICCIIITTTT",
    "TTTTTTTIITTTTTTT",
    ".DDDDDDDDDDDDDD.",
    "..DDDDDDDDDDDD..",
]
PALET = {
    "T": (214, 112, 74, 255),
    "D": (150, 66, 40, 255),
    "C": (252, 246, 232, 255),
    "I": (62, 44, 40, 255),
    "P": (240, 170, 130, 255),
    "K": (62, 44, 40, 255),
    "N": (226, 140, 150, 255),
    "W": (200, 176, 136, 255),
}


def temel():
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y, satir in enumerate(TASARIM):
        assert len(satir) == 16, (y, satir)
        for x, ch in enumerate(satir):
            if ch in PALET:
                im.putpixel((x, y), PALET[ch])
    return im


def main():
    HEDEF.mkdir(parents=True, exist_ok=True)
    t = temel()
    boyutlar = [16, 32, 48, 64, 128, 256]
    imgs = [t.resize((b, b), Image.NEAREST) for b in boyutlar]
    imgs[-1].save(HEDEF / "ikon.ico", sizes=[(b, b) for b in boyutlar], append_images=imgs[:-1])
    (HEDEF / "ikon.rc").write_text('1 ICON "ikon.ico"\n', encoding="ascii")
    zemin = Image.new("RGBA", (16 * 8 * 3 + 40, 16 * 8 + 20), (236, 222, 192, 255))
    zemin.alpha_composite(t.resize((128, 128), Image.NEAREST), (10, 10))
    zemin.alpha_composite(t.resize((32, 32), Image.NEAREST), (160, 10))
    zemin.alpha_composite(t, (210, 10))
    zemin.convert("RGB").save(HEDEF / "ikon_onizleme.png")
    print("yazildi:", HEDEF / "ikon.ico")


if __name__ == "__main__":
    main()
