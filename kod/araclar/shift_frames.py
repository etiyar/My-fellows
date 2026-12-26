#!/usr/bin/env python3
"""Moves single frames of a finished pack sideways: `python3 kod/araclar/shift_frames.py PET`

For pets whose approved sheets are not in the repository (Bal, Ejderya). The others get their corrections in `duzeltme` of
`<pet>.pet.json`. The list is `uretim/onayli/<pet>.shift.json`. What has been moved is written into the clip (`shifted`), so the
command can run again at any time: after the pack has been built anew it moves the frames again, otherwise it does nothing.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]


def move(sheet, w, frame, by):
    """The picture with one frame moved. Refuses to push anything over the edge."""
    out = sheet.copy()
    part = sheet[:, frame * w:(frame + 1) * w]
    cols = np.nonzero(part[..., 3].any(0))[0]
    if len(cols) and (cols[0] + by < 0 or cols[-1] + by >= w):
        raise ValueError(f"frame {frame} moved by {by} px leaves its {w} px")
    new = np.zeros_like(part)
    new[:, max(0, by):w + min(0, by)] = part[:, max(0, -by):w - max(0, by)]
    out[:, frame * w:(frame + 1) * w] = new
    return out


def apply(pet, root=None):
    root = root or ROOT
    folder = root / "kediler" / pet / "paketler" / "temel"
    wishes = json.loads((root / f"uretim/onayli/{pet}.shift.json").read_text(encoding="utf-8"))
    text = (folder / "runtime.json").read_text(encoding="utf-8")
    pack, done = json.loads(text), []
    for base, frames in wishes.items():
        if base.startswith("_"):
            continue
        for side, sign in (("right", 1), ("left", -1)):
            name = f"{base}_{side}"
            clip = pack["clips"].get(name)
            want = {k: v * sign for k, v in frames.items()}
            if clip is None or clip.get("shifted") == want:
                continue
            if clip.get("order"):
                raise ValueError(f"{name} shows pictures more than once; not supported")
            was = clip.get("shifted", {})
            sheet = np.asarray(Image.open(folder / clip["sheet"]).convert("RGBA"))
            for f in sorted(set(want) | set(was), key=int):
                by = want.get(f, 0) - was.get(f, 0)
                sheet = move(sheet, clip["frame_w"], int(f), by) if by else sheet
            Image.fromarray(sheet, "RGBA").save(folder / clip["sheet"])
            clip["shifted"] = want
            done.append(name)
    if done:
        (folder / "runtime.json").write_text(json.dumps(pack, indent=2, ensure_ascii=False), encoding="utf-8")
    return done


if __name__ == "__main__":
    print("moved:", ", ".join(apply(sys.argv[1])) or "nothing, all in place")
