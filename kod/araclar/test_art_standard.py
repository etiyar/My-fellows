import sys
from pathlib import Path

import pytest
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
import art_standard as st
import new_pet
import prop_page


@pytest.mark.parametrize("pet", ["hanim", "refik", "bal"])
def test_the_pets_own_clips_pass_and_a_blurred_copy_does_not(pet):
    ref = st.approved(pet)
    frame = st.pack_frames(pet, "walk_right")[0]
    assert not st.problems([frame], ref)
    w, h = frame.size
    soft = frame.convert("RGBa").resize((w // 2, h // 2), Image.BOX).resize((w, h), Image.BILINEAR).convert("RGBA")
    soft.putalpha(soft.getchannel("A").point(lambda v: 255 if v > 127 else 0))
    assert any("soft" in p for p in st.problems([soft], ref))


def test_a_small_picture_is_refused(tmp_path):
    Image.new("RGB", (1343, 756)).save(tmp_path / "copied.png")
    Image.new("RGB", (2304, 1296)).save(tmp_path / "download.png")
    assert "Download" in st.picture_problem(tmp_path / "copied.png", 760)
    assert st.picture_problem(tmp_path / "download.png", 760) is None
    with pytest.raises(SystemExit, match="too small"):
        prop_page.main(["cut", "refik", str(tmp_path / "copied.png")])


def test_every_request_uses_the_one_style_text():
    for text in (new_pet.KLIP_KOMUTU, new_pet.KIMLIK_KOMUTU, new_pet.PAKET_KOMUTU, new_pet.ACILAR_KOMUTU, new_pet.TEK_SAYFA, new_pet.KIMLIK_SAYFASI):
        assert "{stil}" in text and "anti-aliasing" not in text
    assert "{style}" in prop_page.MESSAGE and "{style}" in prop_page.POST_MESSAGE
