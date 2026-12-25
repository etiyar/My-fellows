import sys
from pathlib import Path

import numpy as np
import pytest
from PIL import Image
from scipy import ndimage

sys.path.insert(0, str(Path(__file__).parent))
import prop_page as pp


def finished(key, tmp, drop_post=None):
    """A page as a generator would return it: every empty cell gets the upright cat. Other size, JPEG noise."""
    pp.page(key, tmp)
    im = Image.open(tmp / f"{key}_post.png")
    im = im.resize((im.width // pp.ZOOM, im.height // pp.ZOOM), Image.NEAREST)
    w, h = pp.CELL
    done = im.crop((3 * w, 0, 4 * w, h))
    for i in (1, 2, 4, 5, 6, 7):
        im.paste(done, ((i % 4) * w, (i // 4) * h))
    if drop_post is not None:
        im.paste(pp.MAGENTA, ((drop_post % 4) * w, (drop_post // 4) * h, (drop_post % 4 + 1) * w, (drop_post // 4 + 1) * h))
    im = im.resize((round(im.width * 3.37), round(im.height * 3.37)), Image.BICUBIC)
    im.save(tmp / "raw.jpeg", quality=88)
    return tmp / "raw.jpeg"


def body(im):
    """Outline without whiskers: single light pixels on the background may go in the cut."""
    solid = ndimage.binary_opening(im[..., 3] > 0, np.ones((2, 2)))
    lab, n = ndimage.label(solid, np.ones((3, 3)))
    big = lab == 1 + np.argmax(ndimage.sum(solid, lab, range(1, n + 1)))
    ys, xs = np.where(big)
    return big[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


@pytest.mark.parametrize("key", ["refik", "hanim"])
def test_the_cut_gives_back_the_approved_frames(key, tmp_path):
    clips, report = pp.cut(key, finished(key, tmp_path))
    for got, (clip, index) in ((clips["scratchin"][0], ("stand_right", 3)), (clips["scratchin"][3], ("reach_right", 3))):
        want = body(np.asarray(pp.frame(key, clip, index)[0]))
        have = body(got)
        assert abs(have.shape[0] - want.shape[0]) <= 1 and abs(have.shape[1] - want.shape[1]) <= 2, (have.shape, want.shape)
        assert abs(have.sum() / want.sum() - 1) < 0.05
    for r in report:
        assert r["feet"] <= 2, r
        if r["cell"] != 1:
            assert 1 <= r["contact"] <= 5, r


def test_no_cyan_or_magenta_is_left(tmp_path):
    clips, _ = pp.cut("refik", finished("refik", tmp_path))
    for f in clips["scratchin"] + clips["scratch"]:
        px = f[f[..., 3] > 0][:, :3]
        assert not pp.background(px).any()


def test_a_missing_post_is_an_error(tmp_path):
    with pytest.raises(SystemExit, match="found 7"):
        pp.cut("refik", finished("refik", tmp_path, drop_post=5))


def test_an_object_is_cut_to_its_height(tmp_path):
    im = Image.new("RGB", (400, 600), pp.MAGENTA)
    im.paste((180, 120, 60), (150, 50, 250, 550))
    im.save(tmp_path / "o.jpeg", quality=85)
    got = pp.cut_object(tmp_path / "o.jpeg", 130)
    assert got.height == 130 and abs(got.width - 26) <= 1
    a = np.asarray(got)
    assert not pp.background(a[a[..., 3] > 0][:, :3]).any()


@pytest.mark.parametrize("what,clip,index,source", [
    ("feather", "bat", 0, ("stand", 0)), ("feather", "pin", 0, ("stand", 1)), ("post", "scratchin", 0, ("stand", 3))])
@pytest.mark.parametrize("side", ["right", "left"])
def test_the_page_comes_back_as_the_same_cat(tmp_path, what, clip, index, source, side):
    """Fill every cell with the finished cat: the cut must return that cat in its own size, side and place."""
    make = pp.feather_page if what == "feather" else pp.page
    out = make("hanim", tmp_path, side)
    path = tmp_path / f"{pp.file_name('hanim', what, side)}.png"
    im = Image.open(path)
    w, h = im.width // 4, im.height // 2
    for row in range(2):
        done = im.crop((0, row * h if what == "feather" else 0, w, (row + 1) * h if what == "feather" else h))
        for i in range(4):
            im.paste(done, (i * w, row * h))
    im.save(path)
    clips, report = pp.cut("hanim", path, side, what)
    got = clips[clip][index][..., 3] > 0
    want = np.asarray(pp.frame("hanim", f"{source[0]}_{side}", source[1])[0])[..., 3] > 0
    assert abs(int(got.sum()) - int(want.sum())) <= 0.03 * want.sum()
    middle = lambda m: np.where(m)[1].mean() - m.shape[1] / 2
    assert abs(middle(got) - middle(want)) <= 1
    assert all(r["feet"] <= 2 for r in report)
