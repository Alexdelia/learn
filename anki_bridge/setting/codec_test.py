import pytest
from anki.deck_config_pb2 import DeckConfig

from anki_bridge.setting.codec import (
	BOOLEAN,
	DURATION_LIST,
	FLOAT32,
	FLOAT32_LIST,
	INTEGER,
	TEXT,
	enum_codec,
)

LEECH_ENUM = DeckConfig.Config.DESCRIPTOR.fields_by_name["leech_action"].enum_type
MIX_ENUM = DeckConfig.Config.DESCRIPTOR.fields_by_name["new_mix"].enum_type


@pytest.mark.parametrize(
	("minute_list", "text_list"),
	[
		([0.0], ["0m"]),
		([0.5], ["30s"]),
		([1.0, 10.0], ["1m", "10m"]),
		([90.0], ["90m"]),
		([120.0], ["2h"]),
		([1440.0, 4320.0], ["1d", "3d"]),
		([], []),
	],
)
def test_duration_list_formats_minutes_and_parses_back(
	minute_list: list[float], text_list: list[str]
) -> None:
	assert DURATION_LIST.to_json(minute_list) == text_list
	assert DURATION_LIST.from_json(text_list) == minute_list


@pytest.mark.parametrize("bad", ["10", "m", "1.5h", "10x", "", "-5m"])
def test_duration_list_rejects_bad_text(bad: str) -> None:
	with pytest.raises(ValueError, match="duration"):
		DURATION_LIST.from_json([bad])


@pytest.mark.parametrize("bad", ["10m", [10], [None]])
def test_duration_list_rejects_non_text_list(bad: object) -> None:
	with pytest.raises(ValueError, match="duration"):
		DURATION_LIST.from_json(bad)


@pytest.mark.parametrize(
	("stored", "shown"),
	[(0.8999999761581421, 0.9), (2.5, 2.5), (1.0, 1.0), (0.0, 0.0)],
)
def test_float32_drops_binary_noise(stored: float, shown: float) -> None:
	assert FLOAT32.to_json(stored) == shown
	assert FLOAT32_LIST.to_json([stored, stored]) == [shown, shown]


@pytest.mark.parametrize(("given", "expected"), [(1, 1.0), (0.75, 0.75)])
def test_float32_accepts_int_and_float(given: float, expected: float) -> None:
	assert FLOAT32.from_json(given) == expected
	assert FLOAT32_LIST.from_json([given]) == [expected]


@pytest.mark.parametrize("bad", ["0.5", None, True])
def test_float32_rejects_non_number(bad: object) -> None:
	with pytest.raises(ValueError, match="number"):
		FLOAT32.from_json(bad)


@pytest.mark.parametrize("bad", [0.5, "0.5"])
def test_float32_list_rejects_non_list(bad: object) -> None:
	with pytest.raises(ValueError, match="list"):
		FLOAT32_LIST.from_json(bad)


@pytest.mark.parametrize("value", [20, 20.0])
def test_integer_accepts_integral_float(value: float) -> None:
	assert INTEGER.from_json(value) == int(value)
	assert isinstance(INTEGER.from_json(value), int)


@pytest.mark.parametrize("bad", [20.5, "20", None, True, -1, -1.0, 2**32, float(2**32)])
def test_integer_rejects_everything_else(bad: object) -> None:
	with pytest.raises(ValueError, match="integer"):
		INTEGER.from_json(bad)


def test_enum_codec_names_strip_the_enum_prefix() -> None:
	codec = enum_codec(MIX_ENUM)
	assert codec.to_json(
		MIX_ENUM.values_by_name["REVIEW_MIX_AFTER_REVIEWS"].number
	) == ("after_reviews")
	assert codec.from_json("after_reviews") == 1


def test_enum_codec_applies_alias() -> None:
	codec = enum_codec(LEECH_ENUM, {"tag_only": "tag"})
	assert codec.to_json(1) == "tag"
	assert codec.from_json("tag") == 1
	assert codec.from_json("suspend") == 0


@pytest.mark.parametrize("bad", ["tag_only", "nothing", 1, None])
def test_enum_codec_rejects_unknown_name(bad: object) -> None:
	codec = enum_codec(LEECH_ENUM, {"tag_only": "tag"})
	with pytest.raises(ValueError, match="one of suspend, tag"):
		codec.from_json(bad)


@pytest.mark.parametrize("value", [True, False])
def test_boolean_accepts_bool(value: object) -> None:
	assert BOOLEAN.from_json(value) is value
	assert BOOLEAN.to_json(value) is value


@pytest.mark.parametrize("bad", [1, 0, "yes", None])
def test_boolean_rejects_everything_else(bad: object) -> None:
	with pytest.raises(ValueError, match="boolean"):
		BOOLEAN.from_json(bad)


def test_text_accepts_only_string() -> None:
	assert TEXT.from_json("deck:learn") == "deck:learn"
	assert TEXT.to_json("") == ""


@pytest.mark.parametrize("bad", [5, None, ["a"]])
def test_text_rejects_everything_else(bad: object) -> None:
	with pytest.raises(ValueError, match="string"):
		TEXT.from_json(bad)


def test_integer_accepts_the_unsigned_32_bit_edges() -> None:
	assert INTEGER.from_json(0) == 0
	assert INTEGER.from_json(2**32 - 1) == 2**32 - 1
