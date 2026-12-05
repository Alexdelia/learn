from collections.abc import MutableSequence
from dataclasses import dataclass
from functools import reduce
from typing import TYPE_CHECKING

from anki_bridge.setting.codec import IDENTITY, Codec

if TYPE_CHECKING:
	from collections.abc import Iterable, Mapping

	from google.protobuf.message import Message

type EncodedFieldList = list[tuple[Field, object]]


@dataclass(frozen=True)
class Field:
	section: str
	key: str
	name: str
	codec: Codec = IDENTITY
	optional: bool = False


def read_field(message: Message, field: Field) -> object:
	parent, leaf = _locate(message, field.name)
	if field.optional and not parent.HasField(leaf):
		return None
	return field.codec.to_json(getattr(parent, leaf))


def read_section_map(
	message: Message, field_list: Iterable[Field]
) -> dict[str, dict[str, object]]:
	result: dict[str, dict[str, object]] = {}
	for field in field_list:
		result.setdefault(field.section, {})[field.key] = read_field(message, field)
	return result


def encode_section_map(
	field_by_path: Mapping[tuple[str, str], Field],
	section_map: Mapping[str, Mapping[str, object]],
	owner: str,
) -> EncodedFieldList:
	encoded_list: EncodedFieldList = []
	for section, key_value in section_map.items():
		for key, value in key_value.items():
			field = field_by_path.get((section, key))
			if field is None:
				message = f"unknown setting: {owner}/{section}/{key}"
				raise ValueError(message)
			try:
				encoded = _encode(field, value)
			except ValueError as error:
				message = f"{owner}/{section}/{key}: {error}"
				raise ValueError(message) from error
			encoded_list.append((field, encoded))
	return encoded_list


def write_encoded(message: Message, encoded_list: EncodedFieldList) -> None:
	for field, encoded in encoded_list:
		parent, leaf = _locate(message, field.name)
		current = getattr(parent, leaf)
		if encoded is None:
			parent.ClearField(leaf)
		elif isinstance(current, MutableSequence):
			current[:] = encoded
		else:
			setattr(parent, leaf, encoded)


def _encode(field: Field, value: object) -> object:
	if field.optional and value is None:
		return None
	return field.codec.from_json(value)


def _locate(message: Message, name: str) -> tuple[Message, str]:
	*path, leaf = name.split(".")
	return reduce(getattr, path, message), leaf
