from dataclasses import dataclass

from anki.config_pb2 import Preferences

from anki_bridge.setting.codec import BOOLEAN, INTEGER, TEXT, enum_codec
from anki_bridge.setting.field import Field

SCHEDULING = Preferences.DESCRIPTOR.fields_by_name["scheduling"].message_type


@dataclass(frozen=True)
class OptionField:
	field: Field
	config_key: str


PREFERENCE_FIELD_LIST = [
	Field("scheduling", "rollover", "scheduling.rollover", INTEGER),
	Field("scheduling", "learn_ahead_secs", "scheduling.learn_ahead_secs", INTEGER),
	Field("scheduling", "time_limit_secs", "reviewing.time_limit_secs", INTEGER),
	Field(
		"scheduling",
		"new_review_mix",
		"scheduling.new_review_mix",
		enum_codec(SCHEDULING.fields_by_name["new_review_mix"].enum_type),
	),
	Field("scheduling", "new_timezone", "scheduling.new_timezone", BOOLEAN),
	Field("scheduling", "day_learn_first", "scheduling.day_learn_first", BOOLEAN),
	Field(
		"scheduling",
		"load_balancer_enabled",
		"reviewing.load_balancer_enabled",
		BOOLEAN,
	),
	Field(
		"scheduling",
		"fsrs_short_term_with_steps_enabled",
		"reviewing.fsrs_short_term_with_steps_enabled",
		BOOLEAN,
	),
	Field(
		"review",
		"hide_audio_play_buttons",
		"reviewing.hide_audio_play_buttons",
		BOOLEAN,
	),
	Field(
		"review",
		"interrupt_audio_when_answering",
		"reviewing.interrupt_audio_when_answering",
		BOOLEAN,
	),
	Field(
		"review",
		"show_remaining_due_counts",
		"reviewing.show_remaining_due_counts",
		BOOLEAN,
	),
	Field(
		"review",
		"show_intervals_on_buttons",
		"reviewing.show_intervals_on_buttons",
		BOOLEAN,
	),
	Field("review", "render_latex", "editing.render_latex", BOOLEAN),
	Field(
		"editing",
		"adding_defaults_to_current_deck",
		"editing.adding_defaults_to_current_deck",
		BOOLEAN,
	),
	Field("editing", "paste_images_as_png", "editing.paste_images_as_png", BOOLEAN),
	Field(
		"editing",
		"paste_strips_formatting",
		"editing.paste_strips_formatting",
		BOOLEAN,
	),
	Field("browsing", "default_search_text", "editing.default_search_text", TEXT),
	Field(
		"browsing",
		"ignore_accents_in_search",
		"editing.ignore_accents_in_search",
		BOOLEAN,
	),
	Field("backup", "daily", "backups.daily", INTEGER),
	Field("backup", "weekly", "backups.weekly", INTEGER),
	Field("backup", "monthly", "backups.monthly", INTEGER),
	Field("backup", "minimum_interval_mins", "backups.minimum_interval_mins", INTEGER),
]

OPTION_FIELD_LIST = [
	OptionField(Field("scheduling", "fsrs", "fsrs", BOOLEAN), "fsrs"),
	OptionField(
		Field("scheduling", "fsrs_health_check", "fsrs_health_check", BOOLEAN),
		"fsrsHealthCheck",
	),
	OptionField(
		Field("scheduling", "fsrs_legacy_evaluate", "fsrs_legacy_evaluate", BOOLEAN),
		"fsrsLegacyEvaluate",
	),
	OptionField(
		Field(
			"scheduling",
			"new_cards_ignore_review_limit",
			"new_cards_ignore_review_limit",
			BOOLEAN,
		),
		"newCardsIgnoreReviewLimit",
	),
	OptionField(
		Field(
			"scheduling",
			"apply_all_parent_limits",
			"apply_all_parent_limits",
			BOOLEAN,
		),
		"applyAllParentLimits",
	),
	OptionField(
		Field("scheduling", "card_state_customizer", "card_state_customizer", TEXT),
		"cardStateCustomizer",
	),
]

PREFERENCE_BY_PATH = {
	(field.section, field.key): field for field in PREFERENCE_FIELD_LIST
}
OPTION_BY_PATH = {
	(option.field.section, option.field.key): option for option in OPTION_FIELD_LIST
}
OPTION_FIELD_BY_PATH = {path: option.field for path, option in OPTION_BY_PATH.items()}
