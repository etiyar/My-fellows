import json

import numpy as np
import pytest
from PIL import Image

import shift_frames as s


def pack(tmp_path):
    d = tmp_path / "kediler/x/paketler/temel"
    d.mkdir(parents=True)
    (tmp_path / "uretim/onayli").mkdir(parents=True)
    a = np.zeros((10, 40, 4), np.uint8)
    a[:, [5, 25]] = 255  # one column in each of the two frames, 20 px wide
    clips = {}
    for side in ("right", "left"):
        Image.fromarray(a, "RGBA").save(d / f"{side}.png")
        clips[f"lick_{side}"] = {"sheet": f"{side}.png", "frame_w": 20, "frame_count": 2}
    (d / "runtime.json").write_text(json.dumps({"clips": clips}))
    return d


def wish(tmp_path, w):
    (tmp_path / "uretim/onayli/x.shift.json").write_text(json.dumps({"_": "note", "lick": w}))


def column(d, side):
    return int(np.nonzero(np.asarray(Image.open(d / f"{side}.png"))[0, 20:, 3])[0][0])


def test_moves_once_and_follows_a_changed_list(tmp_path):
    d = pack(tmp_path)
    wish(tmp_path, {"1": 4})
    assert s.apply("x", tmp_path) == ["lick_right", "lick_left"]
    assert (column(d, "right"), column(d, "left")) == (9, 1)
    assert s.apply("x", tmp_path) == []
    wish(tmp_path, {"1": 2})
    s.apply("x", tmp_path)
    assert (column(d, "right"), column(d, "left")) == (7, 3)


def test_nothing_is_cut_off(tmp_path):
    pack(tmp_path)
    wish(tmp_path, {"1": 15})
    with pytest.raises(ValueError, match="leaves"):
        s.apply("x", tmp_path)


def test_the_packs_in_the_repository_are_up_to_date():
    for f in (s.ROOT / "uretim/onayli").glob("*.shift.json"):
        pet = f.name.split(".")[0]
        clips = json.loads((s.ROOT / "kediler" / pet / "paketler/temel/runtime.json").read_text(encoding="utf-8"))["clips"]
        for base, frames in json.loads(f.read_text(encoding="utf-8")).items():
            if not base.startswith("_"):
                assert clips[f"{base}_right"].get("shifted") == frames, f"run shift_frames.py {pet}"
