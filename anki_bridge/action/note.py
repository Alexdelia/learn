from typing import TYPE_CHECKING, cast

from anki.errors import NotFoundError
from anki.notes import NoteFieldsCheckResult, NoteId

from anki_bridge.action.model_by_name import model_by_name

if TYPE_CHECKING:
	from anki.collection import Collection
	from anki.decks import DeckId
	from anki.models import NotetypeDict
	from anki.notes import Note

MESSAGE_BY_FIELD_CHECK = {
	NoteFieldsCheckResult.EMPTY: "cannot create note because it is empty",
	NoteFieldsCheckResult.DUPLICATE: "cannot create note because it is a duplicate",
}
UNKNOWN_FIELD_CHECK_MESSAGE = "cannot create note for unknown reason"


def add_note(collection: Collection, params: dict[str, object]) -> NoteId:
	given = cast("dict[str, object]", params["note"])
	deck_id = _deck_id(collection, str(given["deckName"]))
	note = collection.new_note(model_by_name(collection, str(given["modelName"])))
	note.tags = list(cast("list[str]", given.get("tags", [])))
	_fill_field_list(note, cast("dict[str, str]", given["fields"]))
	_check_fields(note)
	collection.add_note(note, deck_id)
	return note.id


def delete_notes(collection: Collection, params: dict[str, object]) -> None:
	collection.remove_notes(
		[NoteId(note_id) for note_id in cast("list[int]", params["notes"])]
	)


def find_notes(collection: Collection, params: dict[str, object]) -> list[int]:
	query = params.get("query")
	if query is None:
		return []
	return [int(note_id) for note_id in collection.find_notes(str(query))]


def notes_info(
	collection: Collection, params: dict[str, object]
) -> list[dict[str, object]]:
	return [
		_note_info(collection, NoteId(note_id))
		for note_id in cast("list[int]", params["notes"])
	]


def update_note_fields(collection: Collection, params: dict[str, object]) -> None:
	given = cast("dict[str, object]", params["note"])
	note = _existing_note(collection, NoteId(cast("int", given["id"])))
	for name, value in cast("dict[str, str]", given["fields"]).items():
		if name in note:
			note[name] = value
	collection.update_note(note, skip_undo_entry=True)


def _existing_note(collection: Collection, note_id: NoteId) -> Note:
	try:
		return collection.get_note(note_id)
	except NotFoundError as error:
		message = f"note was not found: {note_id}"
		raise ValueError(message) from error


def _deck_id(collection: Collection, name: str) -> DeckId:
	deck_id = collection.decks.id_for_name(name)
	if deck_id is None:
		message = f"deck was not found: {name}"
		raise ValueError(message)
	return deck_id


def _fill_field_list(note: Note, value_by_name: dict[str, str]) -> None:
	name_by_lower_name = {name.lower(): name for name, _value in note.items()}
	for name, value in value_by_name.items():
		anki_name = name_by_lower_name.get(name.lower())
		if anki_name is not None:
			note[anki_name] = value


def _check_fields(note: Note) -> None:
	state = note.fields_check()
	if state != NoteFieldsCheckResult.NORMAL:
		message = MESSAGE_BY_FIELD_CHECK.get(state, UNKNOWN_FIELD_CHECK_MESSAGE)
		raise ValueError(message)


def _note_info(collection: Collection, note_id: NoteId) -> dict[str, object]:
	try:
		note = collection.get_note(note_id)
	except NotFoundError:
		return {}
	model = cast("NotetypeDict", note.note_type())
	return {
		"noteId": note.id,
		"tags": note.tags,
		"fields": {
			name: {"value": value, "order": order}
			for order, (name, value) in enumerate(note.items())
		},
		"modelName": model["name"],
		"mod": note.mod,
		"cards": list(note.card_ids()),
	}
