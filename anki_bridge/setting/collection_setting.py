from dataclasses import dataclass
from typing import TYPE_CHECKING

from anki.decks import DeckId

from anki_bridge.setting.collection_section import (
	OPTION_BY_PATH,
	OPTION_FIELD_BY_PATH,
	OPTION_FIELD_LIST,
	PREFERENCE_BY_PATH,
	PREFERENCE_FIELD_LIST,
)
from anki_bridge.setting.field import (
	encode_section_map,
	read_section_map,
	write_encoded,
)

if TYPE_CHECKING:
	from anki.collection import Collection

	from anki_bridge.setting.field import EncodedFieldList
	from anki_bridge.setting.setting_path import SectionMap

DEFAULT_DECK_ID = DeckId(1)
OWNER = "collection"


@dataclass(frozen=True)
class CollectionChange:
	preference_list: EncodedFieldList
	option_list: EncodedFieldList


def read_collection(collection: Collection) -> dict[str, dict[str, object]]:
	result = read_section_map(collection.get_preferences(), PREFERENCE_FIELD_LIST)
	option = collection.decks.get_deck_configs_for_update(DEFAULT_DECK_ID)
	option_map = read_section_map(option, [item.field for item in OPTION_FIELD_LIST])
	for section, key_value in option_map.items():
		result.setdefault(section, {}).update(key_value)
	return result


def prepare_collection(section_map: SectionMap) -> CollectionChange:
	preference_part, option_part = _partition(section_map)
	return CollectionChange(
		encode_section_map(PREFERENCE_BY_PATH, preference_part, OWNER),
		encode_section_map(OPTION_FIELD_BY_PATH, option_part, OWNER),
	)


def write_collection(collection: Collection, change: CollectionChange) -> None:
	preference = collection.get_preferences()
	write_encoded(preference, change.preference_list)
	collection.set_preferences(preference)
	for field, encoded in change.option_list:
		config_key = OPTION_BY_PATH[(field.section, field.key)].config_key
		collection.set_config(config_key, encoded)


def _partition(section_map: SectionMap) -> tuple[SectionMap, SectionMap]:
	preference_part: dict[str, dict[str, object]] = {}
	option_part: dict[str, dict[str, object]] = {}
	for section, key_value in section_map.items():
		for key, value in key_value.items():
			part = option_part if (section, key) in OPTION_BY_PATH else preference_part
			part.setdefault(section, {})[key] = value
	return preference_part, option_part
