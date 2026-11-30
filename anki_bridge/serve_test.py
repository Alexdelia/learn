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


HANDLER_MAP: dict[str, Handler] = {"echo": echo, "explode": explode}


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
