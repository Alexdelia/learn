import json

from anki_bridge.envelope import failure, parse, success


def test_parse_reads_action_and_params() -> None:
	line = '{"action": "findNotes", "version": 6, "params": {"query": "deck:x"}}\n'
	assert parse(line) == ("findNotes", {"query": "deck:x"})


def test_parse_defaults_params_to_empty() -> None:
	assert parse('{"action": "modelNames", "version": 6}') == ("modelNames", {})


def test_success_line_has_null_error() -> None:
	line = success([1, 2])
	assert "\n" not in line
	assert json.loads(line) == {"result": [1, 2], "error": None}


def test_failure_line_has_null_result() -> None:
	line = failure("boom")
	assert "\n" not in line
	assert json.loads(line) == {"result": None, "error": "boom"}
