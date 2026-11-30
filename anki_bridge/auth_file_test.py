import stat
from typing import TYPE_CHECKING

import pytest
from anki.sync import SyncAuth

from anki_bridge import auth_file
from anki_bridge.auth_file import AUTH_FILE, UnreadableAuthError, load, save

if TYPE_CHECKING:
	from pathlib import Path

OWNER_ONLY_MODE = 0o600


def mode(path: Path) -> int:
	return stat.S_IMODE(path.stat().st_mode)


def test_save_creates_file_mode_600(tmp_path: Path) -> None:
	save(tmp_path, SyncAuth(hkey="key"))
	assert mode(tmp_path / AUTH_FILE) == OWNER_ONLY_MODE


def test_save_narrows_wider_existing_file(tmp_path: Path) -> None:
	path = tmp_path / AUTH_FILE
	path.write_text("{}")
	path.chmod(0o644)
	save(tmp_path, SyncAuth(hkey="key"))
	assert mode(path) == OWNER_ONLY_MODE


def test_load_missing_is_none(tmp_path: Path) -> None:
	assert load(tmp_path) is None


def test_save_then_load_round_trips(tmp_path: Path) -> None:
	auth = SyncAuth(hkey="key", endpoint="http://127.0.0.1:1/")
	save(tmp_path, auth)
	assert load(tmp_path) == auth


def test_save_then_load_keeps_default_endpoint(tmp_path: Path) -> None:
	save(tmp_path, SyncAuth(hkey="key"))
	loaded = load(tmp_path)
	assert loaded == SyncAuth(hkey="key")
	assert loaded is not None
	assert not loaded.HasField("endpoint")


def test_save_leaves_no_temporary_file(tmp_path: Path) -> None:
	save(tmp_path, SyncAuth(hkey="key"))
	save(tmp_path, SyncAuth(hkey="other"))
	assert [path.name for path in tmp_path.iterdir()] == [AUTH_FILE]


def fail_dump(_value: object, _file: object) -> None:
	message = "disk full"
	raise OSError(message)


def test_save_failure_removes_temporary_file(
	tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
	monkeypatch.setattr(auth_file.json, "dump", fail_dump)
	with pytest.raises(OSError, match="disk full"):
		save(tmp_path, SyncAuth(hkey="key"))
	assert list(tmp_path.iterdir()) == []


@pytest.mark.parametrize("content", ["", '{"hkey": "key"', "{}", "[]", '{"hkey": 1}'])
def test_load_unreadable_fails(tmp_path: Path, content: str) -> None:
	(tmp_path / AUTH_FILE).write_text(content)
	with pytest.raises(UnreadableAuthError, match=AUTH_FILE):
		load(tmp_path)
