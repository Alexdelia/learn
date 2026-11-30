import json
from io import StringIO
from typing import TYPE_CHECKING, override

from anki_bridge.serve import serve

if TYPE_CHECKING:
	from anki.collection import Collection

	from anki_bridge.handler_map import Handler


class FlushCountingWriter(StringIO):
	def __init__(self) -> None:
		super().__init__()
		self.flush_count = 0

	@override
	def flush(self) -> None:
		self.flush_count += 1
		super().flush()


def echo(_collection: Collection, params: dict[str, object]) -> object:
	return params["value"]


def explode(_collection: Collection, _params: dict[str, object]) -> object:
	message = "boom"
	raise ValueError(message)


def lose_key(_collection: Collection, _params: dict[str, object]) -> object:
	return {}["note"]


def fail_silently(_collection: Collection, _params: dict[str, object]) -> object:
	raise AssertionError


def refuse_sync(_collection: Collection, _params: dict[str, object]) -> object:
	message = "Sync status: full"
	raise RuntimeError(message)


HANDLER_MAP: dict[str, Handler] = {
	"echo": echo,
	"explode": explode,
	"fail_silently": fail_silently,
	"lose_key": lose_key,
	"refuse_sync": refuse_sync,
}


def request(action: str, params: dict[str, object]) -> str:
	return json.dumps({"action": action, "version": 6, "params": params}) + "\n"


def reply_list(writer: StringIO) -> list[object]:
	return [json.loads(line) for line in writer.getvalue().splitlines()]


def test_serve_answers_each_line_in_order(collection: Collection) -> None:
	reader = StringIO(request("echo", {"value": 1}) + request("echo", {"value": "two"}))
	writer = FlushCountingWriter()
	serve(reader, writer, HANDLER_MAP, collection)
	assert writer.getvalue().endswith("\n")
	assert reply_list(writer) == [
		{"result": 1, "error": None},
		{"result": "two", "error": None},
	]
	assert writer.flush_count == len(reply_list(writer))


def test_serve_reports_unknown_action(collection: Collection) -> None:
	writer = StringIO()
	serve(StringIO(request("sync", {})), writer, HANDLER_MAP, collection)
	assert reply_list(writer) == [
		{"result": None, "error": "unsupported action: sync"},
	]


def test_serve_reports_bad_json_and_continues(collection: Collection) -> None:
	reader = StringIO("not json\n" + request("echo", {"value": 3}))
	writer = StringIO()
	serve(reader, writer, HANDLER_MAP, collection)
	bad, good = reply_list(writer)
	assert isinstance(bad, dict)
	assert bad["result"] is None
	assert bad["error"]
	assert good == {"result": 3, "error": None}


def test_serve_reports_handler_exception_and_continues(collection: Collection) -> None:
	reader = StringIO(request("explode", {}) + request("echo", {"value": 4}))
	writer = StringIO()
	serve(reader, writer, HANDLER_MAP, collection)
	assert reply_list(writer) == [
		{"result": None, "error": "boom"},
		{"result": 4, "error": None},
	]


def test_serve_returns_at_eof(collection: Collection) -> None:
	writer = StringIO()
	serve(StringIO(""), writer, HANDLER_MAP, collection)
	assert writer.getvalue() == ""


def error_of(action: str, collection: Collection) -> object:
	writer = StringIO()
	serve(StringIO(request(action, {})), writer, HANDLER_MAP, collection)
	[reply] = reply_list(writer)
	assert isinstance(reply, dict)
	return reply["error"]


def test_serve_names_type_of_foreign_exception(collection: Collection) -> None:
	assert error_of("lose_key", collection) == "KeyError: 'note'"


def test_serve_names_type_of_exception_without_text(collection: Collection) -> None:
	assert error_of("fail_silently", collection) == "AssertionError"


def test_serve_keeps_bridge_message_prefix(collection: Collection) -> None:
	assert error_of("refuse_sync", collection) == "Sync status: full"
