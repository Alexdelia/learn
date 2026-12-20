from typing import TYPE_CHECKING

from anki_bridge.desktop.base_file import read_base, write_base
from anki_bridge.test_support.desktop_place import place_at

if TYPE_CHECKING:
	from pathlib import Path


def test_missing_file_reads_none(tmp_path: Path) -> None:
	assert read_base(place_at(tmp_path), "p1") is None


def test_each_profile_keeps_its_own_section(tmp_path: Path) -> None:
	place = place_at(tmp_path)
	write_base(place, "p1", {"theme": "vity"})
	write_base(place, "p2", {"theme": "other"})
	assert read_base(place, "p1") == {"theme": "vity"}
	assert read_base(place, "p2") == {"theme": "other"}
	assert read_base(place, "p3") is None
