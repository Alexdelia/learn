from contextlib import ExitStack
from typing import TYPE_CHECKING

import pytest

from anki_bridge.test_support.sync_server import running_sync_server

if TYPE_CHECKING:
	from pathlib import Path


def test_running_sync_server_fails_when_server_exits(tmp_path: Path) -> None:
	base = tmp_path / "file"
	base.write_text("")
	with ExitStack() as stack, pytest.raises(RuntimeError, match="sync server exited"):
		stack.enter_context(running_sync_server(base))


def test_running_sync_server_fails_after_attempt_limit(tmp_path: Path) -> None:
	with (
		ExitStack() as stack,
		pytest.raises(RuntimeError, match="sync server not listening on"),
	):
		stack.enter_context(running_sync_server(tmp_path, attempt_limit=0))
