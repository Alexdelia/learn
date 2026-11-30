from typing import TYPE_CHECKING, cast

from anki.notes import NoteId

if TYPE_CHECKING:
	from anki.collection import Collection


def add_tags(collection: Collection, params: dict[str, object]) -> None:
	collection.tags.bulk_add(_note_id_list(params), str(params["tags"]))


def remove_tags(collection: Collection, params: dict[str, object]) -> None:
	collection.tags.bulk_remove(_note_id_list(params), str(params["tags"]))


def _note_id_list(params: dict[str, object]) -> list[NoteId]:
	return [NoteId(note_id) for note_id in cast("list[int]", params["notes"])]
