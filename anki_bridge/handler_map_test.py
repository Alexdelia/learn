import time
from typing import TYPE_CHECKING

from anki_bridge.action.deck import create_deck
from anki_bridge.action.model import (
	create_model,
	model_field_names,
	model_names,
	model_styling,
	model_templates,
	update_model_styling,
	update_model_templates,
)
from anki_bridge.action.note import (
	add_note,
	find_notes,
	notes_info,
	update_note_fields,
)
from anki_bridge.action.tag import add_tags, remove_tags
from anki_bridge.handler_map import handler_map

if TYPE_CHECKING:
	from pathlib import Path


def test_handler_map_holds_note_tag_deck_and_model_actions(tmp_path: Path) -> None:
	assert dict(handler_map(tmp_path, time.sleep)) == {
		"addNote": add_note,
		"findNotes": find_notes,
		"notesInfo": notes_info,
		"updateNoteFields": update_note_fields,
		"addTags": add_tags,
		"removeTags": remove_tags,
		"createDeck": create_deck,
		"modelNames": model_names,
		"modelFieldNames": model_field_names,
		"modelStyling": model_styling,
		"modelTemplates": model_templates,
		"createModel": create_model,
		"updateModelTemplates": update_model_templates,
		"updateModelStyling": update_model_styling,
	}
