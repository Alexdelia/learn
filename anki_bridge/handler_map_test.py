import time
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
from anki_bridge.handler_map import handler_map
from anki_bridge.test_support.desktop_place import place_at

if TYPE_CHECKING:
	from pathlib import Path


def test_handler_map_holds_every_action(tmp_path: Path) -> None:
	place = place_at(tmp_path)
	mapping = dict(handler_map(tmp_path, time.sleep, place))
	login_handler = mapping.pop("login")
	sync_handler = mapping.pop("sync")
	get_desktop_handler = mapping.pop("getDesktopSetting")
	set_desktop_handler = mapping.pop("setDesktopSetting")
	assert isinstance(login_handler, partial)
	assert isinstance(sync_handler, partial)
	assert isinstance(get_desktop_handler, partial)
	assert isinstance(set_desktop_handler, partial)
	assert (login_handler.func, login_handler.args) == (login, (tmp_path,))
	assert (sync_handler.func, sync_handler.args) == (sync, (tmp_path, time.sleep))
	assert (get_desktop_handler.func, get_desktop_handler.args) == (
		get_desktop_setting,
		(place,),
	)
	assert (set_desktop_handler.func, set_desktop_handler.args) == (
		set_desktop_setting,
		(place,),
	)
	assert login_handler.keywords == sync_handler.keywords == {}
	assert get_desktop_handler.keywords == set_desktop_handler.keywords == {}
	assert mapping == {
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
		"schemaChanged": schema_changed,
		"getSettings": get_settings,
		"setSettings": set_settings,
		"optimizeFsrs": optimize_fsrs,
	}
