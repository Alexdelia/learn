from typing import TYPE_CHECKING

from anki_bridge.desktop.place import DesktopPlace

if TYPE_CHECKING:
	from pathlib import Path

PROFILE = "Main \u00e9"


def place_at(root: Path) -> DesktopPlace:
	return DesktopPlace(
		user_files=_user_files(root),
		pid_file=root / "anki.pid",
		base_file=root / "learn" / "desktop-base.json",
		proc_root=root / "proc",
	)


def settings_file(root: Path) -> Path:
	return _user_files(root) / f"settings_{PROFILE}.json"


def _user_files(root: Path) -> Path:
	return root / "user_files" / "onigiri"
