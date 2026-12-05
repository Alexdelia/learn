import re
import struct
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any, NoReturn

if TYPE_CHECKING:
	from collections.abc import Callable, Iterable, Mapping

	from google.protobuf.descriptor import EnumDescriptor

SECOND_PER_UNIT = {"s": 1, "m": 60, "h": 3600, "d": 86400}
DURATION_PATTERN = re.compile(r"(\d+)([smhd])")
FLOAT32_DIGIT_LIMIT = 9
UNSIGNED_32_LIMIT = 2**32


@dataclass(frozen=True)
class Codec:
	to_json: Callable[[Any], object]
	from_json: Callable[[object], Any]


def _reject(expected: str, value: object) -> NoReturn:
	message = f"expected {expected}: {value!r}"
	raise ValueError(message)


def _identity(value: object) -> object:
	return value


def _list_of(value: object, label: str) -> list[Any]:
	if isinstance(value, list):
		return value
	return _reject(f"a {label} list", value)


def _number(value: object) -> float:
	if isinstance(value, int | float) and not isinstance(value, bool):
		return float(value)
	return _reject("a number", value)


def _boolean(value: object) -> bool:
	if isinstance(value, bool):
		return value
	return _reject("a boolean", value)


def _text(value: object) -> str:
	if isinstance(value, str):
		return value
	return _reject("a string", value)


def _integer(value: object) -> int:
	whole = int(value) if isinstance(value, float) and value.is_integer() else value
	if (
		isinstance(whole, int)
		and not isinstance(whole, bool)
		and 0 <= whole < UNSIGNED_32_LIMIT
	):
		return whole
	return _reject("an unsigned 32-bit integer", value)


def _shortest_float32(value: float) -> float:
	exact = struct.pack("f", value)
	candidate_iter = (
		float(f"{value:.{digit}g}") for digit in range(1, FLOAT32_DIGIT_LIMIT + 1)
	)
	return next(
		candidate
		for candidate in candidate_iter
		if struct.pack("f", candidate) == exact
	)


def _float32_list_to_json(value: Iterable[float]) -> list[float]:
	return [_shortest_float32(item) for item in value]


def _format_duration(minute: float) -> str:
	second = round(minute * 60)
	if second == 0:
		return "0m"
	for unit in ("d", "h", "m"):
		if second % SECOND_PER_UNIT[unit] == 0:
			return f"{second // SECOND_PER_UNIT[unit]}{unit}"
	return f"{second}s"


def _parse_duration(text: object) -> float:
	match = DURATION_PATTERN.fullmatch(text) if isinstance(text, str) else None
	if match is None:
		return _reject("a duration such as 10m, 2h or 1d", text)
	return int(match[1]) * SECOND_PER_UNIT[match[2]] / 60


IDENTITY = Codec(_identity, _identity)
INTEGER = Codec(_identity, _integer)
BOOLEAN = Codec(_identity, _boolean)
TEXT = Codec(_identity, _text)
FLOAT32 = Codec(_shortest_float32, _number)
FLOAT32_LIST = Codec(
	_float32_list_to_json,
	lambda value: [_number(item) for item in _list_of(value, "number")],
)
DURATION_LIST = Codec(
	lambda value: [_format_duration(item) for item in value],
	lambda value: [_parse_duration(item) for item in _list_of(value, "duration")],
)


def enum_codec(
	descriptor: EnumDescriptor, alias: Mapping[str, str] | None = None
) -> Codec:
	prefix = re.sub(r"(?<!^)(?=[A-Z])", "_", descriptor.name).upper() + "_"
	rename = alias or {}
	name_by_number: dict[int, str] = {}
	for value in descriptor.values:
		derived = value.name.removeprefix(prefix).lower()
		name_by_number[value.number] = rename.get(derived, derived)
	number_by_name = {name: number for number, name in name_by_number.items()}

	def from_json(value: object) -> int:
		if isinstance(value, str) and value in number_by_name:
			return number_by_name[value]
		return _reject(f"one of {', '.join(sorted(number_by_name))}", value)

	return Codec(name_by_number.__getitem__, from_json)
