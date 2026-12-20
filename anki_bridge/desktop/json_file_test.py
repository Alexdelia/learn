from typing import TYPE_CHECKING

import pytest

from anki_bridge.desktop.json_file import read_json, write_json

if TYPE_CHECKING:
	from pathlib import Path


def test_write_then_read_round_trips_under_missing_parent(tmp_path: Path) -> None:
	path = tmp_path / "a" / "b.json"
	write_json(path, {"theme": "vity", "name": "\u00e9"})
	assert read_json(path) == {"theme": "vity", "name": "\u00e9"}
	assert "\u00e9" in path.read_text(encoding="utf-8")
	assert [entry.name for entry in path.parent.iterdir()] == ["b.json"]


def test_invalid_json_names_the_path(tmp_path: Path) -> None:
	path = tmp_path / "broken.json"
	path.write_text("{", encoding="utf-8")
	with pytest.raises(ValueError, match=r"broken\.json is no valid JSON"):
		read_json(path)


def test_top_level_non_object_names_the_path(tmp_path: Path) -> None:
	path = tmp_path / "list.json"
	path.write_text("[1]", encoding="utf-8")
	with pytest.raises(TypeError, match=r"list\.json holds no JSON object"):
		read_json(path)
