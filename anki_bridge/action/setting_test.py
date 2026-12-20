from typing import TYPE_CHECKING, cast

import pytest

from anki_bridge.action.setting import get_settings, optimize_fsrs, set_settings

if TYPE_CHECKING:
	from collections.abc import Mapping

	from anki.collection import Collection
	from anki.decks import DeckId

DECK = "learn::chemistry"
FOLDER = "deck/chemistry"
DEFAULT_NEW_PER_DAY = 20
DEFAULT_REVIEW_PER_DAY = 200
DEFAULT_ROLLOVER = 4
PARENT_NEW_PER_DAY = 55
THIS_DECK_NEW_PER_DAY = 15
THIS_DECK_RETENTION = 0.75
CLONED_NEW_PER_DAY = 33
NAMED_NEW_PER_DAY = 44
WHOLE_FLOAT_NEW_PER_DAY = 12
SINGLE_BACKUP = 2
LATER_NEW_PER_DAY = 9
WEIGHT = [round(0.4 + 0.1 * index, 1) for index in range(21)]
FSRS_WEIGHT_COUNT = 21
REVIEWED_NOTE_COUNT = 200
FEW_NOTE_COUNT = 3
REVIEW_PER_CARD = 8
DAY_MS = 86_400_000
FIRST_REVIEW_MS = 1_600_000_000_000
EASE_CYCLE = (3, 3, 1, 3, 4, 3, 2)

SAMPLE: dict[str, dict[str, object]] = {
	f"{FOLDER}/daily_limit": {
		"new_per_day": 25,
		"review_per_day": 250,
		"new_per_day_minimum": 5,
		"this_deck_new_per_day": 15,
		"this_deck_review_per_day": 150,
	},
	f"{FOLDER}/new_card": {
		"learning_step": ["2m", "15m", "1d"],
		"graduating_interval": 2,
		"easy_interval": 5,
		"insertion_order": "random",
	},
	f"{FOLDER}/lapse": {
		"relearning_step": ["5m"],
		"minimum_interval": 2,
		"leech_threshold": 9,
		"leech_action": "suspend",
	},
	f"{FOLDER}/display_order": {
		"new_gather_priority": "lowest_position",
		"new_sort_order": "no_sort",
		"new_review_mix": "after_reviews",
		"interday_learning_mix": "after_reviews",
		"review_sort_order": "random",
	},
	f"{FOLDER}/fsrs": {
		"desired_retention": 0.85,
		"this_deck_desired_retention": 0.75,
		"weight": WEIGHT,
		"historical_retention": 0.8,
		"ignore_before_date": "2020-01-02",
		"param_search": "deck:learn",
	},
	f"{FOLDER}/burying": {
		"bury_new": True,
		"bury_review": True,
		"bury_interday": True,
	},
	f"{FOLDER}/audio": {
		"disable_autoplay": True,
		"wait_for_audio": False,
		"skip_question_when_replaying_answer": True,
	},
	f"{FOLDER}/timer": {
		"maximum_answer_secs": 90,
		"show_timer": True,
		"stop_timer_on_answer": True,
	},
	f"{FOLDER}/auto_advance": {
		"seconds_to_show_question": 3.5,
		"seconds_to_show_answer": 4.5,
		"question_action": "show_reminder",
		"answer_action": "answer_good",
	},
	f"{FOLDER}/easy_day": {"percentage": [1.0, 0.5, 1.0, 0.75, 1.0, 1.0, 0.25]},
	f"{FOLDER}/advanced": {
		"maximum_interval": 3650,
		"starting_ease": 2.75,
		"easy_bonus": 1.5,
		"interval_modifier": 0.9,
		"hard_interval": 1.1,
		"new_interval": 0.5,
	},
	"collection/scheduling": {
		"rollover": 6,
		"learn_ahead_secs": 600,
		"time_limit_secs": 600,
		"new_review_mix": "reviews_first",
		"new_timezone": False,
		"day_learn_first": True,
		"load_balancer_enabled": False,
		"fsrs_short_term_with_steps_enabled": True,
		"fsrs": True,
		"fsrs_health_check": False,
		"fsrs_legacy_evaluate": True,
		"new_cards_ignore_review_limit": True,
		"apply_all_parent_limits": True,
		"card_state_customizer": "x",
	},
	"collection/review": {
		"hide_audio_play_buttons": True,
		"interrupt_audio_when_answering": False,
		"show_remaining_due_counts": False,
		"show_intervals_on_buttons": False,
		"render_latex": True,
	},
	"collection/editing": {
		"adding_defaults_to_current_deck": False,
		"paste_images_as_png": True,
		"paste_strips_formatting": True,
	},
	"collection/browsing": {
		"default_search_text": "deck:learn",
		"ignore_accents_in_search": True,
	},
	"collection/backup": {
		"daily": 5,
		"weekly": 4,
		"monthly": 3,
		"minimum_interval_mins": 60,
	},
}


def new_deck(collection: Collection, name: str) -> DeckId:
	deck_id = collection.decks.id(name)
	assert deck_id is not None
	return deck_id


def deck_params(*deck_list: str) -> dict[str, object]:
	return {"deckList": list(deck_list)}


def settings_of(
	collection: Collection, params: dict[str, object]
) -> dict[str, dict[str, object]]:
	return cast(
		"dict[str, dict[str, object]]", get_settings(collection, params)["settings"]
	)


def moved_back_of(collection: Collection, *deck_list: str) -> object:
	return get_settings(collection, deck_params(*deck_list))["movedBack"]


def setting_params(
	settings: Mapping[str, Mapping[str, object]], *deck_list: str
) -> dict[str, object]:
	return {"deckList": list(deck_list), "settings": settings}


def preset_name_list(collection: Collection) -> list[str]:
	return [preset["name"] for preset in collection.decks.all_config()]


def test_get_settings_reads_new_per_day(collection: Collection) -> None:
	new_deck(collection, DECK)
	settings = settings_of(collection, deck_params(DECK))
	assert settings[f"{FOLDER}/daily_limit"] == {
		"new_per_day": DEFAULT_NEW_PER_DAY,
		"review_per_day": 200,
		"new_per_day_minimum": 0,
		"this_deck_new_per_day": None,
		"this_deck_review_per_day": None,
	}
	assert settings["collection/scheduling"]["rollover"] == DEFAULT_ROLLOVER


def test_get_settings_holds_only_requested_deck(collection: Collection) -> None:
	new_deck(collection, DECK)
	new_deck(collection, "learn::physics")
	settings = settings_of(collection, deck_params(DECK))
	assert {path for path in settings if path.startswith("deck/")} == {
		f"{FOLDER}/{section}"
		for section in (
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
		)
	}


def test_get_settings_with_no_deck_reads_collection_only(
	collection: Collection,
) -> None:
	assert {path.split("/")[0] for path in settings_of(collection, deck_params())} == {
		"collection"
	}


def test_get_settings_nested_deck_makes_nested_folder(collection: Collection) -> None:
	new_deck(collection, "learn::chemistry::organic")
	settings = settings_of(collection, deck_params("learn::chemistry::organic"))
	assert "deck/chemistry/organic/lapse" in settings


def test_get_settings_reads_parent_deck_under_learn_folder(
	collection: Collection,
) -> None:
	parent_id = new_deck(collection, "learn")
	other_id = new_deck(collection, "learn::physics")
	default_id = collection.decks.config_dict_for_deck_id(other_id)["id"]
	default_before = collection.decks.get_config(default_id)
	settings = settings_of(collection, deck_params("learn"))
	assert settings["deck/learn/daily_limit"]["new_per_day"] == DEFAULT_NEW_PER_DAY
	assert (
		settings["deck/learn/daily_limit"]["review_per_day"] == DEFAULT_REVIEW_PER_DAY
	)
	assert {path for path in settings if path.startswith("deck/")} == {
		f"deck/learn/{section}"
		for section in (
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
		)
	}
	assert collection.decks.config_dict_for_deck_id(parent_id)["name"] == "learn"
	assert preset_name_list(collection).count("learn") == 1
	assert collection.decks.config_dict_for_deck_id(other_id)["id"] == default_id
	assert collection.decks.get_config(default_id) == default_before


def test_get_settings_reports_parent_moved_back_to_its_own_preset(
	collection: Collection,
) -> None:
	parent_id = new_deck(collection, "learn")
	shared_id = collection.decks.config_dict_for_deck_id(parent_id)["id"]
	settings_of(collection, deck_params("learn"))
	deck = collection.decks.get(parent_id)
	assert deck is not None
	collection.decks.set_config_id_for_deck_dict(deck, shared_id)
	assert moved_back_of(collection, "learn") == [
		{"deck": "learn", "preset": "Default"}
	]
	assert moved_back_of(collection, "learn") == []
	assert collection.decks.config_dict_for_deck_id(parent_id)["name"] == "learn"


def test_set_settings_parent_path_round_trips(collection: Collection) -> None:
	new_deck(collection, "learn")
	set_settings(
		collection,
		setting_params(
			{"deck/learn/daily_limit": {"new_per_day": PARENT_NEW_PER_DAY}}, "learn"
		),
	)
	settings = settings_of(collection, deck_params("learn"))
	assert settings["deck/learn/daily_limit"]["new_per_day"] == PARENT_NEW_PER_DAY


def test_set_settings_parent_path_rejects_deck_list_without_parent(
	collection: Collection,
) -> None:
	new_deck(collection, "learn")
	new_deck(collection, DECK)
	with pytest.raises(ValueError, match="deck not in deckList: learn"):
		set_settings(
			collection,
			setting_params(
				{"deck/learn/daily_limit": {"new_per_day": PARENT_NEW_PER_DAY}}, DECK
			),
		)


def test_get_settings_gives_deck_its_own_preset_named_after_it(
	collection: Collection,
) -> None:
	deck_id = new_deck(collection, DECK)
	settings_of(collection, deck_params(DECK))
	settings_of(collection, deck_params(DECK))
	assert collection.decks.config_dict_for_deck_id(deck_id)["name"] == DECK
	assert preset_name_list(collection).count(DECK) == 1


def test_get_settings_clones_current_preset_values(collection: Collection) -> None:
	deck_id = new_deck(collection, DECK)
	default = collection.decks.config_dict_for_deck_id(deck_id)
	default["new"]["perDay"] = CLONED_NEW_PER_DAY
	collection.decks.update_config(default)
	settings = settings_of(collection, deck_params(DECK))
	assert settings[f"{FOLDER}/daily_limit"]["new_per_day"] == CLONED_NEW_PER_DAY


def test_get_settings_moves_deck_onto_preset_already_named_after_it(
	collection: Collection,
) -> None:
	deck_id = new_deck(collection, DECK)
	named = collection.decks.add_config(DECK)
	named["new"]["perDay"] = NAMED_NEW_PER_DAY
	collection.decks.update_config(named)
	settings = settings_of(collection, deck_params(DECK))
	assert settings[f"{FOLDER}/daily_limit"]["new_per_day"] == NAMED_NEW_PER_DAY
	assert collection.decks.config_dict_for_deck_id(deck_id)["id"] == named["id"]
	assert preset_name_list(collection).count(DECK) == 1


def test_set_settings_round_trips_every_mapped_key(collection: Collection) -> None:
	new_deck(collection, DECK)
	before = settings_of(collection, deck_params(DECK))
	assert set_settings(collection, setting_params(SAMPLE, DECK)) is None
	after = settings_of(collection, deck_params(DECK))
	assert after == SAMPLE
	assert set(before) == set(SAMPLE)
	for path, section in SAMPLE.items():
		assert set(before[path]) == set(section), path
		for key, value in section.items():
			assert before[path][key] != value, f"{path}/{key}"


def test_set_settings_changes_only_given_keys(collection: Collection) -> None:
	new_deck(collection, DECK)
	before = settings_of(collection, deck_params(DECK))
	set_settings(
		collection,
		setting_params({f"{FOLDER}/daily_limit": {"new_per_day": 7}}, DECK),
	)
	expected = {path: dict(section) for path, section in before.items()}
	expected[f"{FOLDER}/daily_limit"]["new_per_day"] = 7
	assert settings_of(collection, deck_params(DECK)) == expected


def test_set_settings_accepts_whole_number_float_for_integer_key(
	collection: Collection,
) -> None:
	new_deck(collection, DECK)
	set_settings(
		collection,
		setting_params(
			{f"{FOLDER}/daily_limit": {"new_per_day": float(WHOLE_FLOAT_NEW_PER_DAY)}},
			DECK,
		),
	)
	settings = settings_of(collection, deck_params(DECK))
	assert settings[f"{FOLDER}/daily_limit"]["new_per_day"] == WHOLE_FLOAT_NEW_PER_DAY


def test_set_settings_with_only_collection_needs_no_deck(
	collection: Collection,
) -> None:
	set_settings(
		collection, setting_params({"collection/backup": {"daily": SINGLE_BACKUP}})
	)
	assert (
		settings_of(collection, deck_params())["collection/backup"]["daily"]
		== SINGLE_BACKUP
	)


def test_set_settings_keeps_default_preset_when_deck_shares_it(
	collection: Collection,
) -> None:
	deck_id = new_deck(collection, DECK)
	other_id = new_deck(collection, "learn::physics")
	default_id = collection.decks.config_dict_for_deck_id(deck_id)["id"]
	assert collection.decks.config_dict_for_deck_id(other_id)["id"] == default_id
	set_settings(
		collection,
		setting_params({f"{FOLDER}/daily_limit": {"new_per_day": 5}}, DECK),
	)
	default = collection.decks.get_config(default_id)
	assert default is not None
	assert default["new"]["perDay"] == DEFAULT_NEW_PER_DAY
	assert collection.decks.config_dict_for_deck_id(other_id)["id"] == default_id
	own = collection.decks.config_dict_for_deck_id(deck_id)
	assert (own["name"], own["new"]["perDay"]) == (DECK, 5)


def test_deck_on_shared_preset_moves_to_own_preset(collection: Collection) -> None:
	deck_id = new_deck(collection, DECK)
	new_deck(collection, "learn::physics")
	default_id = collection.decks.config_dict_for_deck_id(deck_id)["id"]
	settings_of(collection, deck_params(DECK))
	assert collection.decks.config_dict_for_deck_id(deck_id)["id"] != default_id


def test_get_settings_reports_deck_moved_back_to_its_own_preset(
	collection: Collection,
) -> None:
	deck_id = new_deck(collection, DECK)
	shared_id = collection.decks.config_dict_for_deck_id(deck_id)["id"]
	settings_of(collection, deck_params(DECK))
	deck = collection.decks.get(deck_id)
	assert deck is not None
	collection.decks.set_config_id_for_deck_dict(deck, shared_id)
	assert moved_back_of(collection, DECK) == [{"deck": DECK, "preset": "Default"}]
	assert moved_back_of(collection, DECK) == []
	assert collection.decks.config_dict_for_deck_id(deck_id)["name"] == DECK


def test_get_settings_first_own_preset_is_no_move_back(
	collection: Collection,
) -> None:
	new_deck(collection, DECK)
	assert moved_back_of(collection, DECK) == []


def test_set_settings_keeps_collection_flag_other_decks_need(
	collection: Collection,
) -> None:
	new_deck(collection, DECK)
	set_settings(
		collection,
		setting_params({"collection/scheduling": {"fsrs": True}}, DECK),
	)
	set_settings(
		collection,
		setting_params(
			{f"{FOLDER}/daily_limit": {"new_per_day": LATER_NEW_PER_DAY}}, DECK
		),
	)
	settings = settings_of(collection, deck_params(DECK))
	assert settings["collection/scheduling"]["fsrs"] is True
	assert settings[f"{FOLDER}/daily_limit"]["new_per_day"] == LATER_NEW_PER_DAY


def test_fsrs_weight_round_trips(collection: Collection) -> None:
	new_deck(collection, DECK)
	assert settings_of(collection, deck_params(DECK))[f"{FOLDER}/fsrs"]["weight"] == []
	set_settings(
		collection, setting_params({f"{FOLDER}/fsrs": {"weight": WEIGHT}}, DECK)
	)
	settings = settings_of(collection, deck_params(DECK))
	assert settings[f"{FOLDER}/fsrs"]["weight"] == WEIGHT


def test_get_settings_rejects_unknown_deck(collection: Collection) -> None:
	with pytest.raises(ValueError, match="unknown deck: learn::nothing"):
		settings_of(collection, deck_params("learn::nothing"))


def test_get_settings_rejects_deck_outside_learn(collection: Collection) -> None:
	with pytest.raises(
		ValueError, match="deck must be learn or under learn::: Default"
	):
		settings_of(collection, deck_params("Default"))


@pytest.mark.parametrize(
	"path",
	[
		"nothing",
		"collection",
		"collection/a/b",
		"deck/chemistry",
		"other/chemistry/lapse",
	],
)
def test_set_settings_rejects_bad_path(collection: Collection, path: str) -> None:
	new_deck(collection, DECK)
	with pytest.raises(ValueError, match=f"unknown setting path: {path}"):
		set_settings(collection, setting_params({path: {"daily": 1}}, DECK))


@pytest.mark.parametrize(
	("path", "key"),
	[
		(f"{FOLDER}/lapse", "nothing"),
		(f"{FOLDER}/nothing", "leech_threshold"),
		("collection/scheduling", "nothing"),
		("collection/nothing", "rollover"),
	],
)
def test_set_settings_rejects_unknown_section_or_key(
	collection: Collection, path: str, key: str
) -> None:
	new_deck(collection, DECK)
	with pytest.raises(ValueError, match=f"unknown setting: {path}/{key}"):
		set_settings(collection, setting_params({path: {key: 1}}, DECK))


def test_set_settings_rejects_deck_not_in_deck_list(collection: Collection) -> None:
	new_deck(collection, DECK)
	new_deck(collection, "learn::physics")
	with pytest.raises(ValueError, match="deck not in deckList: learn::physics"):
		set_settings(
			collection,
			setting_params({"deck/physics/lapse": {"leech_threshold": 3}}, DECK),
		)


def test_set_settings_rejects_wrong_type_for_collection_flag(
	collection: Collection,
) -> None:
	with pytest.raises(
		ValueError, match="collection/scheduling/fsrs: expected a boolean"
	):
		set_settings(
			collection, setting_params({"collection/scheduling": {"fsrs": "yes"}})
		)


def test_failed_set_settings_changes_nothing_in_the_deck(
	collection: Collection,
) -> None:
	new_deck(collection, DECK)
	before = settings_of(collection, deck_params(DECK))
	bad = {
		f"{FOLDER}/daily_limit": {"new_per_day": 8},
		f"{FOLDER}/lapse": {"leech_action": "nothing"},
	}
	with pytest.raises(ValueError, match="one of"):
		set_settings(collection, setting_params(bad, DECK))
	assert settings_of(collection, deck_params(DECK)) == before


def test_this_deck_limit_null_clears_it(collection: Collection) -> None:
	new_deck(collection, DECK)
	limit = f"{FOLDER}/daily_limit"
	set_settings(
		collection,
		setting_params({limit: {"this_deck_new_per_day": THIS_DECK_NEW_PER_DAY}}, DECK),
	)
	settings = settings_of(collection, deck_params(DECK))
	assert settings[limit]["this_deck_new_per_day"] == THIS_DECK_NEW_PER_DAY
	set_settings(
		collection,
		setting_params({limit: {"this_deck_new_per_day": None}}, DECK),
	)
	settings = settings_of(collection, deck_params(DECK))
	assert settings[limit]["this_deck_new_per_day"] is None


def test_this_deck_limit_keeps_preset_limit(collection: Collection) -> None:
	new_deck(collection, DECK)
	limit = f"{FOLDER}/daily_limit"
	set_settings(
		collection,
		setting_params({limit: {"this_deck_new_per_day": THIS_DECK_NEW_PER_DAY}}, DECK),
	)
	assert settings_of(collection, deck_params(DECK))[limit]["new_per_day"] == (
		DEFAULT_NEW_PER_DAY
	)


def test_bury_new_rejects_int(collection: Collection) -> None:
	new_deck(collection, DECK)
	with pytest.raises(
		ValueError, match=f"{FOLDER}/burying/bury_new: expected a boolean"
	):
		set_settings(
			collection, setting_params({f"{FOLDER}/burying": {"bury_new": 1}}, DECK)
		)


def test_text_field_rejects_int(collection: Collection) -> None:
	new_deck(collection, DECK)
	with pytest.raises(ValueError, match="fsrs/ignore_before_date: expected a string"):
		set_settings(
			collection,
			setting_params({f"{FOLDER}/fsrs": {"ignore_before_date": 5}}, DECK),
		)


def test_bad_collection_key_changes_no_deck(collection: Collection) -> None:
	new_deck(collection, DECK)
	before = settings_of(collection, deck_params(DECK))
	settings = {
		f"{FOLDER}/daily_limit": {"new_per_day": 8},
		"collection/backup": {"nothing": 1},
	}
	with pytest.raises(ValueError, match="unknown setting: collection/backup/nothing"):
		set_settings(collection, setting_params(settings, DECK))
	assert settings_of(collection, deck_params(DECK)) == before


def test_bad_second_deck_changes_no_first_deck(collection: Collection) -> None:
	new_deck(collection, DECK)
	new_deck(collection, "learn::physics")
	before = settings_of(collection, deck_params(DECK))
	settings = {
		f"{FOLDER}/daily_limit": {"new_per_day": 8},
		"deck/physics/lapse": {"leech_action": "nothing"},
	}
	with pytest.raises(ValueError, match="one of"):
		set_settings(collection, setting_params(settings, DECK, "learn::physics"))
	assert settings_of(collection, deck_params(DECK)) == before


def test_missing_second_deck_changes_no_first_deck(collection: Collection) -> None:
	new_deck(collection, DECK)
	before = settings_of(collection, deck_params(DECK))
	settings = {f"{FOLDER}/daily_limit": {"new_per_day": 8}}
	with pytest.raises(ValueError, match="unknown deck: learn::nothing"):
		set_settings(collection, setting_params(settings, DECK, "learn::nothing"))
	assert settings_of(collection, deck_params(DECK)) == before


def test_this_deck_desired_retention_null_clears_it(collection: Collection) -> None:
	new_deck(collection, DECK)
	path = f"{FOLDER}/fsrs"
	set_settings(
		collection,
		setting_params({path: {"this_deck_desired_retention": 0.75}}, DECK),
	)
	settings = settings_of(collection, deck_params(DECK))
	assert settings[path]["this_deck_desired_retention"] == THIS_DECK_RETENTION
	set_settings(
		collection,
		setting_params({path: {"this_deck_desired_retention": None}}, DECK),
	)
	settings = settings_of(collection, deck_params(DECK))
	assert settings[path]["this_deck_desired_retention"] is None


def test_negative_count_rejected_before_any_write(collection: Collection) -> None:
	new_deck(collection, DECK)
	new_deck(collection, "learn::physics")
	before = settings_of(collection, deck_params(DECK, "learn::physics"))
	settings = {
		f"{FOLDER}/daily_limit": {"new_per_day": 7},
		"deck/physics/daily_limit": {"new_per_day": -1},
	}
	with pytest.raises(
		ValueError, match="deck/physics/daily_limit/new_per_day: expected"
	):
		set_settings(collection, setting_params(settings, DECK, "learn::physics"))
	assert settings_of(collection, deck_params(DECK, "learn::physics")) == before


def seed_reviews(
	collection: Collection, deck_id: DeckId, note_count: int = REVIEWED_NOTE_COUNT
) -> None:
	basic = collection.models.by_name("Basic")
	assert basic is not None
	for index in range(note_count):
		note = collection.new_note(basic)
		note["Front"] = str(index)
		collection.add_note(note, deck_id)
	database = collection.db
	assert database is not None
	review_id = FIRST_REVIEW_MS
	for position, card_id in enumerate(collection.find_cards(f"did:{deck_id}")):
		interval = 1
		reviewed_at = FIRST_REVIEW_MS + position
		for step in range(REVIEW_PER_CARD):
			review_id += 1
			ease = EASE_CYCLE[(position + step) % len(EASE_CYCLE)]
			database.execute(
				"insert into revlog"
				" (id, cid, usn, ease, ivl, lastIvl, factor, time, type)"
				" values (?, ?, -1, ?, ?, ?, 2500, 5000, ?)",
				reviewed_at + review_id - FIRST_REVIEW_MS,
				card_id,
				ease,
				interval,
				interval,
				min(step, 1),
			)
			interval = interval * 2 if ease > 1 else 1
			reviewed_at += interval * DAY_MS


def fsrs_weight(collection: Collection) -> object:
	return settings_of(collection, deck_params(DECK))[f"{FOLDER}/fsrs"]["weight"]


def test_optimize_writes_params_when_enough_reviews(collection: Collection) -> None:
	seed_reviews(collection, new_deck(collection, DECK))

	result = optimize_fsrs(collection, {"deck": DECK})

	assert result["outcome"] == "changed"
	assert isinstance(result["weight"], list)
	assert len(result["weight"]) == FSRS_WEIGHT_COUNT
	assert fsrs_weight(collection) == result["weight"]


def test_optimize_again_on_same_reviews_changes_nothing(
	collection: Collection,
) -> None:
	seed_reviews(collection, new_deck(collection, DECK))
	first = optimize_fsrs(collection, {"deck": DECK})

	again = optimize_fsrs(collection, {"deck": DECK})

	assert again == {"outcome": "unchanged", "weight": first["weight"]}


def test_optimize_declines_on_empty_deck(collection: Collection) -> None:
	new_deck(collection, DECK)
	set_settings(
		collection, setting_params({f"{FOLDER}/fsrs": {"weight": WEIGHT}}, DECK)
	)

	result = optimize_fsrs(collection, {"deck": DECK})

	assert result == {"outcome": "declined", "weight": WEIGHT}
	assert fsrs_weight(collection) == WEIGHT


def test_optimize_declines_few_reviews_with_weights_set(
	collection: Collection,
) -> None:
	seed_reviews(collection, new_deck(collection, DECK), FEW_NOTE_COUNT)
	set_settings(
		collection, setting_params({f"{FOLDER}/fsrs": {"weight": WEIGHT}}, DECK)
	)

	result = optimize_fsrs(collection, {"deck": DECK})

	assert result == {"outcome": "declined", "weight": WEIGHT}


def test_optimize_ignores_reviews_before_date(collection: Collection) -> None:
	seed_reviews(collection, new_deck(collection, DECK))
	set_settings(
		collection,
		setting_params({f"{FOLDER}/fsrs": {"ignore_before_date": "2100-01-01"}}, DECK),
	)

	result = optimize_fsrs(collection, {"deck": DECK})

	assert result == {"outcome": "declined", "weight": []}


def test_optimize_uses_param_search(collection: Collection) -> None:
	seed_reviews(collection, new_deck(collection, DECK))
	set_settings(
		collection,
		setting_params({f"{FOLDER}/fsrs": {"param_search": "deck:nothing"}}, DECK),
	)

	result = optimize_fsrs(collection, {"deck": DECK})

	assert result == {"outcome": "declined", "weight": []}


def test_optimize_rejects_unknown_deck(collection: Collection) -> None:
	with pytest.raises(ValueError, match="unknown deck: learn::nothing"):
		optimize_fsrs(collection, {"deck": "learn::nothing"})


def test_optimize_preset_search_takes_underscore_literally(
	collection: Collection,
) -> None:
	underscored = "learn::a_b"
	seed_reviews(collection, new_deck(collection, underscored))
	lookalike = "learn::axb"
	new_deck(collection, lookalike)

	fitted = optimize_fsrs(collection, {"deck": underscored})
	other = optimize_fsrs(collection, {"deck": lookalike})

	assert fitted["outcome"] == "changed"
	assert other == {"outcome": "declined", "weight": []}


def test_get_settings_holds_onigiri_keys(collection: Collection) -> None:
	collection.set_config("onigiri_theme_accent", "#a020f0")
	settings = settings_of(collection, deck_params())
	assert settings["collection/onigiri"] == {"onigiri_theme_accent": "#a020f0"}


def test_set_settings_writes_onigiri_key(collection: Collection) -> None:
	set_settings(collection, setting_params({"collection/onigiri": {"onigiri_x": 2}}))
	assert settings_of(collection, deck_params())["collection/onigiri"] == {
		"onigiri_x": 2
	}


def test_bad_onigiri_key_changes_nothing(collection: Collection) -> None:
	before = settings_of(collection, deck_params())
	settings = {
		"collection/onigiri": {"fsrs": 1},
		"collection/review": {"render_latex": True},
	}
	with pytest.raises(ValueError, match="not an Onigiri key: collection/onigiri/fsrs"):
		set_settings(collection, setting_params(settings))
	assert settings_of(collection, deck_params()) == before
