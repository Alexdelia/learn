from collections.abc import Callable, Mapping
from functools import partial
from typing import TYPE_CHECKING

from anki_bridge.action.card import (
	cards_info,
	reviews_of_cards,
	set_card_flag,
	set_specific_value_of_card,
)
from anki_bridge.action.deck import create_deck
from anki_bridge.action.desktop import get_desktop_setting, set_desktop_setting
from anki_bridge.action.login import login
from anki_bridge.action.media import retrieve_media_file, store_media_file
from anki_bridge.action.model import (
	create_model,
	model_field_add,
	model_field_names,
	model_names,
	model_styling,
	model_template_add,
	model_templates,
	update_model_styling,
	update_model_templates,
)
from anki_bridge.action.note import (
	add_note,
	delete_notes,
	find_notes,
	notes_info,
	update_note_fields,
)
from anki_bridge.action.setting import get_settings, optimize_fsrs, set_settings
from anki_bridge.action.sync import schema_changed, sync
from anki_bridge.action.tag import add_tags, remove_tags

if TYPE_CHECKING:
	from pathlib import Path

	from anki.collection import Collection

	from anki_bridge.desktop.place import DesktopPlace

type Handler = Callable[[Collection, dict[str, object]], object]


def handler_map(
	directory: Path, sleep: Callable[[float], None], place: DesktopPlace
) -> Mapping[str, Handler]:
	return {
		"addNote": add_note,
		"findNotes": find_notes,
		"notesInfo": notes_info,
		"updateNoteFields": update_note_fields,
		"deleteNotes": delete_notes,
		"addTags": add_tags,
		"removeTags": remove_tags,
		"createDeck": create_deck,
		"modelNames": model_names,
		"modelFieldNames": model_field_names,
		"modelStyling": model_styling,
		"modelTemplates": model_templates,
		"createModel": create_model,
		"modelFieldAdd": model_field_add,
		"modelTemplateAdd": model_template_add,
		"updateModelTemplates": update_model_templates,
		"updateModelStyling": update_model_styling,
		"cardsInfo": cards_info,
		"getReviewsOfCards": reviews_of_cards,
		"setSpecificValueOfCard": set_specific_value_of_card,
		"setCardFlag": set_card_flag,
		"storeMediaFile": store_media_file,
		"retrieveMediaFile": retrieve_media_file,
		"login": partial(login, directory),
		"schemaChanged": schema_changed,
		"getSettings": get_settings,
		"setSettings": set_settings,
		"optimizeFsrs": optimize_fsrs,
		"sync": partial(sync, directory, sleep),
		"getDesktopSetting": partial(get_desktop_setting, place),
		"setDesktopSetting": partial(set_desktop_setting, place),
	}
