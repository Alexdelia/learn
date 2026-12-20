from typing import TYPE_CHECKING, cast

from anki_bridge.setting.collection_setting import (
	prepare_collection,
	read_collection,
	write_collection,
)
from anki_bridge.setting.deck_setting import (
	prepare_deck,
	preset_to_leave,
	read_deck,
	write_deck,
)
from anki_bridge.setting.fsrs_fit import optimize_deck
from anki_bridge.setting.onigiri_setting import (
	SECTION,
	prepare_onigiri,
	read_onigiri,
	write_onigiri,
)
from anki_bridge.setting.setting_path import folder_of_deck, split_setting

if TYPE_CHECKING:
	from anki.collection import Collection

	from anki_bridge.setting.setting_path import SectionMap


def get_settings(
	collection: Collection, params: dict[str, object]
) -> dict[str, object]:
	deck_list = cast("list[str]", params["deckList"])
	moved_back = [
		{"deck": deck_name, "preset": preset}
		for deck_name in deck_list
		if (preset := preset_to_leave(collection, deck_name)) is not None
	]
	return {"settings": _read_settings(collection, deck_list), "movedBack": moved_back}


def _read_settings(
	collection: Collection, deck_list: list[str]
) -> dict[str, dict[str, object]]:
	result = {
		f"collection/{section}": key_value
		for section, key_value in read_collection(collection).items()
	}
	onigiri = read_onigiri(collection)
	if onigiri:
		result[f"collection/{SECTION}"] = onigiri
	for deck_name in deck_list:
		folder = folder_of_deck(deck_name)
		for section, key_value in read_deck(collection, deck_name).items():
			result[f"deck/{folder}/{section}"] = key_value
	return result


def set_settings(collection: Collection, params: dict[str, object]) -> None:
	deck_list = cast("list[str]", params["deckList"])
	collection_map, deck_map = split_setting(cast("SectionMap", params["settings"]))
	onigiri_change = prepare_onigiri(collection_map.pop(SECTION, {}))
	for deck_name in deck_map:
		if deck_name not in deck_list:
			message = f"deck not in deckList: {deck_name}"
			raise ValueError(message)
	deck_change_list = [
		prepare_deck(collection, deck_name, deck_map.get(deck_name, {}))
		for deck_name in deck_list
	]
	collection_change = prepare_collection(collection_map)
	for deck_change in deck_change_list:
		write_deck(collection, deck_change)
	write_collection(collection, collection_change)
	write_onigiri(collection, onigiri_change)


def optimize_fsrs(
	collection: Collection, params: dict[str, object]
) -> dict[str, object]:
	return optimize_deck(collection, str(params["deck"]))
