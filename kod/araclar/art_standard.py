"""The art standard: one text for every request, one check for every picture that comes back.

    python art_standard.py bal lift_right drop_right landing_right    # clips of a finished pack
    python art_standard.py --picture uretim/ham/bal_page_landing.png 960   # width of the page in game pixels

New art is compared with the pet's own approved clips, so a smooth dog and a sharp cat each keep their own look.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

ROOT = Path(__file__).resolve().parents[2]
# The words every request ends with. Change them only here.
STYLE = """Style: hard square pixels of one constant size, a complete 1 pixel dark outline around the whole body, a few flat shades, no anti-aliasing, no blur, no gradient, no shadow. If the picture shows approved sprites, use exactly their pixel size, outline, colours, head size and level of detail.
Background: one flat colour, pure magenta #FF00FF, also between the legs. No text, no numbers, no lines, no extra objects. Nothing touches the edge of the image or of its box."""
# Picture pixels per game pixel. Below this the 1 px outline and the eyes are lost, whatever the cut does.
MIN_DENSITY = 2.2
APPROVED = ("stand", "walk", "turn", "eat", "drink", "lick")
SHARP, OUTLINE = 0.85, 0.80


def density(picture, game_width):
    return Image.open(picture).width / game_width


def picture_problem(picture, game_width):
    """None, or what to do."""
    d = density(picture, game_width)
    if d >= MIN_DENSITY:
        return None
    return (f"{Path(picture).name} is too small: {d:.2f} picture pixels for one game pixel, at least {MIN_DENSITY} are needed. "
            f"Use the file from the Download button of the generator ({round(MIN_DENSITY * game_width)} px wide or more), not a copied preview.")


def measure(frame):
    """(sharpness, outline darkness): mean step between neighbours inside the body, and how much darker its edge is than the inside."""
    f = np.asarray(frame).astype(float)
    on = np.pad(f[..., 3] > 0, 1)
    edge = (on & ~ndimage.binary_erosion(on))[1:-1, 1:-1]
    on = on[1:-1, 1:-1]
    light = f[..., :3].mean(2)
    step = np.abs(np.diff(light, axis=1))[on[:, 1:] & on[:, :-1]]
    return float(step.mean()), float(light[on & ~edge].mean() - light[edge].mean())


def pack_frames(pet, clip, root=ROOT / "kediler"):
    pack = root / pet / "paketler" / "temel"
    k = json.loads((pack / "runtime.json").read_text(encoding="utf-8"))["clips"].get(clip)
    if not k:
        return []
    im = Image.open(pack / k["sheet"]).convert("RGBA")
    return [im.crop((i * k["frame_w"], 0, (i + 1) * k["frame_w"], k["frame_h"])) for i in range(k["frame_count"])]


def approved(pet, skip=(), root=ROOT / "kediler"):
    """Median sharpness and lowest outline of the clips that were approved long ago."""
    clips = [[measure(f) for f in pack_frames(pet, f"{c}_right", root)] for c in APPROVED if f"{c}_right" not in skip]
    clips = [np.median(c, axis=0) for c in clips if c]
    if not clips:
        return None
    return float(np.median([c[0] for c in clips])), float(min(c[1] for c in clips))


def problems(frames, reference):
    """[text] for the frames that fall out of the pet's own look."""
    if reference is None:
        return []
    out = []
    for i, f in enumerate(frames, 1):
        sharp, outline = measure(f)
        if sharp < SHARP * reference[0]:
            out.append(f"frame {i} is soft: {sharp:.1f}, the approved clips have {reference[0]:.1f}")
        if reference[1] > 5 and outline < OUTLINE * reference[1]:
            out.append(f"frame {i} has a weak outline: {outline:.0f}, the approved clips have at least {reference[1]:.0f}")
    return out


def main(argv):
    if argv[:1] == ["--picture"]:
        p = picture_problem(argv[1], float(argv[2]))
        print(p or "size is fine")
        return 1 if p else 0
    pet, clips = argv[0], argv[1:]
    ref, bad = approved(pet, clips), 0
    print(f"{pet}: approved sharpness {ref[0]:.1f}, outline {ref[1]:.0f}")
    for c in clips:
        found = problems(pack_frames(pet, c), ref)
        bad += len(found)
        print(f"  {c}: {'; '.join(found) or 'ok'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
