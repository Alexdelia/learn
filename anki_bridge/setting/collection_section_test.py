from anki.config_pb2 import Preferences
from anki.deck_config_pb2 import DeckConfigsForUpdate

from anki_bridge.setting.collection_section import (
	OPTION_FIELD_LIST,
	PREFERENCE_FIELD_LIST,
)
from anki_bridge.setting.excluded import EXCLUDED_FIELD

PREFERENCE = Preferences.DESCRIPTOR
OPTION = DeckConfigsForUpdate.DESCRIPTOR


def preference_full_name(name: str) -> str:
	group, leaf = name.split(".")
	return f"{PREFERENCE.fields_by_name[group].message_type.full_name}.{leaf}"


def test_every_preference_field_mapped_or_excluded() -> None:
	existing = {
		f"{group.message_type.full_name}.{field.name}"
		for group in PREFERENCE.fields
		for field in group.message_type.fields
	}
	mapped = {preference_full_name(field.name) for field in PREFERENCE_FIELD_LIST}
	excluded = {
		name
		for name in EXCLUDED_FIELD
		if name.rpartition(".")[0].startswith(PREFERENCE.full_name)
	}
	assert mapped | excluded == existing
	assert not mapped & excluded


def test_every_deck_option_page_field_mapped_or_excluded() -> None:
	existing = {f"{OPTION.full_name}.{field.name}" for field in OPTION.fields}
	mapped = {f"{OPTION.full_name}.{option.field.name}" for option in OPTION_FIELD_LIST}
	excluded = {
		name for name in EXCLUDED_FIELD if name.rpartition(".")[0] == OPTION.full_name
	}
	assert mapped | excluded == existing
	assert not mapped & excluded


def test_collection_path_is_unique() -> None:
	path_list = [(field.section, field.key) for field in PREFERENCE_FIELD_LIST] + [
		(option.field.section, option.field.key) for option in OPTION_FIELD_LIST
	]
	assert len(path_list) == len(set(path_list))


def test_collection_section_follow_preferences_headings() -> None:
	section_set = {field.section for field in PREFERENCE_FIELD_LIST} | {
		option.field.section for option in OPTION_FIELD_LIST
	}
	assert section_set == {"scheduling", "review", "editing", "browsing", "backup"}


def test_every_excluded_field_has_a_reason() -> None:
	assert all(reason.strip() for reason in EXCLUDED_FIELD.values())
