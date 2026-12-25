import sys
from pathlib import Path

import numpy as np
import pytest
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
import art_standard
import prop_page as pp
import scene_page as sp


@pytest.mark.parametrize("name", sp.SCENES)
def test_page_and_message(name, tmp_path):
    a = np.asarray(Image.open(sp.page(name, tmp_path)))
    s, (h, w) = sp.SCENES[name], a.shape[:2]
    assert (w, h) == (sp.PAGE[0] * pp.ZOOM, sp.PAGE[1] * pp.ZOOM)
    for i in range(s["cols"] * 2):
        cw, ch = w // s["cols"], h // 2
        cell = a[(i // s["cols"]) * ch:(i // s["cols"] + 1) * ch, (i % s["cols"]) * cw:(i % s["cols"] + 1) * cw]
        assert pp.cyan(cell).any(), "every cell needs its stand-in"
        edge = np.concatenate([cell[0], cell[-1], cell[:, 0], cell[:, -1]])
        assert (edge == pp.MAGENTA).all(), "nothing touches the edge of a cell"
        assert (~pp.background(cell)).any() == (i in s["draw"])
    text = (tmp_path / f"{name}.txt").read_text(encoding="utf-8")
    assert art_standard.STYLE in text and "{" not in text


@pytest.mark.parametrize("name", ["refik_loaf_knead", "refik_box", "bal_roll", "bal_hanim_hello"])
def test_the_cut_gives_back_the_finished_cell(name, tmp_path):
    """The page itself as the picture: the finished pet comes back in its own size and place."""
    frames, notes = sp.cut(name, sp.page(name, tmp_path))
    im = np.asarray(Image.open(tmp_path / f"{name}.png").resize(sp.PAGE, Image.NEAREST))
    h, w = frames[0].shape[:2]
    want = ~pp.background(im[:h, :w])
    got = frames[0][..., 3] > 0
    assert (want & got).sum() >= 0.97 * want.sum() and got.sum() <= 1.03 * want.sum()
    assert not notes
