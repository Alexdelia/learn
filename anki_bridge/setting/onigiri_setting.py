from typing import TYPE_CHECKING

from anki_bridge.setting.onigiri_key import is_synced

if TYPE_CHECKING:
	from collections.abc import Mapping

	from anki.collection import Collection

SECTION = "onigiri"


def read_onigiri(collection: Collection) -> dict[str, object]:
	return {
		key: value for key, value in collection.all_config().items() if is_synced(key)
	}


def prepare_onigiri(change: Mapping[str, object]) -> dict[str, object]:
	for key in change:
		if not is_synced(key):
			message = f"not an Onigiri key: collection/{SECTION}/{key}"
			raise ValueError(message)
	return dict(change)


def write_onigiri(collection: Collection, change: Mapping[str, object]) -> None:
	for key, value in change.items():
		if value is None:
			collection.remove_config(key)
		else:
			collection.set_config(key, value)
