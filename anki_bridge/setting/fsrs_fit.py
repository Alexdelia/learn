from datetime import UTC, date, datetime, time
from typing import TYPE_CHECKING

from anki_bridge.setting.deck_section import PRESET_BY_PATH
from anki_bridge.setting.deck_setting import deck_id_of
from anki_bridge.setting.field import read_field
from anki_bridge.setting.preset import deck_limit, own_preset, save_preset

if TYPE_CHECKING:
	from anki.collection import Collection
	from anki.deck_config_pb2 import DeckConfig

WEIGHT_FIELD = PRESET_BY_PATH["fsrs", "weight"]
MS_PER_SECOND = 1000
CHANGED = "changed"
UNCHANGED = "unchanged"
DECLINED = "declined"


def optimize_deck(collection: Collection, deck_name: str) -> dict[str, object]:
	deck_id = deck_id_of(collection, deck_name)
	preset = own_preset(collection, deck_id, deck_name)
	config = preset.config
	fitted = _fit(collection, deck_name, config, list(config.fsrs_params_6))
	outcome = _outcome(collection, deck_name, config, fitted)
	if outcome == CHANGED:
		config.fsrs_params_6[:] = fitted
		save_preset(collection, deck_id, preset, deck_limit(collection, deck_id))
	return {"outcome": outcome, "weight": read_field(config, WEIGHT_FIELD)}


def _outcome(
	collection: Collection,
	deck_name: str,
	config: DeckConfig.Config,
	fitted: list[float],
) -> str:
	current = list(config.fsrs_params_6)
	if fitted and fitted != current:
		return CHANGED
	if current and _fit(collection, deck_name, config, []):
		return UNCHANGED
	return DECLINED


def _fit(
	collection: Collection,
	deck_name: str,
	config: DeckConfig.Config,
	current: list[float],
) -> list[float]:
	response = collection._backend.compute_fsrs_params(
		search=config.param_search or f'preset:"{deck_name}" -is:suspended',
		current_params=current,
		ignore_revlogs_before_ms=_start_ms(config.ignore_revlogs_before_date),
		num_of_relearning_steps=len(config.relearn_steps),
		health_check=False,
	)
	return list(response.params)


def _start_ms(day: str) -> int:
	if not day:
		return 0
	start = datetime.combine(date.fromisoformat(day), time(), UTC)
	return int(start.timestamp()) * MS_PER_SECOND
