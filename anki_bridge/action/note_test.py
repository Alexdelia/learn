from typing import TYPE_CHECKING

import pytest

from anki_bridge.action.model import create_model
from anki_bridge.action.note import (
	add_note,
	delete_notes,
	find_notes,
	notes_info,
	update_note_fields,
)

if TYPE_CHECKING:
	from anki.collection import Collection

MISSING_NOTE_ID = 12345


def basic_note(front: str, back: str) -> dict[str, object]:
	return {
		"note": {
			"deckName": "Default",
			"modelName": "Basic",
			"fields": {"Front": front, "Back": back},
			"tags": ["chem", "gold"],
		}
	}


def test_add_note_returns_id_found_by_find_notes(collection: Collection) -> None:
	note_id = add_note(collection, basic_note("gold", "Au"))
	assert find_notes(collection, {"query": "tag:chem"}) == [note_id]


def test_find_notes_without_query_is_empty(collection: Collection) -> None:
	add_note(collection, basic_note("gold", "Au"))
	assert find_notes(collection, {}) == []


def test_add_note_matches_field_case_and_ignores_unknown(
	collection: Collection,
) -> None:
	params: dict[str, object] = {
		"note": {
			"deckName": "Default",
			"modelName": "Basic",
			"fields": {"front": "gold", "Extra": "ignored"},
		}
	}
	note_id = add_note(collection, params)
	[info] = notes_info(collection, {"notes": [note_id]})
	assert info["fields"] == {
		"Front": {"value": "gold", "order": 0},
		"Back": {"value": "", "order": 1},
	}
	assert info["tags"] == []


def test_add_note_unknown_model_fails(collection: Collection) -> None:
	params: dict[str, object] = {
		"note": {"deckName": "Default", "modelName": "Nope", "fields": {}}
	}
	with pytest.raises(ValueError, match="model was not found: Nope"):
		add_note(collection, params)


def test_add_note_unknown_deck_fails(collection: Collection) -> None:
	params: dict[str, object] = {
		"note": {"deckName": "Nope", "modelName": "Basic", "fields": {}}
	}
	with pytest.raises(ValueError, match="deck was not found: Nope"):
		add_note(collection, params)


def test_add_note_empty_first_field_fails(collection: Collection) -> None:
	with pytest.raises(ValueError, match="cannot create note because it is empty"):
		add_note(collection, basic_note("", "Au"))


def test_add_note_duplicate_fails(collection: Collection) -> None:
	add_note(collection, basic_note("gold", "Au"))
	with pytest.raises(ValueError, match="it is a duplicate"):
		add_note(collection, basic_note("gold", "other"))


def test_add_note_cloze_without_cloze_fails(collection: Collection) -> None:
	create_model(
		collection,
		{
			"modelName": "Gap",
			"inOrderFields": ["Text"],
			"css": "",
			"isCloze": True,
			"cardTemplates": [{"Front": "{{cloze:Text}}", "Back": "{{cloze:Text}}"}],
		},
	)
	params: dict[str, object] = {
		"note": {"deckName": "Default", "modelName": "Gap", "fields": {"Text": "x"}}
	}
	with pytest.raises(ValueError, match="for unknown reason"):
		add_note(collection, params)


def test_notes_info_shape(collection: Collection) -> None:
	note_id = add_note(collection, basic_note("gold", "Au"))
	[info] = notes_info(collection, {"notes": [note_id]})
	note = collection.get_note(note_id)
	card_id_list = list(collection.find_cards(f"nid:{note_id}"))
	assert len(card_id_list) == 1
	assert info == {
		"noteId": note_id,
		"modelName": "Basic",
		"tags": ["chem", "gold"],
		"fields": {
			"Front": {"value": "gold", "order": 0},
			"Back": {"value": "Au", "order": 1},
		},
		"mod": note.mod,
		"cards": card_id_list,
	}


def test_notes_info_of_missing_note_is_empty(collection: Collection) -> None:
	assert notes_info(collection, {"notes": [MISSING_NOTE_ID]}) == [{}]


def test_update_note_fields_changes_only_given_fields(collection: Collection) -> None:
	note_id = add_note(collection, basic_note("gold", "Au"))
	update_note_fields(
		collection,
		{"note": {"id": note_id, "fields": {"Back": "Au 79", "Unknown": "x"}}},
	)
	note = collection.get_note(note_id)
	assert note["Front"] == "gold"
	assert note["Back"] == "Au 79"


def test_update_note_fields_of_missing_note_fails(collection: Collection) -> None:
	params: dict[str, object] = {
		"note": {"id": MISSING_NOTE_ID, "fields": {"Back": "Au"}}
	}
	with pytest.raises(ValueError, match=f"note was not found: {MISSING_NOTE_ID}"):
		update_note_fields(collection, params)


def test_delete_notes_removes_note_and_cards(collection: Collection) -> None:
	kept_id = add_note(collection, basic_note("iron", "Fe"))
	note_id = add_note(collection, basic_note("gold", "Au"))
	assert collection.find_cards(f"nid:{note_id}")
	assert delete_notes(collection, {"notes": [note_id]}) is None
	assert find_notes(collection, {"query": "tag:chem"}) == [kept_id]
	assert notes_info(collection, {"notes": [note_id]}) == [{}]
	assert collection.find_cards(f"nid:{note_id}") == []


def test_delete_notes_of_missing_note_is_noop(collection: Collection) -> None:
	note_id = add_note(collection, basic_note("gold", "Au"))
	assert delete_notes(collection, {"notes": [MISSING_NOTE_ID]}) is None
	assert find_notes(collection, {"query": "tag:chem"}) == [note_id]
