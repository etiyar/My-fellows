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


# Links of a chain that the engine plays at full speed: they start and end in motion, like the normal run.
IN_MOTION = ("panic", "brake", "look", "ridefly", "ridelook", "rideroll", "rollout", "laugh", "tumble", "snatch",
             # Links of the slapstick chains (behavior/prank.rs). The body stays in place, head and paws move (looked at, 26 Dec 2026).
             "aim", "recoil", "peek", "cheer", "button", "skyward", "hide", "sootfall", "sootdown", "flag", "sootsit", "shake")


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
    if root in IN_MOTION:
        assert c["scene"]["weight"] == 0, "never a scene of its own"
        return
    # A long fade hides that a wing opens over the sleeping body.
    least = {0: 0.8 if c["scene"].get("fade", 0) >= 400 else 0.9}
    least[-1] = least[0]
    if root == "mount":
        least[0] = 0.85  # the guest is in its jump already, and flies off with the carrier afterwards
    if root == "tailchase":
        least[-1] = 0.7  # sits dizzy with its head tilted: the body is in place, only the head straightens (accepted by eye)
    # Accepted by eye (25 Dec 2026): the hind part is in place and the old pose melts away on top.
    if root == "catch":
        least = {0: 0.72, -1: 0.72}  # the crouch before the jump; at the end only head and tail are lower
    if root == "hoard":
        least = {0: 0.68, -1: 0.68}  # the first stride towards the ball, out of standing
    if root == "beddown":
        least = {-1: 0.6}  # out of standing it folds its legs; the head is still up when it curls in (accepted by eye)
    if root == "duel":
        least[-1] = 0.75  # sits in the same place and washes its paw (accepted by eye)
    # Accepted by eye on film (28 Dec 2026): the feet are in place.
    least = {"tailpull": {0: 0.7, -1: 0.6}, "boxhead": {0: 0.8, -1: 0.8}, "boxslide": {0: 0.72, -1: 0.72}}.get(root, least)
    if pet == "berk" and root in ("fetch", "giveball"):
        least = {0: 0.72, -1: 0.72}  # the long neck bends down out of standing, the body stays
    ends = {"beddown": [-1], "boxin": [0], "boxout": [-1], "mount": [0]}.get(root, [0, -1])
    for i in ends:
        clip, frames = c["scene"].get("to") or c["scene"]["from"] if i == -1 else c["scene"]["from"]
        pose = frame(pet, clip if clip == "sit_breath" else f"{clip}_{side}", frames - 1)
        got = frame(pet, name, i)
        best = max((got & np.roll(pose, d, 1)).sum() / pose.sum() for d in range(-3, 4))
        assert best > least[i], f"frame {i} covers only {best:.0%} of {clip} frame {frames}"
