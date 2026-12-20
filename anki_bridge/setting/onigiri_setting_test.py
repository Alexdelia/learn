from typing import TYPE_CHECKING

import pytest

from anki_bridge.setting.onigiri_setting import (
	prepare_onigiri,
	read_onigiri,
	write_onigiri,
)

if TYPE_CHECKING:
	from anki.collection import Collection

LATER_VALUE = 1.5


def test_read_holds_synced_keys_only(collection: Collection) -> None:
	collection.set_config("onigiri_a", {"b": [1, 2]})
	collection.set_config("modern_menu_userName", "x")
	collection.set_config("collapseTime", 1)
	assert read_onigiri(collection) == {"onigiri_a": {"b": [1, 2]}}


def test_write_removes_null_and_sets_value(collection: Collection) -> None:
	collection.set_config("onigiri_a", 1)
	write_onigiri(collection, {"onigiri_a": None, "onigiri_c": LATER_VALUE})
	assert collection.get_config("onigiri_a", "gone") == "gone"
	assert collection.get_config("onigiri_c") == LATER_VALUE


def test_prepare_rejects_key_outside_the_rule() -> None:
	with pytest.raises(ValueError, match="not an Onigiri key: collection/onigiri/fsrs"):
		prepare_onigiri({"fsrs": True})


def test_prepare_rejects_study_record() -> None:
	with pytest.raises(ValueError, match="collection/onigiri/ba_tasks"):
		prepare_onigiri({"ba_tasks": []})


def test_prepare_returns_the_change() -> None:
	assert prepare_onigiri({"onigiri_x": 2}) == {"onigiri_x": 2}
