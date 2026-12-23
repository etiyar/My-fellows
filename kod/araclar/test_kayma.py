"""Hicbir gomulu karakter klip degisince yana sicramaz (kayma.py)."""
import pytest

import kayma

KARAKTERLER = sorted(p.parents[2] for p in (kayma.KOK / "kediler").glob("*/paketler/temel/runtime.json"))


@pytest.mark.parametrize("klasor", KARAKTERLER, ids=lambda p: p.name)
def test_karakter_sicramaz(klasor):
    assert kayma.sapmalar(klasor) == []
