import json
import runpy
import sys
from io import StringIO
from typing import TYPE_CHECKING

from anki_bridge import main

if TYPE_CHECKING:
	from collections.abc import Callable, Mapping
	from pathlib import Path

	import pytest
	from anki.collection import Collection

	from anki_bridge.handler_map import Handler


def write_noise(_collection: Collection, _params: dict[str, object]) -> object:
	sys.stdout.write("noise\n")
	return "quiet"


def noisy_handler_map(
	_directory: Path, _sleep: Callable[[float], None]
) -> Mapping[str, Handler]:
	return {"noisy": write_noise}


def run_main_module(tmp_path: Path, monkeypatch: pytest.MonkeyPatch, line: str) -> None:
	monkeypatch.setenv("XDG_DATA_HOME", str(tmp_path))
	monkeypatch.setattr(sys, "stdin", StringIO(line))
	monkeypatch.setattr(sys, "stdout", sys.stdout)
	runpy.run_module("anki_bridge", run_name="__main__")


def test_main_module_serves_stdin(
	tmp_path: Path,
	monkeypatch: pytest.MonkeyPatch,
	capsys: pytest.CaptureFixture[str],
) -> None:
	run_main_module(tmp_path, monkeypatch, '{"action": "x", "version": 6}\n')
	assert json.loads(capsys.readouterr().out) == {
		"result": None,
		"error": "unsupported action: x",
	}
	assert (tmp_path / "learn" / "collection.anki2").is_file()


def test_main_module_sends_library_output_to_stderr(
	tmp_path: Path,
	monkeypatch: pytest.MonkeyPatch,
	capsys: pytest.CaptureFixture[str],
) -> None:
	monkeypatch.setattr(main, "handler_map", noisy_handler_map)
	run_main_module(tmp_path, monkeypatch, '{"action": "noisy", "version": 6}\n')
	captured = capsys.readouterr()
	assert captured.out == '{"result": "quiet", "error": null}\n'
	assert "noise" in captured.err
