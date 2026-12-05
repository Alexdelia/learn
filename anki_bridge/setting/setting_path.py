from typing import TYPE_CHECKING

if TYPE_CHECKING:
	from collections.abc import Mapping

DECK_PREFIX = "learn::"
COLLECTION_PART_COUNT = 2
DECK_PART_MINIMUM = 3

type SectionMap = Mapping[str, Mapping[str, object]]


def folder_of_deck(deck_name: str) -> str:
	if not deck_name.startswith(DECK_PREFIX):
		message = f"deck must be under {DECK_PREFIX}: {deck_name}"
		raise ValueError(message)
	return deck_name.removeprefix(DECK_PREFIX).replace("::", "/")


def split_setting(
	setting: SectionMap,
) -> tuple[dict[str, Mapping[str, object]], dict[str, dict[str, Mapping[str, object]]]]:
	collection: dict[str, Mapping[str, object]] = {}
	deck: dict[str, dict[str, Mapping[str, object]]] = {}
	for path, key_value in setting.items():
		part = path.split("/")
		if part[0] == "collection" and len(part) == COLLECTION_PART_COUNT:
			collection[part[1]] = key_value
		elif part[0] == "deck" and len(part) >= DECK_PART_MINIMUM:
			deck_name = DECK_PREFIX + "::".join(part[1:-1])
			deck.setdefault(deck_name, {})[part[-1]] = key_value
		else:
			message = f"unknown setting path: {path}"
			raise ValueError(message)
	return collection, deck
