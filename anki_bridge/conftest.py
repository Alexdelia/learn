from typing import TYPE_CHECKING

import pytest
from anki.collection import Collection

from anki_bridge.collection_file import COLLECTION_FILE
from anki_bridge.test_support.sync_server import running_sync_server

if TYPE_CHECKING:
	from collections.abc import Iterator
	from pathlib import Path


@pytest.fixture
def collection(tmp_path: Path) -> Iterator[Collection]:
	opened = Collection(str(tmp_path / COLLECTION_FILE))
	yield opened
	opened.close()


@pytest.fixture
def second_collection(tmp_path: Path) -> Iterator[Collection]:
	directory = tmp_path / "second"
	directory.mkdir()
	opened = Collection(str(directory / COLLECTION_FILE))
	yield opened
	opened.close()


@pytest.fixture
def sync_server(tmp_path_factory: pytest.TempPathFactory) -> Iterator[str]:
	with running_sync_server(tmp_path_factory.mktemp("sync_base")) as endpoint:
		yield endpoint
