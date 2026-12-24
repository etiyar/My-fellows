"""Pages for new movements and for two pets together: one picture and one message each.

    python scene_page.py list
    python scene_page.py page refik_loaf_knead        # uretim/promptlar/scenes/refik_loaf_knead.png and .txt
    python scene_page.py page all --out FOLDER

Every cell has a flat cyan stand-in of known size (a floor bar or the front of the box), as in prop_page.py:
it gives the scale and the place of the cut. Finished cells come from the approved packs.
"""
import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import art_standard
import prop_page as pp

ROOT = pp.ROOT
PAGE = (760, 428)
BAR_H = 8
BOX_RIM, BOX_SEAT = 14, 21  # first row of the box front, height of the floor inside the box (objeler.json)
REFIK = "Refik, a grey brown mackerel tabby cat with a white chest, white paws, yellow eyes and a dark ringed tail"
HANIM = "Hanım, a white cat with two dark patches on the head, a dark ringed tail, pink ears and a small pink nose"
BAL = "Bal, an adult golden retriever, honey coloured, with hanging ears and a feathered tail"
HANIM_RIGHT = "EYES: strict side view of the head, only ONE eye is visible. It is her right eye: open, olive green with a black pupil, or half closed where the cell says so."
HANIM_LEFT = "EYES: strict side view of the head, only ONE eye is visible. It is her left eye, which is blind: closed in all 8 cells, only a short thin pink line. Never draw an open eye."
HANIM_FRONT = "EYES: her left eye (on the right side of the picture) is blind: closed in all 8 cells, only a short thin pink line. Her right eye (on the left side of the picture) is open and olive green. Never swap them."
AS_FINISHED = "EYES: exactly like in the finished cells."

HEAD = """Fill in the attached picture and return it as one pixel-art sprite sheet with the same size and layout: {cols} columns and 2 rows, {n} cells.

{who}
The finished cells ({done}) show the approved sprites. They define the exact look, colours, pixel size, head size and level of realism. Keep these poses. Draw the same {pets} in the {empty} empty cells.

"""
BAR = """THE CYAN BAR: every cell has a flat cyan bar, which is the floor. It is a stand-in. Keep it in all {n} cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline. Nothing covers it. Everything that rests on the floor touches its top edge.

"""
TAIL = """ANATOMY: real animals observed from life. Bent elbows, visible wrists, soft curves. Not toys, no human poses, no human smile.
{eyes}
SIZE RULE: every head keeps the same size in all {n} cells. {pets_cap} never grow or shrink.
{style}
Ears, paws, whiskers and tail tips are complete.
"""

LOAF = """SCENE: side view, facing {side}.
ROW 1, from lying down to a "loaf", the way a cat rests with all paws hidden:
 1. Finished: lying, front legs forward.
 2. One front paw is already folded under the chest, the other still lies in front. The body rises a little.
 3. The loaf: both front paws are folded under the chest and hidden, the back is one round curve, the tail is wrapped along the body, the head is up and calm.
 4. The same loaf, not one pixel moved, only the open eye is now half closed.
ROW 2, kneading, a slow loop: the cat pushes its front paws into the soft floor in turn, as into a blanket.
 5. Finished: the front of the body goes down.
 6. The near front paw presses down with spread toes, the far front paw is lifted 6 pixels with curled toes. The head is a little lower, the face is content.
 7. Both front paws are on the floor, the weight is in the middle.
 8. The far front paw presses down with spread toes, the near front paw is lifted 6 pixels with curled toes.
The hind feet, hips and tail base are on exactly the same place in cells 6, 7 and 8. Only the front legs, shoulders and head move.
"""
BOX = """THE CYAN SHAPE: every cell has the front of an open cardboard box as one flat cyan shape. It is a stand-in. Keep it in all 8 cells exactly as it is: same place, same size, one flat colour #00FFFF, no shading, no outline, no cardboard texture. The cat is INSIDE the box, behind the cyan front. Only paws that hold the rim may cover its top edge.

SCENE: front view. The cat plays hide and seek in the box.
ROW 1, sinking into the box:
 1. Finished: sitting in the box, looking at us.
 2. Lower: only the head is visible, the chin rests on the rim.
 3. Lower: only the ears, forehead and eyes look over the rim.
 4. Almost gone: only the tips of both ears are visible.
ROW 2, with the front paws on the rim:
 5. The head and both front paws are visible: the paws hang over the rim left and right of the chin, 6 pixels down on the cyan front.
 6. The same, the head is tilted about 20 degrees to the left side of the picture, curious.
 7. The same as 5, the head is turned a little to the left side of the picture, both sides of the face stay visible.
 8. The same as 5, both ears turned sideways, the head 3 pixels lower, ready to jump.
The paws are on exactly the same place in cells 5, 6, 7 and 8. Nothing of the body is visible below the rim.
"""
JUMP = """SCENE: side view, facing {side}. The cat jumps straight up and catches a butterfly between its front paws. Every cell has one small cyan square, which stands for the butterfly. Keep it exactly as it is and do not draw a butterfly. Only the paws may cover parts of it.
 1. Finished: the cat stands and looks.
 2. Crouched deep on the hind legs, front paws just above the floor, eyes on the square, tail low.
 3. Take-off: the hind legs are fully stretched, the toes still touch the floor, the front legs reach up, the body is almost upright.
 4. In the air: the hind feet are about 14 pixels above the bar, the body is upright and long, both front paws go around the square from left and right.
 5. The catch, highest point: the hind feet are about 22 pixels above the bar, both front paws hold the square between them, the hind legs are pulled up.
 6. Falling: the front paws are together in front of the chest, the hind legs reach down, the tail is up. The hind feet are about 10 pixels above the bar.
 7. Landing: the hind feet, then the front paws touch the bar, the knees and elbows are bent deep.
 8. Sitting on the floor, holding both front paws together on the ground in front of it and looking under them.
"""
YINYANG = """SCENE: the two cats sleep curled into each other, like the yin and yang sign: one light, one dark, together one round shape. Seen from the side and slightly from above, exactly the view of the finished cell.
 1. Finished: how each cat sleeps alone.
 2. Both cats together, breathing out. The white cat lies on the left, its back is the left outline of the round shape, its head is at the lower right, on the hip of the dark cat. The dark cat lies on the right, its back is the right outline, its head is at the upper left, on the back of the white cat. Each tail follows the outline around the other cat.
 3. The same pose, breathing in: both backs are 2 pixels higher. Nothing else moves.
 4. The same pose as cell 2, one ear of the dark cat is turned back and its front paw lies over the shoulder of the white cat.
Both cats are fully asleep, all eyes are closed. They touch everywhere, there is no gap and no magenta between them. The pair is about 130 pixels of the original pixel size wide, less than the bar.
"""
TAILS = """SCENE: the two cats sit close together and look away from us at something far away. BACK VIEW in cells 2, 3 and 4: we see their backs, the back of the heads and the ears, and no faces.
 1. Finished: both cats from the front, for their colours and size.
 2. Back view: the white cat sits on the left, the dark tabby on the right, the shoulders touch. Both tails lie on the floor behind them, side by side, not touching.
 3. The same bodies. The two tails are raised and cross each other in the middle, the tips begin to curl.
 4. The same bodies. The two tails are wound around each other once, in the shape of a heart, and the dark cat leans its head on the head of the white cat.
From behind the white cat is all white with dark fur at the base of both ears and a dark ringed tail. The tabby is striped along the spine and has a dark ringed tail.
"""
NAP = """SCENE: side view. The dog sleeps curled up and the cat sleeps on top of it.
 1. Finished: how each of them sleeps alone.
 2. The dog lies asleep exactly as in the finished cell. The cat has climbed on its back and is lying down there, front legs folded, eyes half closed.
 3. The cat is curled up asleep on the back of the dog, its body sinks a little into the fur, one front paw hangs down over the side of the dog. Breathing out.
 4. The same pose, breathing in: the back of the dog and the whole cat are 2 pixels higher. Nothing else moves.
The dog lies on exactly the same place in cells 2, 3 and 4. The cat touches only the dog, never the floor. The cat is small next to the dog, exactly as in the finished cell.
"""
HELLO = """SCENE: side view. The cat stands on the left and faces right, the dog is on the right and faces left. They are friends and say hello.
 1. Finished: they look at each other.
 2. The dog lowers its head to the height of the cat, the cat stretches its neck: the two noses touch.
 3. The cat walks under the chin of the dog and rubs its cheek along the chest of the dog, tail straight up. The dog holds still and looks down at it.
 4. The dog licks the top of the head of the cat with a short pink tongue. The cat leans against the front leg of the dog, its eye half closed.
The hind feet of the dog are on exactly the same place in all 4 cells. The cat is small next to the dog, exactly as in the finished cell.
EYES of the cat: strict side view of the head, only its right eye is visible: olive green with a black pupil.
"""


def pet(im, key, clip, index, x, ground, side="right"):
    """`x`: the middle of the frame. A left frame is drawn as it is, not mirrored."""
    f, g = pp.frame(key, clip if clip in ("sit_breath",) else f"{clip}_{side}", index)
    im.paste(f, (x - f.width // 2, ground - g), f)


def bar(im, x, ground, width):
    im.paste(pp.CYAN, (x - width // 2, ground + 1, x + width // 2, ground + 1 + BAR_H))


def box_front():
    """The part of the shipped box that covers the pet, as one flat shape: (mask, height of the whole box)."""
    a = np.asarray(Image.open(ROOT / "kod" / "kedi-core" / "data" / "objeler" / "kutu.png").convert("RGBA"))[..., 3] > 0
    a = a.copy()
    a[:BOX_RIM] = False
    return a


def single(key, side, body, eyes, draw, bar_w=150, who=None, done="row 1 cell 1 and row 2 cell 1", box=False):
    return dict(cols=4, side=side, body=body, eyes=eyes, draw=draw, bar=0 if box else bar_w, who=who, done=done, pets="cat", key=key)


def loaf(key, side):
    d = {0: [(key, "lie", 2, 0, side)], 4: [(key, "stand", 1, 0, side)]}
    return d


SCENES = {
    "refik_loaf_knead": single("refik", "right", LOAF, AS_FINISHED, loaf("refik", "right"), who=REFIK),
    "hanim_loaf_knead": single("hanim", "right", LOAF, HANIM_RIGHT, loaf("hanim", "right"), who=HANIM),
    "hanim_loaf_knead_left": single("hanim", "left", LOAF.replace("only the open eye is now half closed", "only the ears are turned a little to the back"),
                                    HANIM_LEFT, loaf("hanim", "left"), who=HANIM),
    "refik_box": single("refik", "front", BOX, AS_FINISHED, {0: [("refik", "sit_breath", 0, 0, "")]}, who=REFIK, done="row 1 cell 1", box=True),
    "hanim_box": single("hanim", "front", BOX, HANIM_FRONT, {0: [("hanim", "sit_breath", 0, 0, "")]}, who=HANIM, done="row 1 cell 1", box=True),
    "refik_butterfly": dict(single("refik", "right", JUMP, AS_FINISHED, {0: [("refik", "stand", 3, -20, "right")]}, who=REFIK, done="row 1 cell 1"), tag=(24, 138)),
    "pair_yinyang": dict(cols=2, body=YINYANG, eyes="EYES: closed in all cells.", bar=240, done="cell 1", pets="two cats", who=f"{HANIM}. {REFIK}",
                         draw={0: [("hanim", "sleep", 0, -58, "right"), ("refik", "sleep", 0, 58, "right")]}),
    "pair_tails": dict(cols=2, body=TAILS, eyes="EYES: not visible in cells 2, 3 and 4.", bar=240, done="cell 1", pets="two cats", who=f"{HANIM}. {REFIK}",
                       draw={0: [("hanim", "sit_breath", 0, -40, ""), ("refik", "sit_breath", 0, 40, "")]}),
    "bal_refik_nap": dict(cols=2, body=NAP, eyes="EYES: closed, except where the cell says half closed.", bar=330, done="cell 1", pets="dog and cat", who=f"{BAL}. {REFIK}",
                          draw={0: [("bal", "sleep", 0, -50, "right"), ("refik", "sleep", 0, 105, "right")]}),
    "bal_hanim_hello": dict(cols=2, body=HELLO, eyes="The eye of the dog is like in the finished cell.", bar=330, done="cell 1", pets="dog and cat", who=f"{BAL}. {HANIM}",
                            draw={0: [("hanim", "stand", 3, -122, "right"), ("bal", "stand", 3, 38, "left")]}),
}


def page(name, out=None):
    s = SCENES[name]
    out = Path(out) if out else ROOT / "uretim" / "promptlar" / "scenes"
    out.mkdir(parents=True, exist_ok=True)
    cols, (w, h) = s["cols"], (PAGE[0] // s["cols"], PAGE[1] // 2)
    im = Image.new("RGB", PAGE, pp.MAGENTA)
    front = box_front()
    for i in range(cols * 2):
        x, ground = (i % cols) * w + w // 2, (i // cols) * h + pp.CELL_GROUND
        lift = 0 if s["bar"] else BOX_SEAT
        for key, clip, index, dx, side in s["draw"].get(i, ()):
            pet(im, key, clip, index, x + dx, ground - lift, side)
        if s["bar"]:
            bar(im, x, ground, s["bar"])
        else:
            m = Image.fromarray((front * 255).astype(np.uint8))
            im.paste(pp.CYAN, (x - m.width // 2, ground + 1 - m.height), m)
        if "tag" in s:
            tx, ty, t = x + s["tag"][0], ground + 1 - s["tag"][1], pp.TAG // 2
            im.paste(pp.CYAN, (tx - t, ty - t, tx + t, ty + t))
    im.resize((im.width * pp.ZOOM, im.height * pp.ZOOM), Image.NEAREST).save(out / f"{name}.png")
    n, one = cols * 2, s["pets"] == "cat"
    words = dict(cols=cols, n=n, who=("THE CAT: " if one else "THE PETS: ") + s["who"] + ".", done=s["done"], pets=s["pets"],
                 empty=n - len(s["draw"]), side=s.get("side", "").upper(), eyes=s["eyes"], style=art_standard.STYLE,
                 pets_cap="The cat and its head" if one else f"The {s['pets']}")
    text = HEAD + (BAR if s["bar"] else "") + s["body"] + TAIL
    (out / f"{name}.txt").write_text(text.format(**words), encoding="utf-8")
    return out / f"{name}.png"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", choices=("list", "page"))
    ap.add_argument("name", nargs="?")
    ap.add_argument("--out")
    a = ap.parse_args(argv)
    if a.command == "list":
        print("\n".join(SCENES))
        return 0
    if a.name != "all" and a.name not in SCENES:
        raise SystemExit(f"Unknown page. Use one of: all, {', '.join(SCENES)}")
    for name in SCENES if a.name == "all" else [a.name]:
        print("wrote:", page(name, a.out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
