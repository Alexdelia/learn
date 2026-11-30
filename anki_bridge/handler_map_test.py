import time
from typing import TYPE_CHECKING

from anki_bridge.handler_map import handler_map

if TYPE_CHECKING:
	from pathlib import Path


def test_handler_map_holds_no_action_yet(tmp_path: Path) -> None:
	assert dict(handler_map(tmp_path, time.sleep)) == {}
