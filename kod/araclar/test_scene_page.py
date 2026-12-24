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
