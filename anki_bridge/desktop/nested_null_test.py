from anki_bridge.desktop.nested_null import drop_nested_null


def test_nested_nulls_are_dropped_at_every_depth() -> None:
	value = {"a": None, "b": [1, None, {"c": None, "d": [None]}], "e": {"f": 1}}
	assert drop_nested_null(value) == {"b": [1, {"d": []}], "e": {"f": 1}}


def test_scalar_is_kept() -> None:
	assert drop_nested_null("vity") == "vity"
