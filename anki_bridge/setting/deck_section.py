from anki.deck_config_pb2 import DeckConfig

from anki_bridge.setting.codec import (
	BOOLEAN,
	DURATION_LIST,
	FLOAT32,
	FLOAT32_LIST,
	INTEGER,
	TEXT,
	Codec,
	enum_codec,
)
from anki_bridge.setting.field import Field

CONFIG_FIELD = DeckConfig.Config.DESCRIPTOR.fields_by_name


def _enum(name: str, alias: dict[str, str] | None = None) -> Codec:
	return enum_codec(CONFIG_FIELD[name].enum_type, alias)


PRESET_FIELD_LIST = [
	Field("daily_limit", "new_per_day", "new_per_day", INTEGER),
	Field("daily_limit", "review_per_day", "reviews_per_day", INTEGER),
	Field("daily_limit", "new_per_day_minimum", "new_per_day_minimum", INTEGER),
	Field("new_card", "learning_step", "learn_steps", DURATION_LIST),
	Field("new_card", "graduating_interval", "graduating_interval_good", INTEGER),
	Field("new_card", "easy_interval", "graduating_interval_easy", INTEGER),
	Field(
		"new_card",
		"insertion_order",
		"new_card_insert_order",
		_enum("new_card_insert_order"),
	),
	Field("lapse", "relearning_step", "relearn_steps", DURATION_LIST),
	Field("lapse", "minimum_interval", "minimum_lapse_interval", INTEGER),
	Field("lapse", "leech_threshold", "leech_threshold", INTEGER),
	Field(
		"lapse",
		"leech_action",
		"leech_action",
		_enum("leech_action", {"tag_only": "tag"}),
	),
	Field(
		"display_order",
		"new_gather_priority",
		"new_card_gather_priority",
		_enum("new_card_gather_priority"),
	),
	Field(
		"display_order",
		"new_sort_order",
		"new_card_sort_order",
		_enum("new_card_sort_order"),
	),
	Field("display_order", "new_review_mix", "new_mix", _enum("new_mix")),
	Field(
		"display_order",
		"interday_learning_mix",
		"interday_learning_mix",
		_enum("interday_learning_mix"),
	),
	Field("display_order", "review_sort_order", "review_order", _enum("review_order")),
	Field("fsrs", "desired_retention", "desired_retention", FLOAT32),
	Field("fsrs", "weight", "fsrs_params_6", FLOAT32_LIST),
	Field("fsrs", "historical_retention", "historical_retention", FLOAT32),
	Field("fsrs", "ignore_before_date", "ignore_revlogs_before_date", TEXT),
	Field("fsrs", "param_search", "param_search", TEXT),
	Field("burying", "bury_new", "bury_new", BOOLEAN),
	Field("burying", "bury_review", "bury_reviews", BOOLEAN),
	Field("burying", "bury_interday", "bury_interday_learning", BOOLEAN),
	Field("audio", "disable_autoplay", "disable_autoplay", BOOLEAN),
	Field("audio", "wait_for_audio", "wait_for_audio", BOOLEAN),
	Field(
		"audio",
		"skip_question_when_replaying_answer",
		"skip_question_when_replaying_answer",
		BOOLEAN,
	),
	Field("timer", "maximum_answer_secs", "cap_answer_time_to_secs", INTEGER),
	Field("timer", "show_timer", "show_timer", BOOLEAN),
	Field("timer", "stop_timer_on_answer", "stop_timer_on_answer", BOOLEAN),
	Field(
		"auto_advance", "seconds_to_show_question", "seconds_to_show_question", FLOAT32
	),
	Field("auto_advance", "seconds_to_show_answer", "seconds_to_show_answer", FLOAT32),
	Field(
		"auto_advance", "question_action", "question_action", _enum("question_action")
	),
	Field("auto_advance", "answer_action", "answer_action", _enum("answer_action")),
	Field("easy_day", "percentage", "easy_days_percentages", FLOAT32_LIST),
	Field("advanced", "maximum_interval", "maximum_review_interval", INTEGER),
	Field("advanced", "starting_ease", "initial_ease", FLOAT32),
	Field("advanced", "easy_bonus", "easy_multiplier", FLOAT32),
	Field("advanced", "interval_modifier", "interval_multiplier", FLOAT32),
	Field("advanced", "hard_interval", "hard_multiplier", FLOAT32),
	Field("advanced", "new_interval", "lapse_multiplier", FLOAT32),
]

LIMIT_FIELD_LIST = [
	Field("daily_limit", "this_deck_new_per_day", "new", INTEGER, optional=True),
	Field("daily_limit", "this_deck_review_per_day", "review", INTEGER, optional=True),
	Field(
		"fsrs",
		"this_deck_desired_retention",
		"desired_retention",
		FLOAT32,
		optional=True,
	),
]

PRESET_BY_PATH = {(field.section, field.key): field for field in PRESET_FIELD_LIST}
LIMIT_BY_PATH = {(field.section, field.key): field for field in LIMIT_FIELD_LIST}
