import time
from contextlib import contextmanager
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from anki.collection import Collection, MediaSyncStatus
from anki.errors import SyncError, SyncErrorKind
from anki.sync import SyncAuth, SyncOutput

from anki_bridge.action.login import login
from anki_bridge.action.model import model_field_add, model_field_names
from anki_bridge.action.note import add_note
from anki_bridge.action.sync import MEDIA_POLL_SECONDS, schema_changed, sync
from anki_bridge.auth_file import AUTH_FILE, load, save
from anki_bridge.collection_file import COLLECTION_FILE
from anki_bridge.test_support.sync_server import PASSCODE, USERNAME

if TYPE_CHECKING:
	from collections.abc import Generator

GOLD_FRONT = '<img src="gold.jpg">'
GOLD_DATA = b"Au"
MOVED_ENDPOINT = "http://127.0.0.1:2/"


def log_in(directory: Path, collection: Collection, endpoint: str) -> None:
	params: dict[str, object] = {
		"username": USERNAME,
		"password": PASSCODE,
		"endpoint": endpoint,
	}
	login(directory, collection, params)


@contextmanager
def opened_collection(directory: Path) -> Generator[Collection]:
	directory.mkdir()
	opened = Collection(str(directory / COLLECTION_FILE))
	try:
		yield opened
	finally:
		opened.close()


def add_basic_note(collection: Collection, front: str) -> None:
	note = {"deckName": "Default", "modelName": "Basic", "fields": {"Front": front}}
	add_note(collection, {"note": note})


def add_gold_note(collection: Collection) -> None:
	add_basic_note(collection, GOLD_FRONT)
	collection.media.write_data("gold.jpg", GOLD_DATA)


def gold_media(collection: Collection) -> Path:
	return Path(collection.media.dir()) / "gold.jpg"


def wait_for_media(collection: Collection) -> None:
	while collection.media_sync_status().active:
		time.sleep(MEDIA_POLL_SECONDS)


def upload(collection: Collection, endpoint: str) -> None:
	auth = collection.sync_login(USERNAME, PASSCODE, endpoint)
	output = collection.sync_collection(auth, sync_media=True)
	collection.close_for_full_sync()
	collection.full_upload_or_download(
		auth=auth, server_usn=output.server_media_usn, upload=True
	)
	collection.reopen(after_full_sync=True)
	collection.sync_collection(auth, sync_media=True)
	wait_for_media(collection)


def front_list(collection: Collection) -> list[str]:
	return [
		collection.get_note(note_id)["Front"] for note_id in collection.find_notes("")
	]


@contextmanager
def downloaded_collection(directory: Path, endpoint: str) -> Generator[Collection]:
	with opened_collection(directory) as fresh:
		log_in(directory, fresh, endpoint)
		sync(directory, time.sleep, fresh, {})
		yield fresh


def refusal_message(directory: Path, collection: Collection) -> str:
	with pytest.raises(RuntimeError, match=r"^Sync status") as refusal:
		sync(directory, time.sleep, collection, {})
	return str(refusal.value)


def output_of(required: int, new_endpoint: str = "") -> SyncOutput:
	return SyncOutput(required=required, new_endpoint=new_endpoint)


def test_sync_without_login_fails_with_auth_prefix(
	tmp_path: Path, collection: Collection
) -> None:
	with pytest.raises(RuntimeError, match=r"^sync: auth not configured"):
		sync(tmp_path, time.sleep, collection, {})


@pytest.mark.parametrize("content", ["", '{"hkey": "key"', "{}", "[]"])
def test_sync_with_unreadable_auth_fails_with_auth_prefix(
	tmp_path: Path, collection: Collection, content: str
) -> None:
	(tmp_path / AUTH_FILE).write_text(content)
	with pytest.raises(RuntimeError, match=r"^sync: auth not configured"):
		sync(tmp_path, time.sleep, collection, {})


def test_sync_first_run_downloads_server_collection(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	assert sync(tmp_path, time.sleep, collection, {}) is None
	assert front_list(collection) == [GOLD_FRONT]
	assert gold_media(collection).read_bytes() == GOLD_DATA


def test_sync_pushes_and_pulls_edits(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	sync(tmp_path, time.sleep, collection, {})
	note = collection.get_note(collection.find_notes("")[0])
	note["Front"] = "edited"
	collection.update_note(note)
	sync(tmp_path, time.sleep, collection, {})
	second_directory = tmp_path / "second"
	log_in(second_directory, second_collection, sync_server)
	sync(second_directory, time.sleep, second_collection, {})
	assert front_list(second_collection) == ["edited"]


def test_sync_refuses_full_upload(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(collection)
	log_in(tmp_path, collection, sync_server)
	refusal_message(tmp_path, collection)
	assert front_list(collection) == [GOLD_FRONT]
	second_directory = tmp_path / "second"
	log_in(second_directory, second_collection, sync_server)
	sync(second_directory, time.sleep, second_collection, {})
	assert front_list(second_collection) == []
	assert not gold_media(second_collection).exists()


def test_sync_refuses_full_sync(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	add_basic_note(collection, "local")
	log_in(tmp_path, collection, sync_server)
	refusal_message(tmp_path, collection)
	assert front_list(collection) == ["local"]
	with downloaded_collection(tmp_path / "fresh", sync_server) as fresh:
		assert front_list(fresh) == [GOLD_FRONT]


def test_sync_reset_as_told_keeps_server_media(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	sync(tmp_path, time.sleep, collection, {})
	second_collection.set_schema_modified()
	upload(second_collection, sync_server)
	message = refusal_message(tmp_path, collection)
	assert f"delete only {COLLECTION_FILE} in {tmp_path}" in message
	assert "collection.media" not in message
	collection.close()
	(tmp_path / COLLECTION_FILE).unlink()
	reset = Collection(str(tmp_path / COLLECTION_FILE))
	try:
		sync(tmp_path, time.sleep, reset, {})
	finally:
		reset.close()
	with downloaded_collection(tmp_path / "fresh", sync_server) as fresh:
		assert gold_media(fresh).read_bytes() == GOLD_DATA


def fake_sync(
	monkeypatch: pytest.MonkeyPatch,
	directory: Path,
	collection: Collection,
	*output_list: SyncOutput,
) -> None:
	save(directory, SyncAuth(hkey="key", endpoint="http://127.0.0.1:1/"))
	pending_list = list(output_list)

	def fake_sync_collection(_auth: SyncAuth, *, sync_media: bool) -> SyncOutput:
		assert sync_media
		return pending_list.pop(0)

	monkeypatch.setattr(collection, "sync_collection", fake_sync_collection)


def fake_failing_sync(
	monkeypatch: pytest.MonkeyPatch,
	directory: Path,
	collection: Collection,
	kind: SyncErrorKind,
) -> None:
	save(directory, SyncAuth(hkey="key", endpoint="http://127.0.0.1:1/"))

	def failing_sync_collection(_auth: SyncAuth, **_keywords: bool) -> SyncOutput:
		message = "server said no"
		raise SyncError(message, None, None, None, kind)

	monkeypatch.setattr(collection, "sync_collection", failing_sync_collection)


def test_sync_refuses_full_sync_asked_after_download(
	monkeypatch: pytest.MonkeyPatch, tmp_path: Path, collection: Collection
) -> None:
	output_list = (
		output_of(SyncOutput.FULL_DOWNLOAD),
		output_of(SyncOutput.FULL_SYNC),
	)
	fake_sync(monkeypatch, tmp_path, collection, *output_list)
	for name in ("close_for_full_sync", "full_upload_or_download", "reopen"):
		monkeypatch.setattr(collection, name, lambda **_keywords: None)
	refusal_message(tmp_path, collection)


def test_sync_refused_login_fails_with_auth_prefix(
	monkeypatch: pytest.MonkeyPatch, tmp_path: Path, collection: Collection
) -> None:
	fake_failing_sync(monkeypatch, tmp_path, collection, SyncErrorKind.AUTH)
	with pytest.raises(RuntimeError, match=r"^sync: auth not configured"):
		sync(tmp_path, time.sleep, collection, {})


def test_sync_reports_other_sync_error_as_is(
	monkeypatch: pytest.MonkeyPatch, tmp_path: Path, collection: Collection
) -> None:
	fake_failing_sync(monkeypatch, tmp_path, collection, SyncErrorKind.OTHER)
	with pytest.raises(SyncError, match="server said no"):
		sync(tmp_path, time.sleep, collection, {})


def test_sync_reports_media_sync_error(
	monkeypatch: pytest.MonkeyPatch, tmp_path: Path, collection: Collection
) -> None:
	fake_sync(monkeypatch, tmp_path, collection, output_of(SyncOutput.NO_CHANGES))

	def failing_media_sync_status() -> MediaSyncStatus:
		message = "media sync failed"
		raise SyncError(message, None, None, None, SyncErrorKind.OTHER)

	monkeypatch.setattr(collection, "media_sync_status", failing_media_sync_status)
	with pytest.raises(SyncError, match="media sync failed"):
		sync(tmp_path, time.sleep, collection, {})


def test_sync_waits_for_media(
	monkeypatch: pytest.MonkeyPatch, tmp_path: Path, collection: Collection
) -> None:
	fake_sync(monkeypatch, tmp_path, collection, output_of(SyncOutput.NO_CHANGES))
	status_list = [MediaSyncStatus(active=active) for active in (True, True, False)]
	monkeypatch.setattr(collection, "media_sync_status", lambda: status_list.pop(0))
	slept: list[float] = []
	sync(tmp_path, slept.append, collection, {})
	assert slept == [MEDIA_POLL_SECONDS, MEDIA_POLL_SECONDS]
	assert status_list == []


def test_sync_saves_new_endpoint(
	monkeypatch: pytest.MonkeyPatch, tmp_path: Path, collection: Collection
) -> None:
	output = output_of(SyncOutput.NO_CHANGES, MOVED_ENDPOINT)
	fake_sync(monkeypatch, tmp_path, collection, output)
	sync(tmp_path, time.sleep, collection, {})
	assert load(tmp_path) == SyncAuth(hkey="key", endpoint=MOVED_ENDPOINT)


def test_sync_upload_uploads_when_full_sync_required(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	sync(tmp_path, time.sleep, collection, {})
	model_field_add(collection, {"modelName": "Basic", "fieldName": "Variant"})
	assert sync(tmp_path, time.sleep, collection, {"upload": True}) is None
	with downloaded_collection(tmp_path / "fresh", sync_server) as fresh:
		assert field_name_list(fresh) == ["Front", "Back", "Variant"]
		assert front_list(fresh) == [GOLD_FRONT]
		assert gold_media(fresh).read_bytes() == GOLD_DATA


def test_sync_without_upload_still_refuses_full_sync(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	sync(tmp_path, time.sleep, collection, {})
	model_field_add(collection, {"modelName": "Basic", "fieldName": "Variant"})
	refusal_message(tmp_path, collection)
	with downloaded_collection(tmp_path / "fresh", sync_server) as fresh:
		assert field_name_list(fresh) == ["Front", "Back"]


def test_sync_upload_string_false_does_not_upload(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	sync(tmp_path, time.sleep, collection, {})
	model_field_add(collection, {"modelName": "Basic", "fieldName": "Variant"})
	with pytest.raises(RuntimeError, match=r"^Sync status"):
		sync(tmp_path, time.sleep, collection, {"upload": "false"})
	with downloaded_collection(tmp_path / "fresh", sync_server) as fresh:
		assert field_name_list(fresh) == ["Front", "Back"]


def test_sync_upload_without_full_sync_required_uploads_nothing(
	monkeypatch: pytest.MonkeyPatch, tmp_path: Path, collection: Collection
) -> None:
	fake_sync(monkeypatch, tmp_path, collection, output_of(SyncOutput.NO_CHANGES))
	closed: list[bool] = []
	monkeypatch.setattr(collection, "close_for_full_sync", lambda: closed.append(True))
	assert sync(tmp_path, time.sleep, collection, {"upload": True}) is None
	assert closed == []


def test_sync_upload_still_downloads_for_empty_local_collection(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	sync(tmp_path, time.sleep, collection, {"upload": True})
	assert front_list(collection) == [GOLD_FRONT]
	with downloaded_collection(tmp_path / "fresh", sync_server) as fresh:
		assert front_list(fresh) == [GOLD_FRONT]


def field_name_list(collection: Collection) -> list[str]:
	return model_field_names(collection, {"modelName": "Basic"})


def test_schema_changed_false_after_fresh_download(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	sync(tmp_path, time.sleep, collection, {})
	assert schema_changed(collection, {}) is False


def test_schema_changed_true_after_model_field_add(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	sync(tmp_path, time.sleep, collection, {})
	model_field_add(collection, {"modelName": "Basic", "fieldName": "Variant"})
	assert schema_changed(collection, {}) is True


def test_schema_changed_false_after_upload(
	tmp_path: Path,
	collection: Collection,
	second_collection: Collection,
	sync_server: str,
) -> None:
	add_gold_note(second_collection)
	upload(second_collection, sync_server)
	log_in(tmp_path, collection, sync_server)
	sync(tmp_path, time.sleep, collection, {})
	model_field_add(collection, {"modelName": "Basic", "fieldName": "Variant"})
	sync(tmp_path, time.sleep, collection, {"upload": True})
	assert schema_changed(collection, {}) is False
