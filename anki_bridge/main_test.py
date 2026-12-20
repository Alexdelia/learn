import json
import time
from io import StringIO
from typing import TYPE_CHECKING, override

import pytest
from anki.collection import Collection

from anki_bridge import main
from anki_bridge.main import run

if TYPE_CHECKING:
	from collections.abc import Callable, Mapping
	from pathlib import Path

	from anki_bridge.desktop.place import DesktopPlace
	from anki_bridge.handler_map import Handler

KEEP_REQUEST = '{"action": "keep"}\n'


class ClosedWriter(StringIO):
	@override
	def write(self, _text: str) -> int:
		message = "writer closed"
		raise OSError(message)


class CollectionKeeper:
	def __init__(self) -> None:
		self.kept_list: list[Collection] = []

	def handler_map(
		self,
		_directory: Path,
		_sleep: Callable[[float], None],
		_place: DesktopPlace,
	) -> Mapping[str, Handler]:
		return {"keep": self.keep}

	def keep(self, collection: Collection, _params: dict[str, object]) -> object:
		self.kept_list.append(collection)
		return None


def keep_collection(monkeypatch: pytest.MonkeyPatch) -> CollectionKeeper:
	keeper = CollectionKeeper()
	monkeypatch.setattr(main, "handler_map", keeper.handler_map)
	return keeper


def reopen(tmp_path: Path) -> None:
	Collection(str(tmp_path / "learn" / "collection.anki2")).close()


def test_run_creates_collection_in_data_dir(tmp_path: Path) -> None:
	writer = StringIO()
	run(
		StringIO('{"action": "x"}\n'),
		writer,
		{"XDG_DATA_HOME": str(tmp_path)},
		time.sleep,
	)
	assert (tmp_path / "learn" / "collection.anki2").is_file()
	assert json.loads(writer.getvalue()) == {
		"result": None,
		"error": "unsupported action: x",
	}


def test_run_closes_collection_after_eof(
	tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
	keeper = keep_collection(monkeypatch)
	run(
		StringIO(KEEP_REQUEST), StringIO(), {"XDG_DATA_HOME": str(tmp_path)}, time.sleep
	)
	reopen(tmp_path)
	assert len(keeper.kept_list) == 1


def test_run_closes_collection_when_writer_fails(
	tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
	keeper = keep_collection(monkeypatch)
	with pytest.raises(OSError, match="writer closed"):
		run(
			StringIO(KEEP_REQUEST),
			ClosedWriter(),
			{"XDG_DATA_HOME": str(tmp_path)},
			time.sleep,
		)
	reopen(tmp_path)
	assert len(keeper.kept_list) == 1
