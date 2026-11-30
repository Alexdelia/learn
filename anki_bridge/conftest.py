from typing import TYPE_CHECKING

import pytest
from anki.collection import Collection

if TYPE_CHECKING:
	from collections.abc import Iterator
	from pathlib import Path


@pytest.fixture
def collection(tmp_path: Path) -> Iterator[Collection]:
	opened = Collection(str(tmp_path / "collection.anki2"))
	yield opened
	opened.close()
