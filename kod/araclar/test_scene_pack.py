"""Drawn scenes in the packs: they start and end in a pose the pet can get into."""
import json

import numpy as np
import pytest
from PIL import Image

import scene_pack

PETS = scene_pack.ROOT / "kediler"
CLIPS = [
    (p.name, name, c)
    for p in sorted(PETS.iterdir())
    if (p / "paketler/temel/runtime.json").exists()
    for name, c in json.loads((p / "paketler/temel/runtime.json").read_text(encoding="utf-8"))["clips"].items()
    if "scene" in c
]


def frame(pet, clip, i):
    """Frame i as a 400 px wide mask, origin in the middle, ground at row 300."""
    folder = PETS / pet / "paketler/temel"
    c = json.loads((folder / "runtime.json").read_text(encoding="utf-8"))["clips"][clip]
    a = np.asarray(Image.open(folder / c["sheet"]).convert("RGBA"))[..., 3] > 30
    i = c["order"][i] if "order" in c else i % c["frame_count"]
    a = a[:, i * c["frame_w"]:(i + 1) * c["frame_w"]]
    out = np.zeros((400, 500), bool)
    x, y = 250 - c["frame_w"] // 2, 300 - c["ground_y"]
    out[y:y + a.shape[0], x:x + a.shape[1]] = a
    return out


@pytest.mark.parametrize("pet,name,c", CLIPS, ids=[f"{p}-{n}" for p, n, _ in CLIPS])
def test_a_scene_starts_and_ends_in_its_pose(pet, name, c):
    side = "left" if name.endswith("_left") else "right"
    clip, frames = c["scene"]["from"]
    root = name.removesuffix("_left").removesuffix("_right")
    assert len(c["frame_durations"]) == len(c["order"]) == c["frame_count"]
    if root == "boxpeek":
        return  # starts sunk into the box, only a part of the sitting pet
    pose = frame(pet, clip if clip == "sit_breath" else f"{clip}_{side}", frames - 1)
    ends = {"boxin": [0], "boxout": [-1]}.get(root, [0, -1])
    for i in ends:
        got = frame(pet, name, i)
        best = max((got & np.roll(pose, d, 1)).sum() / pose.sum() for d in range(-3, 4))
        assert best > 0.9, f"frame {i} covers only {best:.0%} of {clip} frame {frames}"
