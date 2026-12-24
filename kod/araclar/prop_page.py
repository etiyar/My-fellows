"""Art of a pet that touches an object (scratching post): one picture and one message, then the cut.

    python prop_page.py page refik          # uretim/promptlar/post/refik_post.png and .txt
    python prop_page.py page hanim --side left      # a pet whose two sides differ needs one page per side
    python prop_page.py page refik --what feather   # uretim/promptlar/feather/refik_feather.png and .txt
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
# Per page: the clip and the file name of each row.
CLIPS = {"post": (("scratchin", "direge_kalkma"), ("scratch", "tirmalama")),
         "feather": (("bat", "tuye_vurma"), ("pin", "tuyu_tutma"))}

MESSAGE = """Fill in the attached picture and return it as one pixel-art sprite sheet with the same size and layout: 4 columns and 2 rows, 8 cells.

THE CAT: {identity}. The two finished cells (row 1 cell 1 and row 1 cell 4) show the approved cat. They define the exact look, colours, pixel size, head size and level of realism. Keep these two poses. Draw the same cat in the 6 empty cells.

THE CYAN SHAPE: every cell has a flat cyan scratching post: a column with a flat base and a small cap. It is a stand-in. Keep it in all 8 cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline, no rope texture. Only the cat may cover parts of it.

SCENE: side view, facing {side}. The cat walks up to the post, rises on its hind legs and scratches the column.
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


FEATHER_MESSAGE = """Fill in the attached picture and return it as one pixel-art sprite sheet with the same size and layout: 4 columns and 2 rows, 8 cells.

THE CAT: {identity}. The finished cells (row 1 cell 1 and row 2 cell 1) show the approved cat. They define the exact look, colours, pixel size, head size and level of realism. Keep these two poses. Draw the same cat in the 6 empty cells.

THE CYAN SHAPES: every cell has a flat cyan bar under the cat, which is the floor, and one small cyan square, which stands for a feather toy. Keep both in all 8 cells exactly as they are: same place, same size, one flat colour #00FFFF, no shading, no outline. Do not draw a feather. Only the paws may cover parts of the square. Nothing covers the bar.

SCENE: side view, facing {side}. The cat plays with the feather.
ROW 1, the feather hangs at head height and the cat hits it while sitting:
 1. Finished: sitting, looking at the square.
 2. Still sitting. The near front paw leaves the floor, the elbow is bent, the weight goes to the hips and the far front leg.
 3. The hit: the near front leg is stretched out, the toes are spread and the paw touches the square. The shoulder and the chest lean forward.
 4. Follow through: the paw swings down past the square, the body leans back to the sitting pose.
ROW 2, the feather lies on the floor and the cat catches it:
 5. Finished: the front of the body goes down.
 6. The chest is low, the elbows are bent, the hips stay up, one front paw is raised above the square. The head is low and looks at it.
 7. The catch: both front paws press on the square, the head is right above the paws, the ears point forward.
 8. The near paw is lifted a little and the cat looks under it. The far paw stays on the square.
The hind feet, hips and tail base stay on exactly the same place within each row: the feet do not slide by a single pixel.

CONTACT, very important: in cell 3 the paw overlaps the edge of the square by 2 to 4 pixels, no gap. In cell 7 both paws lie on the square. All feet that carry weight stand exactly on the top edge of the cyan bar.
ANATOMY: a real cat observed from life. Bent elbows, visible wrists, thick thighs, long hind feet. Not a toy and not a human pose.
{eyes}
SIZE RULE: the head has the same size in all 8 cells. The cat never grows or shrinks.
{style}
The space between the cat and the square is magenta too. Ears, paws, whiskers and tail tips are complete.
"""
# Feather page: a floor bar of known width gives the scale and the place, the square is where the paw must land.
BAR_W, BAR_H, TAG = 150, 8, 10
SIT_BACK = 12  # the cat sits this far behind the middle of the bar
TAG_AT = ((46, 50), (50, 5))  # per row: middle of the square, game pixels from the middle of the bar and above the floor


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
    # A colour is mixed only next to its background. Inside the body, teal or pink is the pet's own colour.
    m, c = (np.where(ndimage.binary_dilation(v > 224, iterations=5), v, 0) for v in (m, c))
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


def facing_right(key, clip, index, side="right"):
    """A frame of the wanted side, always turned to face right: the page and the cut have one layout for both sides."""
    im, ground = frame(key, f"{clip}_{side}", index)
    return (im.transpose(Image.FLIP_LEFT_RIGHT) if side == "left" else im), ground


def flip_cells(im):
    """Mirror every cell in its own place, so the reading order stays."""
    out, w = im.copy(), im.width // COLS
    for i in range(COLS):
        out.paste(im.crop((i * w, 0, (i + 1) * w, im.height)).transpose(Image.FLIP_LEFT_RIGHT), (i * w, 0))
    return out


def pet_words(key):
    return json.loads((ROOT / "uretim" / "onayli" / f"{key}.pet.json").read_text(encoding="utf-8")).get("page_words", {})


def words(key, side):
    """What the message says about this pet: `page_words` in the pet file, `eyes` per side."""
    meta = json.loads((ROOT / "uretim" / "onayli" / f"{key}.pet.json").read_text(encoding="utf-8"))
    w = pet_words(key)
    return {"identity": w.get("identity", f"{meta['name']}, exactly as in the finished cells"), "side": side.upper(),
            "eyes": w.get(f"eyes_{side}", "EYES: exactly like in the finished cells."), "style": art_standard.STYLE}


def save_page(im, text, out, name, side):
    im = flip_cells(im) if side == "left" else im
    im.resize((im.width * ZOOM, im.height * ZOOM), Image.NEAREST).save(out / f"{name}.png")
    (out / f"{name}.txt").write_text(text, encoding="utf-8")


def file_name(key, what, side):
    return f"{key}_{what}" + ("_left" if side == "left" else "")


def feather_page(key, out=None, side="right"):
    out = Path(out) if out else ROOT / "uretim" / "promptlar" / "feather"
    out.mkdir(parents=True, exist_ok=True)
    im = Image.new("RGB", (CELL[0] * COLS, CELL[1] * ROWS), MAGENTA)
    middle = CELL[0] // 2
    for i in range(COLS * ROWS):
        cx, cy = (i % COLS) * CELL[0], (i // COLS) * CELL[1]
        im.paste(CYAN, (cx + middle - BAR_W // 2, cy + CELL_GROUND + 1, cx + middle + BAR_W // 2, cy + CELL_GROUND + 1 + BAR_H))
        dx, up = TAG_AT[i // COLS]
        x, y = cx + middle + dx, cy + CELL_GROUND + 1 - up
        im.paste(CYAN, (x - TAG // 2, y - TAG // 2, x + TAG // 2, y + TAG // 2))
        if i % COLS == 0:
            f, ground = facing_right(key, "stand", i // COLS, side)
            im.paste(f, (cx + middle - SIT_BACK - f.width // 2, cy + CELL_GROUND - ground), f)
    save_page(im, FEATHER_MESSAGE.format(**words(key, side)), out, file_name(key, "feather", side), side)
    return out


def nose_gap(key, side="right"):
    """Distance from the middle of the standing cat to the middle of the column (nose 2 px from the column)."""
    im, _ = facing_right(key, "stand", 3, side)
    return right_edge(im) - im.width // 2 + 3 + COLUMN_W // 2


def page(key, out=None, side="right"):
    out = Path(out) if out else ROOT / "uretim" / "promptlar" / "post"
    out.mkdir(parents=True, exist_ok=True)
    im = Image.new("RGB", (CELL[0] * COLS, CELL[1] * ROWS), MAGENTA)
    post = CELL[0] - BASE_W // 2 - 12
    for i in range(COLS * ROWS):
        cx, cy = (i % COLS) * CELL[0], (i // COLS) * CELL[1]
        draw_post(im, cx + post, cy + CELL_GROUND)
        if i == 0:
            f, ground = facing_right(key, "stand", 3, side)
            x = post - nose_gap(key, side) - f.width // 2
        elif i == 3:
            # The old scratching clips have a smaller head, `reach` has the right size.
            f, ground = facing_right(key, "reach", 3, side)
            # `hide_left`: a box to paint over in the example, such as a far eye that the message says is not visible.
            box = pet_words(key).get(f"hide_{side}")
            if box:
                f.paste(f.getpixel((box[0] - 4, box[1] + 2)), tuple(box))
            x = post - COLUMN_W // 2 + 3 - right_edge(f)
        else:
            continue
        im.paste(f, (cx + x, cy + CELL_GROUND - ground), f)
    save_page(im, MESSAGE.format(**words(key, side)), out, file_name(key, "post", side), side)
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


def find_bars(a, cols=COLS):
    """The floor bars, row by row: (first column, last column, first row) in picture pixels. The square is much
    narrower than the bar, so only the wide cyan rows count."""
    on, (H, W) = cyan(a), a.shape[:2]
    out = []
    for i in range(cols * ROWS):
        top, left = int((i // cols) * H / ROWS), int((i % cols) * W / cols)
        cell = on[top:int((i // cols + 1) * H / ROWS), left:int((i % cols + 1) * W / cols)]
        count = cell.sum(1)
        rows = np.where(count > cell.shape[1] * 0.4)[0]
        if not len(rows):
            raise SystemExit(f"Cell {i + 1} has no cyan floor bar. Ask for the picture again with the bar in every cell.")
        xs = np.where(cell[rows].mean(0) > 0.5)[0]
        out.append((left + xs.min(), left + xs.max() + 1, top + rows.min()))
    return out


def anchors(a, key, side, what):
    """Per cell: (middle of the canvas, the ground line, game pixels per picture pixel)."""
    if what == "feather":
        return [((b[0] + b[1]) / 2 - SIT_BACK * (b[1] - b[0]) / BAR_W, b[2], BAR_W / (b[1] - b[0])) for b in find_bars(a)]
    out = []
    for c in find_posts(a):
        s = POST_H / (c[3] - c[2])
        # The right edge of the base is never behind the cat; the left one can be.
        out.append((c[1] - (BASE_W / 2 + nose_gap(key, side)) / s, c[3], s))
    return out


def sample(on, clean, box, size):
    """The part `box` of the picture as game pixels, RGBA. `on`, `clean`: from unmix."""
    def small(k, n=1):
        big = Image.fromarray(np.pad(k, 600).astype(np.float32), mode="F")
        return np.asarray(big.resize((size[0] * n, size[1] * n), Image.BOX, box=tuple(v + 600 for v in box)))

    # The middle third of each pixel gives the colour, so eyes and outline stay sharp; else the whole pixel.
    alpha, core = small(on), small(on, 3)[1::3, 1::3]
    whole = np.stack([small(clean[..., j] * on) for j in range(3)], -1) / np.maximum(alpha, 1e-3)[..., None]
    middle_third = np.stack([small(clean[..., j] * on, 3)[1::3, 1::3] for j in range(3)], -1) / np.maximum(core, 1e-3)[..., None]
    rgb = np.where((core > 0.5)[..., None], middle_third, whole)
    return np.dstack([rgb.clip(0, 255), np.where(alpha > 0.5, 255, 0)]).astype(np.uint8)


def cut(key, picture, side="right", what="post"):
    """Returns ({clip: [frames]}, report). The middle of the canvas is the middle of the standing cat.
    A left page is cut as if it faced right, and the frames are turned back at the end."""
    im = Image.open(picture).convert("RGB")
    a = np.asarray(flip_cells(im) if side == "left" else im)
    H, W = a.shape[:2]
    places = anchors(a, key, side, what)
    scales = np.array([p[2] for p in places])
    if scales.max() / scales.min() > 1.05:
        raise SystemExit(f"The cyan shapes differ in size by {scales.max() / scales.min() - 1:.0%}. Ask for the picture again.")
    pack = ROOT / "kediler" / key / "paketler" / "temel" / "sheets"
    ref = np.concatenate([np.asarray(Image.open(p).convert("RGBA")).reshape(-1, 4) for p in
                          (pack / f"stand_{side}.png", pack / f"reach_{side}.png")])
    palette = np.unique(ref[ref[:, 3] > 0][:, :3], axis=0)
    if len(palette) > 48:
        q = Image.fromarray(ref[ref[:, 3] > 0][:, :3][None]).quantize(48, method=Image.Quantize.MEDIANCUT)
        palette = np.unique(np.array(q.getpalette()[:144], np.uint8).reshape(-1, 3), axis=0)
    cover, clean = unmix(a)
    gap, frames, report = nose_gap(key, side), [], []
    for i, (middle, ground, s) in enumerate(places):
        # Cut a window that is exactly one canvas around the post.
        x0 = middle - CANVAS[0] / 2 / s
        y0 = ground - (CANVAS[1] - 1) / s
        x1 = min(x0 + CANVAS[0] / s, ((i % COLS) + 1) * W / COLS)
        mask = np.zeros(a.shape[:2], bool)
        left, top = max(int(x0), int((i % COLS) * W / COLS)), max(int(y0), int((i // COLS) * H / ROWS))
        mask[top:ground + int(2 / s), left:int(x1)] = True
        on = cover * mask
        box = (x0, y0, x0 + CANVAS[0] / s, y0 + CANVAS[1] / s)

        g = sample(on, clean, box, CANVAS)
        lab, n = ndimage.label(g[..., 3] > 0, np.ones((3, 3)))
        if not n:
            raise SystemExit(f"Cell {i + 1} is empty.")
        sizes = ndimage.sum(g[..., 3] > 0, lab, range(1, n + 1))
        g[~np.isin(lab, [j + 1 for j, v in enumerate(sizes) if v >= 6])] = 0
        g = sheet_cikar.palete_yuvarla(g, palette)
        g[g[..., 3] == 0] = 0
        frames.append(g)
        ys, xs = np.where(g[..., 3] > 0)
        # Contact: how far the paws reach over the near edge of the column (above its middle) or of the square.
        if what == "post":
            edge, high = CANVAS[0] // 2 + gap - COLUMN_W // 2, ys < CANVAS[1] - POST_H // 2
        else:
            dx, up = TAG_AT[i // COLS]
            edge, high = CANVAS[0] // 2 + SIT_BACK + dx - TAG // 2, abs(ys - (CANVAS[1] - 1 - up)) <= TAG // 2
        report.append({"cell": i + 1, "contact": int(xs[high].max() - edge + 1) if high.any() else None,
                       "feet": int(CANVAS[1] - 1 - ys.max())})
    if side == "left":
        frames = [f[:, ::-1] for f in frames]
    return {CLIPS[what][0][0]: frames[:COLS], CLIPS[what][1][0]: frames[COLS:]}, report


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
    p.add_argument("--what", choices=("post", "feather"), default="post")
    p.add_argument("--side", choices=("right", "left"), default="right")
    p = sub.add_parser("cut")
    p.add_argument("key")
    p.add_argument("picture")
    p.add_argument("--out", default=str(ROOT / "uretim" / "taslak"))
    p.add_argument("--approve", action="store_true", help="write to uretim/onayli, where paketle.py reads")
    p.add_argument("--draft", action="store_true", help="cut a picture that is too small, only to try the movement")
    p.add_argument("--side", choices=("right", "left"), default="right")
    p.add_argument("--what", choices=("post", "feather"), default="post")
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
        print("wrote:", (feather_page if a.what == "feather" else page)(a.key, a.out, a.side))
        return 0
    small = art_standard.picture_problem(a.picture, CELL[0] * COLS)
    if small and (a.approve or not a.draft):
        raise SystemExit(small)
    clips, report = cut(a.key, a.picture, a.side, a.what)
    out = ROOT / "uretim" / "onayli" if a.approve else Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    for clip, name in CLIPS[a.what]:
        own, other = ("sag", "sol") if a.side == "right" else ("sol", "sag")
        for side, flip in ((own, 1), (other, -1))[:2 if a.mirror else 1]:
            path = out / f"{a.key}_{name}_{side}_sheet.png"
            Image.fromarray(np.concatenate([f[:, ::flip] for f in clips[clip]], axis=1)).save(path)
            print("wrote:", path)
    if a.what == "post":
        print(f"contact: {nose_gap(a.key, a.side) - COLUMN_W // 2} px. Put it into \"contact\" in {a.key}.pet.json")
    else:
        print("the paw lands (px in front of the middle, px above the floor):",
              ", ".join(f"{c[0]} {SIT_BACK + dx} {up}" for c, (dx, up) in zip(CLIPS["feather"], TAG_AT)))
    bad = 0
    reference = art_standard.approved(a.key)
    for clip, frames in clips.items():
        for text in art_standard.problems(frames, reference):
            print(f"{clip}: {text}  <- CHECK")
            bad += 1
    for r in report:
        needs = r["cell"] == 3 or (r["cell"] > 4 if a.what == "post" else r["cell"] == 7)
        ok = r["feet"] <= 2 and (not needs or (r["contact"] is not None and 0 <= r["contact"] <= (6 if a.what == "post" else 2 * TAG)))
        bad += not ok
        print(f"cell {r['cell']}: paw over the edge {r['contact']} px, feet {r['feet']} px above the ground{'' if ok else '  <- CHECK'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
