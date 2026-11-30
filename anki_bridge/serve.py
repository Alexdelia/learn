from typing import TYPE_CHECKING, TextIO

from anki_bridge.envelope import failure, parse, success

if TYPE_CHECKING:
	from collections.abc import Mapping

	from anki.collection import Collection

	from anki_bridge.handler_map import Handler

BRIDGE_EXCEPTION_SET = frozenset({RuntimeError, ValueError})


def serve(
	reader: TextIO,
	writer: TextIO,
	handler_map: Mapping[str, Handler],
	collection: Collection,
) -> None:
	for line in reader:
		writer.write(_reply(line, handler_map, collection) + "\n")
		writer.flush()


def _reply(
	line: str, handler_map: Mapping[str, Handler], collection: Collection
) -> str:
	try:
		action, params = parse(line)
		handler = handler_map.get(action)
		if handler is None:
			return failure(f"unsupported action: {action}")
		return success(handler(collection, params))
	except Exception as exception:
		return failure(_message(exception))


def _message(exception: Exception) -> str:
	text = str(exception)
	if text and type(exception) in BRIDGE_EXCEPTION_SET:
		return text
	name = type(exception).__name__
	return f"{name}: {text}" if text else name
