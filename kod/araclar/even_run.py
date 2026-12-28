"""Gives a two-legged run the same body for both steps: a wing that opens on every second step only looks like a limp.

The legs of every frame stay as they are drawn. The body comes from the frames in ORDER, once for each step.

    python even_run.py berk run 4 5 6 3
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

ROOT = Path(__file__).resolve().parents[2]


def legs(f):
    """Orange below the middle of the picture, with its dark outline."""
    r, g, b = (f[..., i].astype(int) for i in range(3))
    on = f[..., 3] > 0
    orange = on & (r - b > 90) & (r > 150)
    orange[: f.shape[0] // 2] = False
    return orange | (ndimage.binary_dilation(orange, np.ones((5, 5))) & on & (r + g + b < 330))


def main(pet, clip, order):
    folder = ROOT / "kediler" / pet / "paketler" / "temel"
    runtime = json.loads((folder / "runtime.json").read_text(encoding="utf-8"))
    for side in ("right", "left"):
        v = runtime["clips"][f"{clip}_{side}"]
        path, w, n = folder / v["sheet"], v["frame_w"], v["frame_count"]
        a = np.array(Image.open(path).convert("RGBA"))
        cells = [a[:, i * w:(i + 1) * w] for i in range(n)]
        out = []
        for i, c in enumerate(cells):
            new, body = np.where(legs(c)[..., None], c, 0), cells[order[i % len(order)]].copy()
            body[legs(body)] = 0
            # What is left of the outline of its own feet goes too: the body is the biggest piece.
            piece, _ = ndimage.label(body[..., 3] > 0)
            on = piece == np.bincount(piece.ravel())[1:].argmax() + 1
            new[on] = body[on]
            out.append(new)
        Image.fromarray(np.concatenate(out, axis=1).astype(np.uint8)).save(path)
        print(pet, f"{clip}_{side}", n)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], [int(x) for x in sys.argv[3:]])
