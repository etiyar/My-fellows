import json

import numpy as np
import pytest
from PIL import Image

import gallery


def frame(x=20, w=30, h=40, colour=(200, 100, 50)):
    f = np.zeros((64, 80, 4), np.uint8)
    f[60 - h:60, x:x + w] = (*colour, 255)
    return f


CLIP = {"sheet": "s.png", "frame_w": 80, "frame_h": 64, "frame_count": 2, "ground_y": 60, "frame_ms": 100, "loop": False}


@pytest.mark.parametrize("second, word", [
    (frame(w=50), "larger"), (frame(x=36), "right"), (frame(colour=(120, 100, 50)), "colour"), (frame(x=50), "edge"), (np.zeros((64, 80, 4), np.uint8), "empty")])
def test_finds_each_kind_of_fault(second, word):
    assert any(word in t for _, _, t in gallery.odd("sit", CLIP, [frame(), second]))


def test_a_still_clip_has_no_notes_and_a_walk_may_move():
    assert gallery.odd("sit", CLIP, [frame(), frame()]) == []
    assert gallery.odd("walk_right", CLIP, [frame(), frame(x=36)]) == []


def test_page_shows_every_clip(tmp_path):
    d = tmp_path / "kediler/x/paketler/temel"
    d.mkdir(parents=True)
    Image.fromarray(np.concatenate([frame(), frame(w=50)], 1), "RGBA").save(d / "s.png")
    (d / "runtime.json").write_text(json.dumps({"clips": {"sit": CLIP}}))
    text, suspects = gallery.page(["x"], tmp_path)
    assert text.count("<section") == 1 and "image/gif" in text and suspects[0]["clip"] == "sit"


def test_the_repository_stays_clean():
    with pytest.raises(SystemExit):
        gallery.main([str(gallery.ROOT / "out")])
