from typing import TYPE_CHECKING

from anki.deck_config_pb2 import (
	UPDATE_DECK_CONFIGS_MODE_NORMAL,
	DeckConfig,
	DeckConfigsForUpdate,
	UpdateDeckConfigsRequest,
)

if TYPE_CHECKING:
	from anki.collection import Collection
	from anki.decks import DeckId

type DeckLimit = DeckConfigsForUpdate.CurrentDeck.Limits


def own_preset(collection: Collection, deck_id: DeckId, name: str) -> DeckConfig:
	option = collection.decks.get_deck_configs_for_update(deck_id)
	preset_list = [item.config for item in option.all_config]
	current = _current_preset(option)
	if current.name == name:
		return current
	chosen = next((preset for preset in preset_list if preset.name == name), None)
	if chosen is None:
		chosen = DeckConfig()
		chosen.CopyFrom(current)
		chosen.id = 0
		chosen.name = name
	save_preset(collection, deck_id, chosen, option.current_deck.limits)
	return own_preset(collection, deck_id, name)


def preset_moved_off(collection: Collection, deck_id: DeckId, name: str) -> str | None:
	option = collection.decks.get_deck_configs_for_update(deck_id)
	current = _current_preset(option).name
	is_away = current != name and any(
		item.config.name == name for item in option.all_config
	)
	return current if is_away else None


def _current_preset(option: DeckConfigsForUpdate) -> DeckConfig:
	return next(
		item.config
		for item in option.all_config
		if item.config.id == option.current_deck.config_id
	)


def deck_limit(collection: Collection, deck_id: DeckId) -> DeckLimit:
	limit = DeckConfigsForUpdate.CurrentDeck.Limits()
	limit.CopyFrom(
		collection.decks.get_deck_configs_for_update(deck_id).current_deck.limits
	)
	return limit


def save_preset(
	collection: Collection, deck_id: DeckId, preset: DeckConfig, limit: DeckLimit
) -> None:
	option = collection.decks.get_deck_configs_for_update(deck_id)
	collection.decks.update_deck_configs(
		UpdateDeckConfigsRequest(
			target_deck_id=deck_id,
			configs=[preset],
			mode=UPDATE_DECK_CONFIGS_MODE_NORMAL,
			limits=limit,
			new_cards_ignore_review_limit=option.new_cards_ignore_review_limit,
			apply_all_parent_limits=option.apply_all_parent_limits,
			fsrs=option.fsrs,
			fsrs_health_check=option.fsrs_health_check,
			card_state_customizer=option.card_state_customizer,
		)
	)
