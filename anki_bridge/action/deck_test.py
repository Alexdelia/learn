from typing import TYPE_CHECKING

from anki_bridge.action.deck import create_deck

if TYPE_CHECKING:
	from anki.collection import Collection


def deck_name_list(collection: Collection) -> list[str]:
	return [deck.name for deck in collection.decks.all_names_and_ids()]


def test_create_deck_returns_its_id(collection: Collection) -> None:
	deck_id = create_deck(collection, {"deck": "Chemistry"})
	assert collection.decks.id_for_name("Chemistry") == deck_id


def test_create_deck_twice_keeps_one_deck(collection: Collection) -> None:
	first = create_deck(collection, {"deck": "Chemistry"})
	second = create_deck(collection, {"deck": "Chemistry"})
	assert first == second
	assert deck_name_list(collection).count("Chemistry") == 1
