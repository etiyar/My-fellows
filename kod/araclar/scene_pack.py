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
"loop": true makes a clip that runs until the engine stops it.

    python scene_pack.py bal ejderya    # pets whose pack cannot be built again by paketle.py: only the scenes are replaced
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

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
    for c in used:
        a, d = cells[c - 1], down.get(str(c), 0)
        moved[c] = np.pad(a, ((max(d, 0), max(-d, 0)), (0, 0), (0, 0)))[max(-d, 0):][:h] if d else a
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
        if e.get("pet") != pet:
            continue
        a = np.asarray(Image.open(SCENES / f"{page}_sheet.png").convert("RGBA"))
        w = a.shape[1] // e["cells"]
        cells = [a[:, i * w:(i + 1) * w] for i in range(e["cells"])]
        side = e.get("side", "right")
        for name, c in e["clips"].items():
            extra = {k: v for k, v in c.items() if k != "frames"}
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
                print(f"{pet} {full}: {fw}x{fh} x{len(c['frames'])} (scene)")


def refresh(pet):
    """Replaces only the scene clips of an existing pack."""
    folder = ROOT / "kediler" / pet / "paketler" / "temel"
    runtime = json.loads((folder / "runtime.json").read_text(encoding="utf-8"))
    for name in [n for n, c in runtime["clips"].items() if "scene" in c]:
        (folder / runtime["clips"].pop(name)["sheet"]).unlink(missing_ok=True)
    add(pet, folder, runtime["clips"])
    (folder / "runtime.json").write_text(json.dumps(runtime, indent=2, ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    for pet in sys.argv[1:]:
        refresh(pet)
