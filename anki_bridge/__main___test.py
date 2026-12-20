import json
import runpy
import sys
from io import BytesIO, TextIOWrapper
from typing import TYPE_CHECKING

from anki_bridge import main

if TYPE_CHECKING:
	from collections.abc import Callable, Mapping
	from pathlib import Path

	import pytest
	from anki.collection import Collection

	from anki_bridge.desktop.place import DesktopPlace
	from anki_bridge.handler_map import Handler


def write_noise(_collection: Collection, _params: dict[str, object]) -> object:
	sys.stdout.write("noise\n")
	return "quiet"


def noisy_handler_map(
	_directory: Path, _sleep: Callable[[float], None], _place: DesktopPlace
) -> Mapping[str, Handler]:
	return {"noisy": write_noise}


def run_main_module(
	tmp_path: Path, monkeypatch: pytest.MonkeyPatch, request: bytes
) -> tuple[str, str]:
	reply_path = tmp_path / "reply"
	log_path = tmp_path / "log"
	latin_stdin = TextIOWrapper(BytesIO(request), encoding="latin-1")
	with (
		reply_path.open("w") as stdout_file,
		log_path.open("w") as stderr_file,
		monkeypatch.context() as patch,
	):
		patch.setenv("XDG_DATA_HOME", str(tmp_path))
		patch.setattr(sys, "stdin", latin_stdin)
		patch.setattr(sys, "stdout", stdout_file)
		patch.setattr(sys, "stderr", stderr_file)
		runpy.run_module("anki_bridge", run_name="__main__")
	return reply_path.read_text(encoding="utf-8"), log_path.read_text()


def test_main_module_serves_stdin(
	tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
	reply, _log = run_main_module(
		tmp_path, monkeypatch, b'{"action": "x", "version": 6}\n'
	)
	assert json.loads(reply) == {"result": None, "error": "unsupported action: x"}
	assert (tmp_path / "learn" / "collection.anki2").is_file()


def test_main_module_reads_utf8_whatever_stdin_encoding(
	tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
	request = '{"action": "\u00e9t\u00e9", "version": 6}\n'.encode()
	reply, _log = run_main_module(tmp_path, monkeypatch, request)
	assert json.loads(reply)["error"] == "unsupported action: \u00e9t\u00e9"


def test_main_module_sends_library_output_to_stderr(
	tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
	monkeypatch.setattr(main, "handler_map", noisy_handler_map)
	reply, log = run_main_module(
		tmp_path, monkeypatch, b'{"action": "noisy", "version": 6}\n'
	)
	assert reply == '{"result": "quiet", "error": null}\n'
	assert "noise" in log
