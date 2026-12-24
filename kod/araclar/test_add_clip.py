import hashlib
import json
import shutil
import sys
from pathlib import Path

import numpy as np
import pytest
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
import add_clip
from paketle import KEDILER


def test_only_the_named_clip_changes(tmp_path):
    shutil.copytree(KEDILER / "bal", tmp_path / "bal")
    pack = tmp_path / "bal/paketler/temel"
    before = {p.name: hashlib.md5(p.read_bytes()).hexdigest() for p in (pack / "sheets").iterdir()}
    clips = json.loads((pack / "runtime.json").read_text(encoding="utf-8"))["clips"]
    a = np.zeros((50, 80, 4), np.uint8)
    a[10:48, 5:30] = 200
    a[20:48, 45:70] = 255
    Image.fromarray(a).save(tmp_path / "s.png")
    add_clip.add("bal", tmp_path / "s.png", "drop_right", 40, order=[2, 1], times=[90, 60], root=tmp_path, approved=tmp_path)
    after = {p.name: hashlib.md5(p.read_bytes()).hexdigest() for p in (pack / "sheets").iterdir()}
    assert {n for n in after if after[n] != before.get(n)} == {"drop_right.png"}
    new = json.loads((pack / "runtime.json").read_text(encoding="utf-8"))["clips"]
    assert {n for n in new if new[n] != clips.get(n)} == {"drop_right"}
    assert np.asarray(Image.open(pack / "sheets/drop_right.png"))[30, 10, 3] == 255
    assert new["drop_right"]["ground_y"] == 48


def test_a_pet_with_a_pet_file_is_refused(tmp_path):
    with pytest.raises(SystemExit, match="paketle.py"):
        add_clip.add("refik", tmp_path / "x.png", "drop_right", 40)
