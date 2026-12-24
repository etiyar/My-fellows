"""Adds or replaces single clips in a finished pack, for a pet whose cut sheets are not in uretim/onayli
(Bal, Ejderya). Every other clip stays byte for byte the same. Pets with sheets go through paketle.py.

    python add_clip.py bal ham/bal_konma_sag_sheet.png landing_right 352 [--order 1,2,1] [--times 90,200,130]

The name, speed, loop and facing come from KLIPLER in paketle.py. The ground line is 2 pixels above the bottom.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from paketle import KEDILER, KLIPLER, ONAYLI


def add(pet, sheet, clip, frame_w, order=None, times=None, chest=None, root=KEDILER, approved=ONAYLI):
    if clip not in KLIPLER:
        raise SystemExit(f"{clip} is not a clip. Add it to KLIPLER in paketle.py first.")
    if (approved / f"{pet}.pet.json").exists():
        raise SystemExit(f"{pet} has a pet file in uretim/onayli. Use paketle.py {pet}, or the next packing drops this clip.")
    pack = root / pet / "paketler" / "temel"
    a = np.asarray(Image.open(sheet).convert("RGBA"))
    if a.shape[1] % frame_w:
        raise SystemExit(f"The width {a.shape[1]} is not a multiple of the frame width {frame_w}.")
    frames = [a[:, x:x + frame_w] for x in range(0, a.shape[1], frame_w)]
    if order:
        frames = [frames[i - 1] for i in order]
    if times and len(times) != len(frames):
        raise SystemExit(f"There are {len(frames)} frames but {len(times)} times.")
    _, ms, loop, facing = KLIPLER[clip]
    path = pack / "runtime.json"
    text = path.read_text(encoding="utf-8")
    runtime = json.loads(text)
    Image.fromarray(np.concatenate(frames, axis=1)).save(pack / "sheets" / f"{clip}.png")
    entry = {"sheet": f"sheets/{clip}.png", "frame_w": frame_w, "frame_h": a.shape[0], "frame_count": len(frames),
             "ground_y": a.shape[0] - 2, "frame_ms": ms, "loop": loop, "facing": facing}
    if times:
        entry["frame_durations"] = times
    if chest:
        entry["grip_px"] = chest
    runtime["clips"][clip] = entry
    path.write_text(json.dumps(runtime, indent=2, ensure_ascii=False) + ("\n" if text.endswith("\n") else ""), encoding="utf-8")
    return entry


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("pet")
    ap.add_argument("sheet", type=Path)
    ap.add_argument("clip")
    ap.add_argument("frame_width", type=int)
    numbers = lambda s: [int(x) for x in s.split(",")]  # noqa: E731
    ap.add_argument("--order", type=numbers)
    ap.add_argument("--times", type=numbers)
    ap.add_argument("--chest", type=numbers, help="x from the middle of the frame, height above the ground: this point stays still when the clip follows a fall")
    a = ap.parse_args(argv)
    print(a.pet, a.clip, add(a.pet, a.sheet, a.clip, a.frame_width, a.order, a.times, a.chest))
    return 0


if __name__ == "__main__":
    sys.exit(main())
