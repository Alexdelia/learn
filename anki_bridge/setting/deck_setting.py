from dataclasses import dataclass
from typing import TYPE_CHECKING

from anki_bridge.setting.deck_section import (
	LIMIT_BY_PATH,
	LIMIT_FIELD_LIST,
	PRESET_BY_PATH,
	PRESET_FIELD_LIST,
)
from anki_bridge.setting.field import (
	encode_section_map,
	read_section_map,
	write_encoded,
)
from anki_bridge.setting.preset import (
	deck_limit,
	own_preset,
	preset_moved_off,
	save_preset,
)
from anki_bridge.setting.setting_path import folder_of_deck

if TYPE_CHECKING:
	from anki.collection import Collection
	from anki.decks import DeckId

	from anki_bridge.setting.field import EncodedFieldList, Field
	from anki_bridge.setting.setting_path import SectionMap


DECK_BY_PATH = PRESET_BY_PATH | LIMIT_BY_PATH


@dataclass(frozen=True)
class DeckChange:
	deck_name: str
	preset_list: EncodedFieldList
	limit_list: EncodedFieldList


def read_deck(collection: Collection, deck_name: str) -> dict[str, dict[str, object]]:
	deck_id = deck_id_of(collection, deck_name)
	preset = own_preset(collection, deck_id, deck_name)
	result = read_section_map(preset.config, PRESET_FIELD_LIST)
	limit_map = read_section_map(deck_limit(collection, deck_id), LIMIT_FIELD_LIST)
	for section, key_value in limit_map.items():
		result.setdefault(section, {}).update(key_value)
	return result


def preset_to_leave(collection: Collection, deck_name: str) -> str | None:
	deck_id = deck_id_of(collection, deck_name)
	return preset_moved_off(collection, deck_id, deck_name)


def prepare_deck(
	collection: Collection, deck_name: str, section_map: SectionMap
) -> DeckChange:
	owner = f"deck/{folder_of_deck(deck_name)}"
	deck_id_of(collection, deck_name)
	encoded_list = encode_section_map(DECK_BY_PATH, section_map, owner)
	return DeckChange(
		deck_name,
		[item for item in encoded_list if _path(item) not in LIMIT_BY_PATH],
		[item for item in encoded_list if _path(item) in LIMIT_BY_PATH],
	)


def write_deck(collection: Collection, change: DeckChange) -> None:
	deck_id = deck_id_of(collection, change.deck_name)
	preset = own_preset(collection, deck_id, change.deck_name)
	limit = deck_limit(collection, deck_id)
	write_encoded(preset.config, change.preset_list)
	write_encoded(limit, change.limit_list)
	save_preset(collection, deck_id, preset, limit)


def _path(encoded: tuple[Field, object]) -> tuple[str, str]:
	return encoded[0].section, encoded[0].key


def deck_id_of(collection: Collection, deck_name: str) -> DeckId:
	deck_id = collection.decks.id_for_name(deck_name)
	if deck_id is None:
		message = f"unknown deck: {deck_name}"
		raise ValueError(message)
	return deck_id
