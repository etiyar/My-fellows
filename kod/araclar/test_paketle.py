import json
import sys
from pathlib import Path

import pytest
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
import paketle  # noqa: E402

KEDILER = ("hanim", "refik")


def test_zemin_hizi_synthetic():
    # 3 piksel/kare sola kayan 1 piksellik ayak, 100 ms kare: 30 piksel/sn
    fw, n, g = 15, 5, 14
    img = Image.new("RGBA", (fw * n, 16), (0, 0, 0, 0))
    for i in range(n):
        img.putpixel((i * fw + (12 - 3 * i) % fw, g), (255, 255, 255, 255))
    assert paketle.zemin_hizi(img, fw, g, 100, "right") == 30.0


@pytest.fixture(scope="module", autouse=True)
def uret():
    paketle.main()


def runtime(kedi):
    p = paketle.KEDILER / kedi / "paketler" / "temel"
    return p, json.loads((p / "runtime.json").read_text(encoding="utf-8"))["clips"]


@pytest.mark.parametrize("kedi", KEDILER)
def test_frame_count_matches_width(kedi):
    p, clips = runtime(kedi)
    for ad, c in clips.items():
        w, h = Image.open(p / c["sheet"]).size
        assert w % c["frame_w"] == 0, ad
        assert c["frame_count"] == w // c["frame_w"], ad
        assert h == c["frame_h"], ad


@pytest.mark.parametrize("kedi", KEDILER)
def test_all_clips_present(kedi):
    _, clips = runtime(kedi)
    assert set(clips) == set(paketle.KLIPLER)
