import json
from typing import TYPE_CHECKING

from anki_bridge.action.desktop import get_desktop_setting, set_desktop_setting
from anki_bridge.desktop.base_file import read_base, write_base
from anki_bridge.test_support.desktop_place import PROFILE, place_at, settings_file

if TYPE_CHECKING:
	from pathlib import Path

	from anki.collection import Collection

	from anki_bridge.desktop.place import DesktopPlace

PID = "4242"


def start_anki(place: DesktopPlace) -> None:
	assert place.pid_file is not None
	place.pid_file.write_text(PID, encoding="utf-8")
	process = place.proc_root / PID
	process.mkdir(parents=True)
	(process / "cmdline").write_bytes(b"anki\0")


def write_settings(tmp_path: Path, text: str) -> Path:
	path = settings_file(tmp_path)
	path.parent.mkdir(parents=True)
	path.write_text(text, encoding="utf-8")
	return path


def test_running_anki_skips_the_settings_file(
	tmp_path: Path, collection: Collection
) -> None:
	place = place_at(tmp_path)
	start_anki(place)
	write_settings(tmp_path, "{")
	write_base(place, PROFILE, {"a": 1})
	assert get_desktop_setting(place, collection, {"profile": PROFILE}) == {
		"state": "running",
		"setting": {},
		"base": {"a": 1},
	}


def test_closed_anki_reads_state_setting_and_base(
	tmp_path: Path, collection: Collection
) -> None:
	place = place_at(tmp_path)
	write_settings(tmp_path, '{"theme": "vity"}')
	assert get_desktop_setting(place, collection, {"profile": PROFILE}) == {
		"state": "ready",
		"setting": {"theme": "vity"},
		"base": None,
	}


def test_empty_change_keeps_file_and_writes_base(
	tmp_path: Path, collection: Collection
) -> None:
	place = place_at(tmp_path)
	path = write_settings(tmp_path, '{"theme": "vity"}')
	before = path.stat().st_mtime_ns
	params: dict[str, object] = {
		"profile": PROFILE,
		"change": {},
		"base": {"theme": "vity"},
	}
	assert set_desktop_setting(place, collection, params) is None
	assert path.stat().st_mtime_ns == before
	assert read_base(place, PROFILE) == {"theme": "vity"}


def test_empty_change_on_missing_file_creates_it(
	tmp_path: Path, collection: Collection
) -> None:
	place = place_at(tmp_path)
	params: dict[str, object] = {"profile": PROFILE, "change": {}, "base": {}}
	set_desktop_setting(place, collection, params)
	assert json.loads(settings_file(tmp_path).read_text(encoding="utf-8")) == {}
	assert read_base(place, PROFILE) == {}
