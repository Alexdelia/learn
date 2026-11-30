from typing import TYPE_CHECKING

from anki_bridge.action.note import add_note
from anki_bridge.action.tag import add_tags, remove_tags

if TYPE_CHECKING:
	from anki.collection import Collection


def test_add_tags_and_remove_tags_take_space_separated_string(
	collection: Collection,
) -> None:
	note_id = add_note(
		collection,
		{
			"note": {
				"deckName": "Default",
				"modelName": "Basic",
				"fields": {"Front": "gold", "Back": "Au"},
				"tags": ["chem"],
			}
		},
	)
	assert add_tags(collection, {"notes": [note_id], "tags": "mastered metal"}) is None
	assert collection.get_note(note_id).tags == ["chem", "mastered", "metal"]
	assert remove_tags(collection, {"notes": [note_id], "tags": "chem metal"}) is None
	assert collection.get_note(note_id).tags == ["mastered"]
