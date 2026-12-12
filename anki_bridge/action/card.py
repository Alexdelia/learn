from typing import TYPE_CHECKING, cast

from anki.cards import CardId
from anki.errors import NotFoundError

if TYPE_CHECKING:
	from anki.collection import Collection
	from anki.dbproxy import DBProxy

CLOSED_MESSAGE = "collection is closed"
FLAG_RANGE = range(8)

REVIEW_KEY_LIST = ["id", "usn", "ease", "ivl", "lastIvl", "factor", "time", "type"]
REVIEW_QUERY = (
	"select id, usn, ease, ivl, lastIvl, factor, time, type"
	" from revlog where cid = ? order by id"
)
GUARDED_KEY_SET = frozenset(
	{
		"did",
		"id",
		"ivl",
		"lapses",
		"left",
		"mod",
		"nid",
		"odid",
		"odue",
		"ord",
		"queue",
		"reps",
		"type",
		"usn",
	}
)


def cards_info(
	collection: Collection, params: dict[str, object]
) -> list[dict[str, object]]:
	return [
		_card_info(collection, CardId(card_id))
		for card_id in cast("list[int]", params["cards"])
	]


def reviews_of_cards(
	collection: Collection, params: dict[str, object]
) -> dict[str, list[dict[str, object]]]:
	database = _open_database(collection)
	return {
		str(card_id): [
			dict(zip(REVIEW_KEY_LIST, row, strict=True))
			for row in database.all(REVIEW_QUERY, card_id)
		]
		for card_id in cast("list[int]", params["cards"])
	}


def set_specific_value_of_card(
	collection: Collection, params: dict[str, object]
) -> bool | list[object]:
	if not _is_accepted(params):
		return False
	card_id = CardId(cast("int", params["card"]))
	try:
		card = collection.get_card(card_id)
	except NotFoundError:
		return [[False, f"card was not found: {card_id}"]]
	key_list = cast("list[str]", params["keys"])
	value_list = cast("list[object]", params["newValues"])
	for key, value in zip(key_list, value_list, strict=True):
		setattr(card, key, value)
	collection.update_card(card, skip_undo_entry=True)
	return [True]


def set_card_flag(collection: Collection, params: dict[str, object]) -> None:
	flag = cast("int", params["flag"])
	if flag not in FLAG_RANGE:
		message = f"flag out of range: {flag}"
		raise ValueError(message)
	card_id_list = [CardId(card_id) for card_id in cast("list[int]", params["cards"])]
	collection.set_user_flag_for_cards(flag, card_id_list)


def _is_accepted(params: dict[str, object]) -> bool:
	key_list = params["keys"]
	value_list = params["newValues"]
	if (
		isinstance(params["card"], list)
		or not isinstance(key_list, list)
		or not isinstance(value_list, list)
		or len(key_list) != len(value_list)
	):
		return False
	return bool(params.get("warning_check")) or not GUARDED_KEY_SET.intersection(
		key_list
	)


def _open_database(collection: Collection) -> DBProxy:
	if collection.db is None:
		raise ValueError(CLOSED_MESSAGE)
	return collection.db


def _card_info(collection: Collection, card_id: CardId) -> dict[str, object]:
	try:
		card = collection.get_card(card_id)
	except NotFoundError:
		return {}
	return {
		"cardId": card.id,
		"note": card.nid,
		"ord": card.ord,
		"type": card.type,
		"due": card.due,
		"interval": card.ivl,
		"lapses": card.lapses,
		"flag": card.user_flag(),
	}
