from typing import TYPE_CHECKING

import pytest
from anki.errors import SyncError
from anki.sync import SyncAuth

from anki_bridge.action.login import login
from anki_bridge.auth_file import AUTH_FILE, load
from anki_bridge.test_support.sync_server import PASSCODE, USERNAME

if TYPE_CHECKING:
	from pathlib import Path

	from anki.collection import Collection


def test_login_saves_auth(
	tmp_path: Path, collection: Collection, sync_server: str
) -> None:
	params: dict[str, object] = {
		"username": USERNAME,
		"password": PASSCODE,
		"endpoint": sync_server,
	}
	assert login(tmp_path, collection, params) is None
	auth = load(tmp_path)
	assert auth is not None
	assert auth.hkey
	assert auth.endpoint == sync_server


def test_login_wrong_password_fails_and_saves_nothing(
	tmp_path: Path, collection: Collection, sync_server: str
) -> None:
	params: dict[str, object] = {
		"username": USERNAME,
		"password": "wrong",
		"endpoint": sync_server,
	}
	with pytest.raises(SyncError, match="password was incorrect"):
		login(tmp_path, collection, params)
	assert not (tmp_path / AUTH_FILE).exists()


def test_login_without_endpoint_uses_ankiweb_default(
	monkeypatch: pytest.MonkeyPatch, tmp_path: Path, collection: Collection
) -> None:
	endpoint_list: list[str | None] = []

	def fake_sync_login(
		_username: str, _password: str, endpoint: str | None
	) -> SyncAuth:
		endpoint_list.append(endpoint)
		return SyncAuth(hkey="key")

	monkeypatch.setattr(collection, "sync_login", fake_sync_login)
	params: dict[str, object] = {"username": USERNAME, "password": PASSCODE}
	login(tmp_path, collection, params)
	assert endpoint_list == [None]
	auth = load(tmp_path)
	assert auth == SyncAuth(hkey="key")
	assert auth is not None
	assert not auth.HasField("endpoint")
