from collections.abc import Callable, Mapping
from typing import TYPE_CHECKING

if TYPE_CHECKING:
	from pathlib import Path

	from anki.collection import Collection

type Handler = Callable[[Collection, dict[str, object]], object]


def handler_map(
	_directory: Path, _sleep: Callable[[float], None]
) -> Mapping[str, Handler]:
	return dict[str, Handler]()
