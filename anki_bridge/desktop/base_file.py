from typing import TYPE_CHECKING

from anki_bridge.desktop.json_file import read_json, write_json

if TYPE_CHECKING:
	from collections.abc import Mapping
	from pathlib import Path

	from anki_bridge.desktop.place import DesktopPlace


def read_base(place: DesktopPlace, profile: str) -> dict[str, object] | None:
	section = _read_every_profile(place.base_file).get(profile)
	return dict(section) if isinstance(section, dict) else None


def write_base(place: DesktopPlace, profile: str, base: Mapping[str, object]) -> None:
	every_profile = _read_every_profile(place.base_file)
	every_profile[profile] = dict(base)
	write_json(place.base_file, every_profile)


def _read_every_profile(path: Path) -> dict[str, object]:
	return read_json(path) if path.is_file() else {}
