import time
from typing import TYPE_CHECKING, cast

import pytest
from anki.cards import CardId
from anki.collection import Collection
from anki.consts import CARD_TYPE_REV, QUEUE_TYPE_REV, QUEUE_TYPE_SUSPENDED
from anki.scheduler.v3 import CardAnswer
from anki.scheduler.v3 import Scheduler as V3Scheduler

from anki_bridge.action.card import (
	cards_info,
	reviews_of_cards,
	set_card_flag,
	set_specific_value_of_card,
)
from anki_bridge.action.note import add_note

if TYPE_CHECKING:
	from pathlib import Path

MISSING_CARD_ID = 12345
NEW_POSITION = 9
SECOND_POSITION = 2
DISTINCT_DUE = 40
DISTINCT_INTERVAL = 17
DISTINCT_LAPSE_COUNT = 3
EASY_EASE = 4
EASY_INTERVAL_RANGE = range(3, 6)
GREEN_FLAG = 3
RED_FLAG = 1
OUT_OF_RANGE_FLAG = 8
SYNCED_USN = 5
PENDING_USN = -1
OLD_NOTE_MOD = 1000


def add_card(collection: Collection, front: str) -> int:
	note_id = add_note(
		collection,
		{
			"note": {
				"deckName": "Default",
				"modelName": "Basic",
				"fields": {"Front": front, "Back": "Au"},
			}
		},
	)
	[card_id] = collection.get_note(note_id).card_ids()
	return card_id


def answer(collection: Collection, card_id: int, rating: CardAnswer.Rating.V) -> None:
	scheduler = collection.sched
	assert isinstance(scheduler, V3Scheduler)
	[queued] = scheduler.get_queued_cards().cards
	assert queued.card.id == card_id
	card = collection.get_card(CardId(queued.card.id))
	card.start_timer()
	scheduler.answer_card(
		scheduler.build_answer(card=card, states=queued.states, rating=rating)
	)


def test_cards_info_shape_of_new_card(collection: Collection) -> None:
	add_card(collection, "gold")
	card_id = add_card(collection, "silver")
	note_id = collection.get_card(CardId(card_id)).nid
	assert cards_info(collection, {"cards": [card_id]}) == [
		{
			"cardId": card_id,
			"note": note_id,
			"ord": 0,
			"type": 0,
			"due": SECOND_POSITION,
			"interval": 0,
			"lapses": 0,
			"flag": 0,
		}
	]


def test_cards_info_reads_flag(collection: Collection) -> None:
	card_id = add_card(collection, "gold")
	[fresh] = cards_info(collection, {"cards": [card_id]})
	assert fresh["flag"] == 0
	collection.set_user_flag_for_cards(GREEN_FLAG, [CardId(card_id)])
	[flagged] = cards_info(collection, {"cards": [card_id]})
	assert flagged["flag"] == GREEN_FLAG


def test_cards_info_of_suspended_new_card_is_new(collection: Collection) -> None:
	card_id = add_card(collection, "gold")
	collection.sched.suspend_cards([CardId(card_id)])
	assert collection.get_card(CardId(card_id)).queue == QUEUE_TYPE_SUSPENDED
	[info] = cards_info(collection, {"cards": [card_id]})
	assert info["type"] == 0


def test_cards_info_of_card_answered_easy(collection: Collection) -> None:
	card_id = add_card(collection, "gold")
	answer(collection, card_id, CardAnswer.EASY)
	[info] = cards_info(collection, {"cards": [card_id]})
	assert (info["type"], info["lapses"]) == (CARD_TYPE_REV, 0)
	assert info["interval"] == collection.get_card(CardId(card_id)).ivl
	assert info["interval"] in EASY_INTERVAL_RANGE


def test_cards_info_reads_each_field_from_its_own_attribute(
	collection: Collection,
) -> None:
	card_id = add_card(collection, "gold")
	card = collection.get_card(CardId(card_id))
	card.type = CARD_TYPE_REV
	card.queue = QUEUE_TYPE_REV
	card.due = DISTINCT_DUE
	card.ivl = DISTINCT_INTERVAL
	card.lapses = DISTINCT_LAPSE_COUNT
	collection.update_card(card)
	[info] = cards_info(collection, {"cards": [card_id]})
	assert (info["type"], info["due"], info["interval"], info["lapses"]) == (
		CARD_TYPE_REV,
		DISTINCT_DUE,
		DISTINCT_INTERVAL,
		DISTINCT_LAPSE_COUNT,
	)


def test_cards_info_of_missing_card_is_empty(collection: Collection) -> None:
	assert cards_info(collection, {"cards": [MISSING_CARD_ID]}) == [{}]


def test_reviews_of_cards_lists_answers_by_card(collection: Collection) -> None:
	answered = add_card(collection, "gold")
	untouched = add_card(collection, "silver")
	before = int(time.time() * 1000)
	answer(collection, answered, CardAnswer.EASY)
	after = int(time.time() * 1000)
	review_map = reviews_of_cards(collection, {"cards": [answered, untouched]})
	assert list(review_map) == [str(answered), str(untouched)]
	[review] = review_map[str(answered)]
	assert review_map[str(untouched)] == []
	assert set(review) == {
		"id",
		"usn",
		"ease",
		"ivl",
		"lastIvl",
		"factor",
		"time",
		"type",
	}
	assert review["ease"] == EASY_EASE
	assert before <= cast("int", review["id"]) <= after
	assert review["ivl"] == collection.get_card(CardId(answered)).ivl
	assert review["ivl"] in EASY_INTERVAL_RANGE


def test_reviews_of_cards_of_closed_collection_fails(tmp_path: Path) -> None:
	closed = Collection(str(tmp_path / "closed.anki2"))
	closed.close()
	with pytest.raises(ValueError, match="collection is closed"):
		reviews_of_cards(closed, {"cards": []})


def test_set_due_moves_new_card_position(collection: Collection) -> None:
	card_id = add_card(collection, "gold")
	params: dict[str, object] = {
		"card": card_id,
		"keys": ["due"],
		"newValues": [NEW_POSITION],
		"warning_check": True,
	}
	assert set_specific_value_of_card(collection, params) == [True]
	assert collection.get_card(CardId(card_id)).due == NEW_POSITION


def test_set_due_without_warning_check_is_allowed(collection: Collection) -> None:
	card_id = add_card(collection, "gold")
	params: dict[str, object] = {
		"card": card_id,
		"keys": ["due"],
		"newValues": [NEW_POSITION],
	}
	assert set_specific_value_of_card(collection, params) == [True]


def test_set_guarded_key_without_warning_check_is_false(
	collection: Collection,
) -> None:
	card_id = add_card(collection, "gold")
	params: dict[str, object] = {"card": card_id, "keys": ["ivl"], "newValues": [3]}
	assert set_specific_value_of_card(collection, params) is False
	assert collection.get_card(CardId(card_id)).ivl == 0


def test_set_value_of_card_list_is_false(collection: Collection) -> None:
	params: dict[str, object] = {"card": [1], "keys": ["due"], "newValues": [1]}
	assert set_specific_value_of_card(collection, params) is False


def test_set_value_with_keys_not_list_is_false(collection: Collection) -> None:
	params: dict[str, object] = {"card": 1, "keys": "due", "newValues": [1]}
	assert set_specific_value_of_card(collection, params) is False


def test_set_value_with_uneven_lists_is_false(collection: Collection) -> None:
	params: dict[str, object] = {"card": 1, "keys": ["due"], "newValues": [1, 2]}
	assert set_specific_value_of_card(collection, params) is False


def test_set_value_of_missing_card_reports_why(collection: Collection) -> None:
	params: dict[str, object] = {
		"card": MISSING_CARD_ID,
		"keys": ["due"],
		"newValues": [1],
		"warning_check": True,
	}
	assert set_specific_value_of_card(collection, params) == [
		[False, f"card was not found: {MISSING_CARD_ID}"]
	]


def test_set_card_flag_sets_and_clears(collection: Collection) -> None:
	card_id = add_card(collection, "gold")
	set_card_flag(collection, {"cards": [card_id], "flag": RED_FLAG})
	assert collection.get_card(CardId(card_id)).user_flag() == RED_FLAG
	set_card_flag(collection, {"cards": [card_id], "flag": 0})
	assert collection.get_card(CardId(card_id)).user_flag() == 0


def test_set_card_flag_keeps_note_mod(collection: Collection) -> None:
	card_id = add_card(collection, "gold")
	note_id = collection.get_card(CardId(card_id)).nid
	before = collection.get_note(note_id).mod
	set_card_flag(collection, {"cards": [card_id], "flag": RED_FLAG})
	assert collection.get_note(note_id).mod == before


def test_set_card_flag_marks_card_and_not_note_for_upload(
	collection: Collection,
) -> None:
	card_id = add_card(collection, "gold")
	note_id = collection.get_card(CardId(card_id)).nid
	database = collection.db
	assert database is not None
	database.execute(
		"update notes set usn = ?, mod = ? where id = ?",
		SYNCED_USN,
		OLD_NOTE_MOD,
		note_id,
	)
	for flag in (RED_FLAG, 0):
		database.execute("update cards set usn = ? where id = ?", SYNCED_USN, card_id)
		assert collection.get_card(CardId(card_id)).usn == SYNCED_USN
		set_card_flag(collection, {"cards": [card_id], "flag": flag})
		assert collection.get_card(CardId(card_id)).usn == PENDING_USN
		note_after = collection.get_note(note_id)
		assert (note_after.usn, note_after.mod) == (SYNCED_USN, OLD_NOTE_MOD)


def test_set_card_flag_out_of_range_fails(collection: Collection) -> None:
	card_id = add_card(collection, "gold")
	with pytest.raises(ValueError, match="flag"):
		set_card_flag(collection, {"cards": [card_id], "flag": OUT_OF_RANGE_FLAG})
	assert collection.get_card(CardId(card_id)).user_flag() == 0
