"""Cuts pixel frames out of a sheet from an image generator (magenta background, one row, n frames)
and writes them as uretim/onayli/<character>_<part>_sag_sheet.png (and a mirrored _sol_sheet.png).

Examples:
  python sheet_cikar.py ham/Pamuk_yurume.jpeg pamuk yurume 8 --tuval 96x96
  python sheet_cikar.py ham/Pamuk_atlama.jpeg pamuk atlama 8 --tuval 112x96 --havada
  python sheet_cikar.py ham/Pamuk_oturma.jpeg pamuk oturma_nefes 2 --yonsuz --palet ham/pamuk_look.jpeg

Steps: remove the magenta background, find the pixel size (period), sample each frame on a pixel grid,
round the colours to a reference sheet (if asked), put all frames on the same ground line and foot point,
and write a preview GIF.
Look at the result yourself: this tool only does the mechanical work.
"""
import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

KOK = Path(__file__).resolve().parents[2]
ONAYLI = KOK / "uretim" / "onayli"
TASLAK = KOK / "uretim" / "taslak"


def macenta(a):
    return (a[..., 0] > 180) & (a[..., 2] > 180) & (a[..., 1] < 120)


def kutular(a, n):
    """Boxes of the n largest parts that are not magenta, left to right."""
    fg = ndimage.binary_opening(~macenta(a), iterations=2)
    lab, _ = ndimage.label(ndimage.binary_dilation(fg, iterations=3))
    objs = ndimage.find_objects(lab)
    buyuk = sorted(objs, key=lambda o: -fg[o].sum())[:n]
    if len(buyuk) < n:
        raise SystemExit(f"Expected {n} frames. Pieces found: {len(buyuk)}. Check that the background is flat magenta, then make the picture again.")
    return sorted(buyuk, key=lambda o: o[1].start), fg


def duz_cizimi_pikselle(im, olcek, kat=4):
    """Shrinks a drawing with soft edges to game size, turns it into hard pixels, then enlarges it `kat` times,
    so the grid period is exactly `kat`. Colours are averaged over foreground pixels only, so the background
    does not bleed into the edges."""
    a = np.asarray(im.convert("RGB")).astype(np.float32)
    # Pink pixels that blend with the background on a soft edge also count as background.
    on = (np.minimum(a[..., 0], a[..., 2]) - a[..., 1] < 40).astype(np.float32)
    w, h = round(im.width * olcek), round(im.height * olcek)

    def kucult(k):
        return np.asarray(Image.fromarray(k.astype(np.float32), mode="F").resize((w, h), Image.LANCZOS))

    alfa = kucult(on)
    renk = np.stack([kucult(a[..., i] * on) for i in range(3)], -1) / np.maximum(alfa, 1e-3)[..., None]
    c = np.where((alfa > 0.5)[..., None], renk.clip(0, 255), np.array([255, 0, 255], np.float32))
    return Image.fromarray(c.astype(np.uint8).repeat(kat, 0).repeat(kat, 1))


def satirlara_bol(yol, n_satir):
    """Splits a sheet with a magenta background into n_satir strips, top to bottom. Returns [PIL.Image].
    The rows are the horizontal strips with content; strips closer than 8 pixels are joined."""
    im = Image.open(yol).convert("RGB")
    a = np.asarray(im).astype(float)
    fg = ndimage.binary_opening(~macenta(a), iterations=2)
    var = fg.any(axis=1)
    seritler, bas = [], None
    for y, v in enumerate(var):
        if v and bas is None:
            bas = y
        if not v and bas is not None:
            seritler.append([bas, y])
            bas = None
    if bas is not None:
        seritler.append([bas, len(var)])
    birlesik = []
    for s0, s1 in seritler:
        if birlesik and s0 - birlesik[-1][1] < 8:
            birlesik[-1][1] = s1
        else:
            birlesik.append([s0, s1])
    birlesik = [b for b in birlesik if fg[b[0]:b[1]].sum() > 30]
    if len(birlesik) != n_satir:
        raise SystemExit(f"Expected {n_satir} rows but found {len(birlesik)}. Ask for the picture again with exactly {n_satir} rows and clear space between them.")
    return [im.crop((0, max(b[0] - 6, 0), im.width, min(b[1] + 6, im.height))) for b in birlesik]


def faz(sig, p):
    z = np.sum((sig - sig.mean()) * np.exp(-2j * np.pi * np.arange(len(sig)) / p))
    return (-np.angle(z) / (2 * np.pi) * p) % p


def periyot_bul(parcalar, pmin, pmax):
    def skor(p):
        t = 0
        for gx, gy in parcalar:
            for s in (gx, gy):
                t += abs(np.sum((s - s.mean()) * np.exp(-2j * np.pi * np.arange(len(s)) / p))) / len(s)
        return t
    ps = np.arange(pmin, pmax, 0.005)
    return float(ps[int(np.argmax([skor(p) for p in ps]))])


def kareleri_cikar(yol, n, pmin=3.0, pmax=12.0, periyot=None):
    """Returns (frames [HxWx4 uint8], bottom edge [per frame, in pixels], period)."""
    a = np.asarray(Image.open(yol).convert("RGB")).astype(float)
    kutu, fg = kutular(a, n)
    kirpik = []
    for o in kutu:
        y0, y1 = max(o[0].start - 6, 0), o[0].stop + 6
        x0, x1 = max(o[1].start - 6, 0), o[1].stop + 6
        c = a[y0:y1, x0:x1]
        gx = np.abs(np.diff(c, axis=1)).sum(2).sum(0)
        gy = np.abs(np.diff(c, axis=0)).sum(2).sum(1)
        alt = o[0].start + np.where(fg[o].any(1))[0].max()
        kirpik.append((c, gx, gy, alt))
    P = periyot or periyot_bul([(k[1], k[2]) for k in kirpik], pmin, pmax)
    kareler, altlar = [], []
    for c, gx, gy, alt in kirpik:
        ox, oy = faz(gx, P) + 0.5, faz(gy, P) + 0.5
        xs = np.arange(ox, c.shape[1] - P, P)
        ys = np.arange(oy, c.shape[0] - P, P)
        g = np.zeros((len(ys), len(xs), 4), np.uint8)
        for j, y in enumerate(ys):
            for i, x in enumerate(xs):
                blk = c[int(y + P * .3):int(y + P * .7) + 1, int(x + P * .3):int(x + P * .7) + 1].reshape(-1, 3)
                m = np.median(blk, 0)
                g[j, i, :3] = m.clip(0, 255)
                g[j, i, 3] = 0 if (m[0] > 170 and m[2] > 170 and m[1] < 130) else 255
        yy, xx = np.where(g[..., 3] > 0)
        g = g[yy.min():yy.max() + 1, xx.min():xx.max() + 1]
        lab, k = ndimage.label(g[..., 3] > 0)  # drop specks smaller than 3 pixels
        boy = ndimage.sum(g[..., 3] > 0, lab, range(1, k + 1))
        g[~np.isin(lab, [i + 1 for i, v in enumerate(boy) if v >= 3]), 3] = 0
        kareler.append(g)
        altlar.append(alt / P)
    return kareler, altlar, P


def palet_oku(yol, n=32):
    """Colour palette from a reference sheet (magenta background). JPEG noise makes thousands of near equal
    colours, so they are reduced to at most n (median cut). Clean sheets with few colours stay as they are."""
    a = np.asarray(Image.open(yol).convert("RGB"))
    px = a.reshape(-1, 3)
    px = px[~macenta(px.astype(float))]
    tekil = np.unique(px, axis=0)
    if len(tekil) <= n:
        return tekil
    ornek = px[:: max(1, len(px) // 200000)]
    q = Image.fromarray(ornek.reshape(1, -1, 3).astype(np.uint8)).quantize(colors=n, method=Image.Quantize.MEDIANCUT)
    pal = np.array(q.getpalette()[: 3 * n], np.uint8).reshape(-1, 3)
    return np.unique(pal, axis=0)


def palete_yuvarla(g, palet):
    g = g.copy()
    m = g[..., 3] > 0
    px = g[m][:, :3].astype(int)
    d = ((px[:, None, :] - palet[None].astype(int)) ** 2).sum(2)
    g[m, :3] = palet[d.argmin(1)]
    return g


def ayak_x(g):
    ys, xs = np.where(g[..., 3] > 0)
    return xs[ys >= ys.max() - 3].mean()


def tuvale_oturt(kareler, altlar, W, H, havada=False, govde_ortasi=False):
    """Foot point in the middle of the canvas, ground line at H-2. `havada`: keep the height above the ground.
    `govde_ortasi`: line up the middle of the drawing, not the feet (in a side walk the feet move)."""
    zemin = H - 2
    en_alt = max(altlar)
    cikti = []
    for g, alt in zip(kareler, altlar):
        kal = int(round(en_alt - alt)) if havada else 0
        x0 = (W - g.shape[1]) // 2 if govde_ortasi else int(round(W / 2 - ayak_x(g)))
        y0 = zemin - kal - (g.shape[0] - 1)
        cv = np.zeros((H, W, 4), np.uint8)
        for y in range(g.shape[0]):
            for x in range(g.shape[1]):
                if g[y, x, 3] > 0 and 0 <= x0 + x < W and 0 <= y0 + y < H:
                    cv[y0 + y, x0 + x] = g[y, x]
        cikti.append(cv)
    return cikti


def govdeye_hizala(kareler, esik=5):
    """Fixes frames where lining up by the feet fails: with a wing tip, tail or single foot lowest, the body flies sideways.
    Each frame is matched to the one before by colour. It moves only for a large jump (>= esik px) and a clearly
    better match, and never so far that the drawing is cut. Returns (frames, shifts)."""
    import mufredat
    cikti, kay = [kareler[0]], [0]
    for k in kareler[1:]:
        yer, iyi, dx = mufredat.en_iyi_kayma(cikti[-1], k, 40)
        xs = np.where((k[..., 3] > 0).any(0))[0]
        if abs(dx) >= esik and iyi >= 0.30 and iyi - yer >= 0.08 and xs[0] + dx >= 0 and xs[-1] + dx < k.shape[1]:
            yeni = np.zeros_like(k)
            yeni[:, xs[0] + dx:xs[-1] + dx + 1] = k[:, xs[0]:xs[-1] + 1]
            k = yeni
        else:
            dx = 0
        cikti.append(k)
        kay.append(dx)
    return cikti, kay


def yaz(kareler, kedi, ek, ms, tek_yon=False):
    ONAYLI.mkdir(parents=True, exist_ok=True)
    TASLAK.mkdir(parents=True, exist_ok=True)
    sag = np.concatenate(kareler, axis=1)
    sol = np.concatenate([k[:, ::-1] for k in kareler], axis=1)
    cikti = []
    if tek_yon:  # clips without a direction (sitting): <character>_<part>_sheet.png
        yol = ONAYLI / f"{kedi}_{ek}_sheet.png"
        Image.fromarray(sag).save(yol)
        cikti.append(yol)
    else:
        for yon, dizi in (("sag", sag), ("sol", sol)):
            yol = ONAYLI / f"{kedi}_{ek}_{yon}_sheet.png"
            Image.fromarray(dizi).save(yol)
            cikti.append(yol)
    W, H = kareler[0].shape[1], kareler[0].shape[0]
    kv = []
    for k in kareler + kareler:
        b = Image.new("RGBA", (W, H), (238, 238, 238, 255))
        b.alpha_composite(Image.fromarray(k))
        kv.append(b.convert("RGB").resize((W * 3, H * 3), Image.NEAREST))
    gif = TASLAK / f"{kedi}_{ek}_sag_onizleme.gif"
    kv[0].save(gif, save_all=True, append_images=kv[1:], duration=ms, loop=0)
    return cikti + [gif]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("gorsel", metavar="picture", help="the sheet from the image generator")
    ap.add_argument("hayvan", metavar="character")
    ap.add_argument("ek", metavar="part", help="clip file name, for example yurume, atlama, oturma_nefes (_sag, _sol and _sheet are added)")
    ap.add_argument("kare", metavar="frames", type=int, help="number of frames in the row")
    ap.add_argument("--tuval", default="96x96", help="frame size WIDTHxHEIGHT (default 96x96)")
    ap.add_argument("--palet", help="round colours to the colours of this reference sheet")
    ap.add_argument("--periyot", type=float, help="pixel size, if it is not found automatically")
    ap.add_argument("--aralik", default="3,12", help="search range for the pixel size, for example 3,12")
    ap.add_argument("--havada", action="store_true", help="keep frames in the air above the ground (jumps)")
    ap.add_argument("--hiza", choices=["govde", "ayak"], default="ayak",
                    help="govde (body): removes sideways jumps between frames (flight, landing, walk). ayak (feet): the default. Do NOT use govde for clips that start and end in a pose")
    ap.add_argument("--yonsuz", action="store_true", help="clip without a direction, like sitting: write one file, no mirror")
    ap.add_argument("--ms", type=int, default=130, help="time per frame in the preview GIF, in milliseconds")
    a = ap.parse_args(argv)
    W, H = (int(x) for x in a.tuval.lower().split("x"))
    pmin, pmax = (float(x) for x in a.aralik.split(","))
    kareler, altlar, P = kareleri_cikar(a.gorsel, a.kare, pmin, pmax, a.periyot)
    print(f"period {P:.3f}; frame sizes {[k.shape[:2] for k in kareler]}")
    if a.palet:
        pal = palet_oku(a.palet)
        kareler = [palete_yuvarla(k, pal) for k in kareler]
    kb = max(max(k.shape[0] for k in kareler), 1)
    kg = max(k.shape[1] for k in kareler)
    if kb > H or kg > W:
        print(f"WARNING: the largest frame is {kg}x{kb} and does not fit the {W}x{H} canvas. Make --tuval larger or check --periyot.",
              file=sys.stderr)
    oturan = tuvale_oturt(kareler, altlar, W, H, a.havada)
    if a.hiza == "govde":
        oturan, kay = govdeye_hizala(oturan)
        if any(kay):
            print(f"body lined up: frame shifts {kay}")
    for yol in yaz(oturan, a.hayvan, a.ek, a.ms, a.yonsuz):
        print("wrote:", yol)
    return 0


if __name__ == "__main__":
    sys.exit(main())
