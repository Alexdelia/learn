from typing import TYPE_CHECKING, cast

from anki_bridge.desktop.base_file import read_base, write_base
from anki_bridge.desktop.onigiri_file import read_onigiri_file, write_onigiri_file
from anki_bridge.desktop.running import desktop_running

if TYPE_CHECKING:
	from collections.abc import Mapping

	from anki.collection import Collection

	from anki_bridge.desktop.place import DesktopPlace

RUNNING = "running"


def get_desktop_setting(
	place: DesktopPlace, _collection: Collection, params: dict[str, object]
) -> dict[str, object]:
	profile = str(params["profile"])
	base = read_base(place, profile)
	if desktop_running(place):
		return {"state": RUNNING, "setting": {}, "base": base}
	state, setting = read_onigiri_file(place, profile)
	return {"state": state, "setting": setting, "base": base}


def set_desktop_setting(
	place: DesktopPlace, _collection: Collection, params: dict[str, object]
) -> None:
	profile = str(params["profile"])
	write_onigiri_file(place, profile, cast("Mapping[str, object]", params["change"]))
	write_base(place, profile, cast("Mapping[str, object]", params["base"]))
