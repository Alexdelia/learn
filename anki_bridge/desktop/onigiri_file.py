from typing import TYPE_CHECKING

from anki_bridge.desktop.json_file import read_json, write_json
from anki_bridge.desktop.nested_null import drop_nested_null
from anki_bridge.desktop.place import USER_FILE_VARIABLE

if TYPE_CHECKING:
	from collections.abc import Mapping
	from pathlib import Path

	from anki_bridge.desktop.place import DesktopPlace

HOST_LOCAL_KEY = frozenset(
	{"settings_complexity", "settings_sidebar_collapsed", "window_settings"}
)
HOST_LOCAL_PREFIX = "ankiweb_sync_"
ONIGIRI_SYNC_KEY = "ankiweb_sync_enabled"


def read_onigiri_file(
	place: DesktopPlace, profile: str
) -> tuple[str, dict[str, object]]:
	path = _settings_path(place, profile)
	if not path.is_file():
		return "missing", {}
	stored = read_json(path)
	if stored.get(ONIGIRI_SYNC_KEY):
		return "onigiriSync", {}
	return "ready", {
		key: drop_nested_null(value)
		for key, value in stored.items()
		if value is not None and not _is_host_local(key)
	}


def write_onigiri_file(
	place: DesktopPlace, profile: str, change: Mapping[str, object]
) -> None:
	host_local = sorted(key for key in change if _is_host_local(key))
	if host_local:
		message = f"host-local Onigiri key: {', '.join(host_local)}"
		raise ValueError(message)
	path = _settings_path(place, profile)
	exists = path.is_file()
	if exists and not change:
		return
	stored = read_json(path) if exists else {}
	for key, value in change.items():
		if value is None:
			stored.pop(key, None)
		else:
			stored[key] = value
	write_json(path, stored)


def _is_host_local(key: str) -> bool:
	return key in HOST_LOCAL_KEY or key.startswith(HOST_LOCAL_PREFIX)


def _settings_path(place: DesktopPlace, profile: str) -> Path:
	if place.user_files is None:
		message = f"{USER_FILE_VARIABLE} is unset: run learn from the dev shell"
		raise ValueError(message)
	return place.user_files / f"settings_{profile}.json"
