from typing import TYPE_CHECKING

if TYPE_CHECKING:
	from anki.collection import Collection


def create_deck(collection: Collection, params: dict[str, object]) -> int | None:
	return collection.decks.id(str(params["deck"]))
