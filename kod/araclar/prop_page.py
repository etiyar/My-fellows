"""Art of a pet that touches an object (scratching post): one picture and one message, then the cut.

    python prop_page.py page refik          # uretim/promptlar/post/refik_post.png and .txt
    python prop_page.py cut refik uretim/ham/refik_page_post.png --approve --mirror
    python prop_page.py object uretim/ham/post_object.png direk --height 130

The object is a flat cyan stand-in in every cell. The generator draws the pet against it, so the paws really
touch something. `cut` removes the cyan like the background. The stand-in has a known height, so it also gives
the scale and the place of every cell: no guessing by head size, no lining up by the feet.
The real object is drawn once, on its own, and the engine puts it behind the pet.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

import art_standard
import sheet_cikar

ROOT = Path(__file__).resolve().parents[2]
MAGENTA, CYAN = (255, 0, 255), (0, 255, 255)
# Game pixels. 80 px = 40 cm: a 65 cm post with a 9 cm column.
POST_H, COLUMN_W, BASE_W, BASE_H, CAP_W, CAP_H = 130, 18, 46, 6, 26, 6
COLS, ROWS = 4, 2
CELL = (190, 214)  # the page is 16:9, a shape generators return without changing the layout
CELL_GROUND = 186
CANVAS = (176, 140)
ZOOM = 3
CLIPS = (("scratchin", "direge_kalkma"), ("scratch", "tirmalama"))

MESSAGE = """Fill in the attached picture and return it as one pixel-art sprite sheet with the same size and layout: 4 columns and 2 rows, 8 cells.

THE CAT: {identity}. The two finished cells (row 1 cell 1 and row 1 cell 4) show the approved cat. They define the exact look, colours, pixel size, head size and level of realism. Keep these two poses. Draw the same cat in the 6 empty cells.

THE CYAN SHAPE: every cell has a flat cyan scratching post: a column with a flat base and a small cap. It is a stand-in. Keep it in all 8 cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline, no rope texture. Only the cat may cover parts of it.

SCENE: side view, facing RIGHT. The cat walks up to the post, rises on its hind legs and scratches the column.
ROW 1, rising:
 1. Finished: standing on four legs, nose close to the column.
 2. The front paws leave the ground, the chest is raised about 30 degrees, the weight goes to the bent hind legs, one front paw reaches for the lower half of the column.
 3. The body is raised about 60 degrees, both front paws lie on the column at half height, the hind feet have made one small step towards the post.
 4. Finished: upright on the hind legs, front paws high.
ROW 2, scratching, a loop. The hind feet, hips and tail base are on exactly the same place in cells 4, 5, 6, 7 and 8: the feet do not slide by a single pixel. Only the front legs, shoulders and head move.
 5. Both front paws flat on the column, spread toes, claws hooked in: near paw at the highest point, far paw 12 pixels lower.
 6. The near paw drags down a little, the far paw lifts. The back stretches.
 7. The far paw is at the highest point, the near paw 12 pixels lower.
 8. The far paw drags down a little, the near paw lifts.

CONTACT, very important: in cells 3, 5, 6, 7 and 8 the paws press on the side of the column that faces the cat. The paws overlap the edge of the cyan column by 2 to 4 pixels. No gap between paw and column, and no paw in the air next to it. The hind feet stand on the ground line of the base.
ANATOMY: a real cat observed from life. Bent elbows, visible wrists, thick thighs, visible hocks, long hind feet. The back is a soft curve, never a straight tube. Not a toy and not a human pose.
{eyes}
SIZE RULE: the head has the same size in all 8 cells. The cat never grows or shrinks.
{style}
The background between the cat and the post is magenta too. Ears, paws, whiskers and tail tips are complete.
"""

POST_MESSAGE = """Draw one single object as pixel art: a cat scratching post, seen straight from the side. The attached picture shows the old post (left) and the exact shape of the new one as a flat cyan stand-in (right).

SHAPE: exactly the outline of the cyan shape: a tall round column, a flat base, a small flat cap. Same height, same widths. Much taller and slimmer than the old post.
LOOK: the materials and warm colours of the old post. The column is wound with natural sisal rope in thin even rings, slightly frayed at cat height. Base and cap are light wood. Light comes from the upper left.
Straight side view: the base and the cap are flat bars, no top surface is visible.
Only the new post, once, in the middle. No cat, no cyan.
{style}
"""


def background(a):
    """Magenta, cyan, and every blend between the two or with a dark outline."""
    a = a.astype(int)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    return (np.minimum(r, b) - g >= 40) | (np.minimum(g, b) - r >= 40) | ((b > 200) & (r + g < 340))


def unmix(a):
    """(coverage 0..1, colour without the background). An outline pixel on a soft edge is part outline, part magenta
    or cyan. Throwing it away eats the 1 px outline, so the background part is taken out of it instead."""
    f = a.astype(np.float32)
    r, g, b = f[..., 0], f[..., 1], f[..., 2]
    m, c = np.clip(np.minimum(r, b) - g, 0, 255), np.clip(np.minimum(g, b) - r, 0, 255)
    part = np.maximum(m, c) / 255
    # A few points of tint are the pet's own colour (pink, blue grey) or JPEG noise.
    part = np.where(part < 0.07, 0, part)
    cover = np.where(part > 0.88, 0, 1 - part)
    cover = np.where((b > 200) & (r + g < 340), 0, cover)
    back = np.where((m >= c)[..., None], np.float32(MAGENTA), np.float32(CYAN))
    colour = (f - part[..., None] * back) / np.maximum(cover, 0.05)[..., None]
    return cover, np.where((cover > 0)[..., None], colour, 0).clip(0, 255)


def cyan(a):
    a = a.astype(int)
    return (a[..., 0] < 110) & (a[..., 1] > 170) & (a[..., 2] > 170)


def draw_post(im, x, ground, colour=CYAN):
    """`x`: middle of the column. `ground`: the last row of the base."""
    for w, y0, y1 in ((COLUMN_W, ground - POST_H + 1, ground), (BASE_W, ground - BASE_H + 1, ground),
                      (CAP_W, ground - POST_H + 1, ground - POST_H + CAP_H)):
        im.paste(colour, (x - w // 2, y0, x + w // 2, y1 + 1))


def frame(key, clip, index):
    pack = ROOT / "kediler" / key / "paketler" / "temel"
    c = json.loads((pack / "runtime.json").read_text(encoding="utf-8"))["clips"][clip]
    w = c["frame_w"]
    im = Image.open(pack / c["sheet"]).convert("RGBA").crop((index * w, 0, (index + 1) * w, c["frame_h"]))
    return im, c["ground_y"]


def right_edge(im):
    return int(np.where((np.asarray(im)[..., 3] > 0).any(0))[0].max())


def nose_gap(key):
    """Distance from the middle of the standing cat to the middle of the column (nose 2 px from the column)."""
    im, _ = frame(key, "stand_right", 3)
    return right_edge(im) - im.width // 2 + 3 + COLUMN_W // 2


def page(key, out=None):
    out = Path(out) if out else ROOT / "uretim" / "promptlar" / "post"
    out.mkdir(parents=True, exist_ok=True)
    meta = json.loads((ROOT / "uretim" / "onayli" / f"{key}.pet.json").read_text(encoding="utf-8"))
    im = Image.new("RGB", (CELL[0] * COLS, CELL[1] * ROWS), MAGENTA)
    post = CELL[0] - BASE_W // 2 - 12
    for i in range(COLS * ROWS):
        cx, cy = (i % COLS) * CELL[0], (i // COLS) * CELL[1]
        draw_post(im, cx + post, cy + CELL_GROUND)
        if i == 0:
            f, ground = frame(key, "stand_right", 3)
            x = post - nose_gap(key) - f.width // 2
        elif i == 3:
            f, ground = frame(key, "scratch_right", 0)
            x = post - COLUMN_W // 2 + 3 - right_edge(f)
        else:
            continue
        im.paste(f, (cx + x, cy + CELL_GROUND - ground), f)
    im = im.resize((im.width * ZOOM, im.height * ZOOM), Image.NEAREST)
    im.save(out / f"{key}_post.png")
    prompt = meta.get("post_page", {})
    text = MESSAGE.format(style=art_standard.STYLE, identity=prompt.get("identity", f"{meta['name']}, exactly as in the finished cells"),
                          eyes=prompt.get("eyes", "EYES: exactly like in the finished cells."))
    (out / f"{key}_post.txt").write_text(text, encoding="utf-8")
    # The object itself: the old one for its materials, the stand-in for the new shape.
    old = Image.open(ROOT / "kod" / "uretim" / "objeler" / "obje_direk.png").convert("RGBA")
    ob = Image.new("RGB", (200, 150), MAGENTA)
    ob.paste(old, (30, 140 - old.height), old)
    draw_post(ob, 145, 139)
    ob.resize((1000, 750), Image.NEAREST).save(out / "post_object.png")
    (out / "post_object.txt").write_text(POST_MESSAGE.format(style=art_standard.STYLE), encoding="utf-8")
    return out


def find_posts(a):
    """The stand-ins, row by row and left to right: (column middle, first row, last row) in picture pixels.
    A cat may cut the column in two, so pieces with the same middle are joined."""
    lab, n = ndimage.label(ndimage.binary_opening(cyan(a), iterations=1))
    H, W = lab.shape
    cells = {}
    for i, o in enumerate(ndimage.find_objects(lab), 1):
        if (lab[o] == i).sum() < H * W * 2e-5:
            continue
        cy, cx = (o[0].start + o[0].stop) / 2, (o[1].start + o[1].stop) / 2
        c = cells.setdefault((int(cy * ROWS / H), int(cx * COLS / W)), [W, 0, H, 0])
        c[0], c[1] = min(c[0], o[1].start), max(c[1], o[1].stop)
        c[2], c[3] = min(c[2], o[0].start), max(c[3], o[0].stop)
    if len(cells) != ROWS * COLS:
        raise SystemExit(f"Expected {ROWS * COLS} cyan posts, found {len(cells)}. Ask for the picture again with the post in every cell.")
    return [cells[k] for k in sorted(cells)]


def cut(key, picture):
    """Returns ({clip: [frames]}, report). The middle of the canvas is the middle of the standing cat."""
    a = np.asarray(Image.open(picture).convert("RGB"))
    H, W = a.shape[:2]
    posts = find_posts(a)
    scales = np.array([POST_H / (c[3] - c[2]) for c in posts])
    if scales.max() / scales.min() > 1.05:
        raise SystemExit(f"The posts differ in height by {scales.max() / scales.min() - 1:.0%}. Ask for the picture again.")
    pack = ROOT / "kediler" / key / "paketler" / "temel" / "sheets"
    ref = np.concatenate([np.asarray(Image.open(p).convert("RGBA")).reshape(-1, 4) for p in
                          (pack / "stand_right.png", pack / "scratch_right.png")])
    palette = np.unique(ref[ref[:, 3] > 0][:, :3], axis=0)
    if len(palette) > 48:
        q = Image.fromarray(ref[ref[:, 3] > 0][:, :3][None]).quantize(48, method=Image.Quantize.MEDIANCUT)
        palette = np.unique(np.array(q.getpalette()[:144], np.uint8).reshape(-1, 3), axis=0)
    cover, clean = unmix(a)
    gap, frames, report = nose_gap(key), [], []
    for i, (c, s) in enumerate(zip(posts, scales)):
        # Cut a window that is exactly one canvas around the post.
        middle = c[1] - BASE_W / 2 / s  # the right edge of the base is never behind the cat; the left one can be
        x0 = middle - (CANVAS[0] / 2 + gap) / s
        y0 = c[3] - (CANVAS[1] - 1) / s
        x1 = min(x0 + CANVAS[0] / s, ((i % COLS) + 1) * W / COLS)
        mask = np.zeros(a.shape[:2], bool)
        left, top = max(int(x0), int((i % COLS) * W / COLS)), max(int(y0), int((i // COLS) * H / ROWS))
        mask[top:c[3] + int(2 / s), left:int(x1)] = True
        on = cover * mask
        box = (x0, y0, x0 + CANVAS[0] / s, y0 + CANVAS[1] / s)

        def small(k, n=1):
            big = Image.fromarray(np.pad(k, 200).astype(np.float32), mode="F")
            return np.asarray(big.resize((CANVAS[0] * n, CANVAS[1] * n), Image.BOX, box=tuple(v + 200 for v in box)))

        # The middle third of each pixel gives the colour, so eyes and outline stay sharp; else the whole pixel.
        alpha, core = small(on), small(on, 3)[1::3, 1::3]
        whole = np.stack([small(clean[..., j] * on) for j in range(3)], -1) / np.maximum(alpha, 1e-3)[..., None]
        middle_third = np.stack([small(clean[..., j] * on, 3)[1::3, 1::3] for j in range(3)], -1) / np.maximum(core, 1e-3)[..., None]
        rgb = np.where((core > 0.5)[..., None], middle_third, whole)
        g = np.dstack([rgb.clip(0, 255), np.where(alpha > 0.5, 255, 0)]).astype(np.uint8)
        lab, n = ndimage.label(g[..., 3] > 0, np.ones((3, 3)))
        if not n:
            raise SystemExit(f"Cell {i + 1} is empty.")
        sizes = ndimage.sum(g[..., 3] > 0, lab, range(1, n + 1))
        g[~np.isin(lab, [j + 1 for j, v in enumerate(sizes) if v >= 6])] = 0
        g = sheet_cikar.palete_yuvarla(g, palette)
        g[g[..., 3] == 0] = 0
        frames.append(g)
        ys, xs = np.where(g[..., 3] > 0)
        edge = CANVAS[0] // 2 + gap - COLUMN_W // 2
        # Contact: how far the paws (above the middle of the post) reach over the near edge of the column.
        high = ys < CANVAS[1] - POST_H // 2
        report.append({"cell": i + 1, "contact": int(xs[high].max() - edge + 1) if high.any() else None,
                       "feet": int(CANVAS[1] - 1 - ys.max())})
    return {"scratchin": frames[:COLS], "scratch": frames[COLS:]}, report


def cut_object(picture, height, colours=24):
    """A single object on magenta, `height` game pixels tall."""
    a = np.asarray(Image.open(picture).convert("RGB"))
    lab, n = ndimage.label(~background(a), np.ones((3, 3)))
    if not n:
        raise SystemExit("There is no object in the picture.")
    on = lab == 1 + np.argmax(ndimage.sum(lab > 0, lab, range(1, n + 1)))
    ys, xs = np.where(on)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    k = height / (y1 - y0)
    size = (round((x1 - x0) * k), height)
    cover, clean = unmix(a[y0:y1, x0:x1])
    on = cover * ndimage.binary_dilation(on, iterations=2)[y0:y1, x0:x1]

    def small(v):
        return np.asarray(Image.fromarray(v.astype(np.float32), mode="F").resize(size, Image.BOX))

    alpha = small(on)
    rgb = np.stack([small(clean[..., j] * on) for j in range(3)], -1) / np.maximum(alpha, 1e-3)[..., None]
    solid = alpha > 0.5
    flat = Image.fromarray(rgb.clip(0, 255).astype(np.uint8)[solid][None]).quantize(colours, method=Image.Quantize.MEDIANCUT).convert("RGB")
    out = np.zeros((size[1], size[0], 4), np.uint8)
    out[solid, :3] = np.asarray(flat)[0]
    out[solid, 3] = 255
    return Image.fromarray(out)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="command", required=True)
    p = sub.add_parser("page")
    p.add_argument("key")
    p.add_argument("--out")
    p = sub.add_parser("cut")
    p.add_argument("key")
    p.add_argument("picture")
    p.add_argument("--out", default=str(ROOT / "uretim" / "taslak"))
    p.add_argument("--approve", action="store_true", help="write to uretim/onayli, where paketle.py reads")
    p.add_argument("--draft", action="store_true", help="cut a picture that is too small, only to try the movement")
    p.add_argument("--mirror", action="store_true", help="also write the left side as a mirror image. Not for a pet whose sides differ")
    p = sub.add_parser("object")
    p.add_argument("picture")
    p.add_argument("name")
    p.add_argument("--height", type=int, required=True, help="game pixels, 2 px = 1 cm")
    a = ap.parse_args(argv)
    if a.command == "object":
        path = ROOT / "kod" / "uretim" / "objeler" / f"obje_{a.name}.png"
        im = cut_object(a.picture, a.height)
        im.save(path)
        print("wrote:", path, im.size)
        return 0
    if a.command == "page":
        print("wrote:", page(a.key, a.out))
        return 0
    small = art_standard.picture_problem(a.picture, CELL[0] * COLS)
    if small and (a.approve or not a.draft):
        raise SystemExit(small)
    clips, report = cut(a.key, a.picture)
    out = ROOT / "uretim" / "onayli" if a.approve else Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    for clip, name in CLIPS:
        for side, flip in (("sag", 1), ("sol", -1))[:2 if a.mirror else 1]:
            path = out / f"{a.key}_{name}_{side}_sheet.png"
            Image.fromarray(np.concatenate([f[:, ::flip] for f in clips[clip]], axis=1)).save(path)
            print("wrote:", path)
    print(f"contact: {nose_gap(a.key) - COLUMN_W // 2} px. Put it into \"contact\" in {a.key}.pet.json")
    bad = 0
    reference = art_standard.approved(a.key)
    for clip, frames in clips.items():
        for text in art_standard.problems(frames, reference):
            print(f"{clip}: {text}  <- CHECK")
            bad += 1
    for r in report:
        needs = r["cell"] == 3 or r["cell"] > 4
        ok = r["feet"] <= 2 and (not needs or (r["contact"] is not None and 0 <= r["contact"] <= 6))
        bad += not ok
        print(f"cell {r['cell']}: paw over the column edge {r['contact']} px, feet {r['feet']} px above the ground{'' if ok else '  <- CHECK'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
