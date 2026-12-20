from pathlib import Path

from anki_bridge.desktop.place import DesktopPlace, desktop_place


def test_both_variables_give_both_paths(tmp_path: Path) -> None:
	environ = {
		"ANKI_NIX_ONIGIRI_USER_FILES": "/data/user_files/onigiri",
		"ANKI_NIX_PID_FILE": "/data/anki.pid",
	}
	assert desktop_place(environ, tmp_path) == DesktopPlace(
		user_files=Path("/data/user_files/onigiri"),
		pid_file=Path("/data/anki.pid"),
		base_file=tmp_path / "desktop-base.json",
		proc_root=Path("/proc"),
	)


def test_unset_or_empty_variables_give_none(tmp_path: Path) -> None:
	place = desktop_place({"ANKI_NIX_PID_FILE": ""}, tmp_path)
	assert place.user_files is None
	assert place.pid_file is None
