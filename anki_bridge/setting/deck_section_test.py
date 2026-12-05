from anki.deck_config_pb2 import DeckConfig, DeckConfigsForUpdate

from anki_bridge.setting.deck_section import LIMIT_FIELD_LIST, PRESET_FIELD_LIST
from anki_bridge.setting.excluded import EXCLUDED_FIELD

CONFIG = DeckConfig.Config.DESCRIPTOR
LIMIT = DeckConfigsForUpdate.CurrentDeck.Limits.DESCRIPTOR


def test_every_preset_field_mapped_or_excluded() -> None:
	existing = {f"{CONFIG.full_name}.{field.name}" for field in CONFIG.fields}
	mapped = {f"{CONFIG.full_name}.{field.name}" for field in PRESET_FIELD_LIST}
	excluded = {
		name for name in EXCLUDED_FIELD if name.rpartition(".")[0] == CONFIG.full_name
	}
	assert mapped | excluded == existing
	assert not mapped & excluded


def test_every_deck_limit_field_mapped_or_excluded() -> None:
	existing = {f"{LIMIT.full_name}.{field.name}" for field in LIMIT.fields}
	mapped = {f"{LIMIT.full_name}.{field.name}" for field in LIMIT_FIELD_LIST}
	excluded = {
		name for name in EXCLUDED_FIELD if name.rpartition(".")[0] == LIMIT.full_name
	}
	assert mapped | excluded == existing
	assert not mapped & excluded


def test_preset_path_is_unique() -> None:
	path_list = [
		(field.section, field.key) for field in PRESET_FIELD_LIST + LIMIT_FIELD_LIST
	]
	assert len(path_list) == len(set(path_list))


def test_preset_section_follow_deck_options_headings() -> None:
	assert {field.section for field in PRESET_FIELD_LIST + LIMIT_FIELD_LIST} == {
		"daily_limit",
		"new_card",
		"lapse",
		"display_order",
		"fsrs",
		"burying",
		"audio",
		"timer",
		"auto_advance",
		"easy_day",
		"advanced",
	}
