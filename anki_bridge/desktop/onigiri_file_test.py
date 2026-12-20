import json
from dataclasses import replace
from typing import TYPE_CHECKING

import pytest

from anki_bridge.desktop.onigiri_file import read_onigiri_file, write_onigiri_file
from anki_bridge.test_support.desktop_place import PROFILE, place_at, settings_file

if TYPE_CHECKING:
	from pathlib import Path

	from anki_bridge.desktop.place import DesktopPlace

STORED = {
	"a": 1,
	"b": {"c": None, "d": [1, None]},
	"e": None,
	"window_settings": {},
	"ankiweb_sync_layout": True,
}


def place_with(tmp_path: Path, stored: object) -> DesktopPlace:
	place = place_at(tmp_path)
	path = settings_file(tmp_path)
	path.parent.mkdir(parents=True)
	path.write_text(json.dumps(stored), encoding="utf-8")
	return place


def stored_of(tmp_path: Path) -> object:
	return json.loads(settings_file(tmp_path).read_text(encoding="utf-8"))


def test_read_drops_nulls_and_host_local_keys(tmp_path: Path) -> None:
	place = place_with(tmp_path, STORED)
	assert read_onigiri_file(place, PROFILE) == ("ready", {"a": 1, "b": {"d": [1]}})


def test_missing_file_reads_missing(tmp_path: Path) -> None:
	assert read_onigiri_file(place_at(tmp_path), PROFILE) == ("missing", {})


def test_onigiri_ankiweb_sync_on_reads_onigiri_sync(tmp_path: Path) -> None:
	place = place_with(tmp_path, {"a": 1, "ankiweb_sync_enabled": True})
	assert read_onigiri_file(place, PROFILE) == ("onigiriSync", {})


def test_invalid_json_names_path_and_leaves_file(tmp_path: Path) -> None:
	place = place_at(tmp_path)
	path = settings_file(tmp_path)
	path.parent.mkdir(parents=True)
	path.write_bytes(b'{"a": 1,')
	with pytest.raises(
		ValueError, match=r"settings_Main \u00e9\.json is no valid JSON"
	):
		read_onigiri_file(place, PROFILE)
	assert path.read_bytes() == b'{"a": 1,'


def test_write_merges_change_and_keeps_other_keys(tmp_path: Path) -> None:
	place = place_with(tmp_path, {"a": 1, "window_settings": {"w": 1}})
	write_onigiri_file(place, PROFILE, {"a": None, "f": 2})
	assert stored_of(tmp_path) == {"window_settings": {"w": 1}, "f": 2}


def test_write_creates_missing_file_and_folder(tmp_path: Path) -> None:
	place = place_at(tmp_path)
	write_onigiri_file(place, PROFILE, {"theme": "vity"})
	assert stored_of(tmp_path) == {"theme": "vity"}


def test_write_of_host_local_key_is_refused(tmp_path: Path) -> None:
	place = place_at(tmp_path)
	with pytest.raises(ValueError, match="host-local Onigiri key: window_settings"):
		write_onigiri_file(place, PROFILE, {"window_settings": 1})
	assert not settings_file(tmp_path).exists()


def test_empty_change_leaves_existing_file_untouched(tmp_path: Path) -> None:
	place = place_with(tmp_path, {"a": 1})
	path = settings_file(tmp_path)
	before = path.stat().st_mtime_ns
	write_onigiri_file(place, PROFILE, {})
	assert path.stat().st_mtime_ns == before


def test_empty_change_on_missing_file_creates_empty_object(tmp_path: Path) -> None:
	place = place_at(tmp_path)
	write_onigiri_file(place, PROFILE, {})
	assert stored_of(tmp_path) == {}


def test_unset_user_files_names_variable_and_dev_shell(tmp_path: Path) -> None:
	place = replace(place_at(tmp_path), user_files=None)
	with pytest.raises(ValueError, match=r"ANKI_NIX_ONIGIRI_USER_FILES.*dev shell"):
		read_onigiri_file(place, PROFILE)
