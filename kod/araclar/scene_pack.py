"""Puts the cut scenes (uretim/scenes/<page>_sheet.png) into the packs. The table is uretim/scenes/scenes.json.

paketle.py calls `add`. One entry per page:
  "cells"   cells on the sheet, all of the same width, the ground is prop_page.CELL_GROUND
  "pet"     whose pack gets the clips
  "side"    the way the pet looks on the page: right (default), left or front
  "mirror"  true: the other direction is the mirrored drawing (never for a pet with a mark on one side)
  "origin"  px from the middle of the cell to the place of the pet; the engine puts the pet there
  "down"    {"cell": px} moves a cell that was drawn too high, "across" one that stands too far left (minus: right)
  "clips"   {name: {"from": [clip, frames], "frames": [[cell, ms], ...], ...}}
`from`: the pet gets into the first cell with the first frames of that clip, and back the same way.
A cell that plays more than once is stored once; "order" in the pack says which picture a frame shows.
Any other key of a clip goes into the pack as it is and is read by the engine (behavior/scenes.rs):
  "to" (like from, if the last cell is another pose), "weight" (0: only the engine asks for it), "repeat" [min, max], "fade" ms,
  "guests" [{"pet", "dx", "from", "faces"}], "object" {"role", "dx"}, "burst" frame with a small flame, "role".
"ball": for every frame where the ball is ([px ahead, px up]) while the pet has it, or null. "object" says where it lay before.
"walk": the same for every frame of the walk that carries the ball to this drawing.
"breath": for every frame where the mouth is ([px ahead, px up]) while warm breath comes out of it, or null.
"drop" [px ahead, px up]: here the guest falls off after the last frame.
"plain": true: an ordinary clip (eat, drink) and no scene.
"pet" in a clip: it goes to another pet than the rest of the page. "grip": the chest of a clip that hangs or falls.
"loop": true makes a clip that runs until the engine stops it.

    python scene_pack.py parachute      # the picture of the parachute in the engine
    python scene_pack.py festive        # tree, presents and hats of the festive mode
    python scene_pack.py bal ejderya    # pets whose pack cannot be built again by paketle.py: only the scenes are replaced
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

ROOT = Path(__file__).resolve().parents[2]
SCENES = ROOT / "uretim" / "scenes"
GROUND = 186
OTHER = {"right": "left", "left": "right"}


def table():
    return json.loads((SCENES / "scenes.json").read_text(encoding="utf-8"))


def clip_sheet(cells, frames, origin, down, across):
    """(sheet, frame width, frame height, ground row, order): each cell once, cut to one tight canvas with the origin in the middle."""
    used = sorted({c for c, _ in frames})
    h, w = cells[0].shape[:2]
    moved = {}
    low = max([down.get(str(c), 0) for c in used] + [0])  # a pet in the air may hang below its own ground line
    for c in used:
        a, d = cells[c - 1], down.get(str(c), 0)
        moved[c] = np.pad(a, ((max(d, 0), low + max(-d, 0)), (0, 0), (0, 0)))[max(-d, 0):][:h + low]
        moved[c] = np.roll(moved[c], across.get(str(c), 0), 1)
    mask = np.any([m[..., 3] > 0 for m in moved.values()], axis=0)
    ys, xs = np.where(mask.any(1))[0], np.where(mask.any(0))[0]
    middle = w // 2 + origin
    half = max(middle - xs.min(), xs.max() + 1 - middle) + 2
    top, bottom = max(ys.min() - 2, 0), max(ys.max() + 2, GROUND + 2)
    out = []
    for c in used:
        wide = np.pad(moved[c], ((0, 0), (half, half), (0, 0)))
        out.append(wide[top:bottom, middle:middle + 2 * half])
    sheet = np.concatenate(out, axis=1)
    return sheet, int(2 * half), sheet.shape[0], int(GROUND - top), [used.index(c) for c, _ in frames]


def add(pet, folder, clips):
    """Writes the scene clips of `pet` into the pack folder and into the clip table."""
    for page, e in table().items():
        if pet not in [c.get("pet", e.get("pet")) for c in e.get("clips", {}).values()]:
            continue
        a = np.asarray(Image.open(SCENES / f"{page}_sheet.png").convert("RGBA"))
        w = a.shape[1] // e["cells"]
        cells = [a[:, i * w:(i + 1) * w] for i in range(e["cells"])]
        side = e.get("side", "right")
        for name, c in e["clips"].items():
            if c.get("pet", e.get("pet")) != pet:
                continue
            extra = {k: v for k, v in c.items() if k not in ("frames", "pet", "grip", "plain")}
            sheet, fw, fh, ground, order = clip_sheet(cells, c["frames"], c.get("origin", e.get("origin", 0)), e.get("down", {}), e.get("across", {}))
            extra.pop("origin", None)
            loop = extra.pop("loop", False)
            for s in [side] + ([OTHER[side]] if e.get("mirror") else []):
                img = sheet if s == side else np.concatenate(
                    [sheet[:, i * fw:(i + 1) * fw][:, ::-1] for i in range(sheet.shape[1] // fw)], axis=1)
                full = name if s == "front" else f"{name}_{s}"
                if full in clips:
                    raise SystemExit(f"scenes.json: the clip {pet}/{full} exists already. Give it another name.")
                Image.fromarray(img).save(folder / "sheets" / f"{full}.png")
                clips[full] = {
                    "sheet": f"sheets/{full}.png", "frame_w": fw, "frame_h": fh, "frame_count": len(c["frames"]), "ground_y": ground,
                    "frame_ms": c["frames"][0][1], "loop": loop, "facing": "none" if s == "front" else s,
                    "frame_durations": [ms for _, ms in c["frames"]], "order": order, "scene": extra,
                }
                if c.get("plain"):
                    del clips[full]["scene"]
                if "grip" in c:
                    clips[full]["grip_px"] = [c["grip"][0] * (1 if s == side else -1), c["grip"][1]]
                print(f"{pet} {full}: {fw}x{fh} x{len(c['frames'])} (scene)")


def parachute():
    """The parachute is no part of a pack: kod/kedi-core/data/efektler/parasut.png, every cell as wide as the canopy."""
    a = np.asarray(Image.open(SCENES / "parachute_sheet.png").convert("RGBA"))
    w = a.shape[1] // 8
    out = [a[20:GROUND + 1, i * w + w // 2 - 80:i * w + w // 2 + 80] for i in range(8)]
    Image.fromarray(np.concatenate(out, axis=1)).save(ROOT / "kod/kedi-core/data/efektler/parasut.png")


def lift_hat(cell):
    """The hat alone, without the head it was drawn on: the red cloth, the white fur next to it, and a new dark outline."""
    r, g, b = (cell[..., i].astype(int) for i in range(3))
    on = cell[..., 3] > 0
    red = on & (r > 100) & (r - g > 60) & (r - b > 45)
    lab, n = ndimage.label(red, np.ones((3, 3)))
    hat = lab == 1 + int(np.argmax(ndimage.sum(red, lab, range(1, n + 1))))
    fur = on & (np.minimum(np.minimum(r, g), b) > 178)
    for _ in range(14):
        hat |= ndimage.binary_dilation(hat, np.ones((5, 5))) & fur
    hat = ndimage.binary_closing(hat, np.ones((3, 3))) & on
    out = np.where(hat[..., None], cell, 0).astype(np.uint8)
    # What the closing took from the head between cloth and fur becomes a dark seam.
    head = hat & ~red & (np.minimum(np.minimum(r, g), b) < 150)
    out[head] = (92, 22, 38, 255)
    bright = hat & (cell[..., :3].astype(int).sum(2) > 330)
    edge = ndimage.binary_dilation(bright) & ~hat
    out[edge] = (58, 52, 70, 255)
    return out


FESTIVE_CELL = (96, 140)


def festive():
    """Tree, presents and hats of the festive mode: kod/kedi-core/data/efektler/festive.png, one cell each. Things stand on
    the bottom row, a hat has the middle of its cloth in the middle of the cell. Cells 6 and 8 of the page are spare."""
    a = np.asarray(Image.open(SCENES / "festive_sheet.png").convert("RGBA"))
    w, (cw, ch) = a.shape[1] // 8, FESTIVE_CELL
    out = []
    for i in (0, 1, 2, 3, 4, 6):
        cell = a[:, i * w:(i + 1) * w]
        cell = cell[:, 76:] if i < 4 else lift_hat(cell)  # the cat sits left of column 76
        ys, xs = np.where(cell[..., 3].any(1))[0], np.where(cell[..., 3].any(0))[0]
        part = cell[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
        c = np.zeros((ch, cw, 4), np.uint8)
        x = (cw - part.shape[1]) // 2
        c[ch - part.shape[0]:, x:x + part.shape[1]] = part
        print(f"festive {i + 1}: {part.shape[1]}x{part.shape[0]}, on the page at {xs.min()},{ys.min()}")
        out.append(c)
    Image.fromarray(np.concatenate(out, axis=1)).save(ROOT / "kod/kedi-core/data/efektler/festive.png")


PICTURES = {"parachute": parachute, "festive": festive}


def refresh(pet):
    """Replaces only the scene clips of an existing pack."""
    folder = ROOT / "kediler" / pet / "paketler" / "temel"
    runtime = json.loads((folder / "runtime.json").read_text(encoding="utf-8"))
    plain = {n for e in table().values() for n, c in e["clips"].items() if c.get("plain") and c.get("pet", e.get("pet")) == pet}
    for name in [n for n, c in runtime["clips"].items() if "scene" in c or n.rsplit("_", 1)[0] in plain]:
        (folder / runtime["clips"].pop(name)["sheet"]).unlink(missing_ok=True)
    add(pet, folder, runtime["clips"])
    (folder / "runtime.json").write_text(json.dumps(runtime, indent=2, ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    for pet in sys.argv[1:]:
        PICTURES[pet]() if pet in PICTURES else refresh(pet)
