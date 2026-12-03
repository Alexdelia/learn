from typing import TYPE_CHECKING

from anki.errors import SyncError, SyncErrorKind
from anki.sync import SyncAuth, SyncOutput

from anki_bridge import auth_file
from anki_bridge.collection_file import COLLECTION_FILE

if TYPE_CHECKING:
	from collections.abc import Callable
	from pathlib import Path

	from anki.collection import Collection

MEDIA_POLL_SECONDS = 0.1
NO_LOGIN_PREFIX = "sync: auth not configured"
LOGIN_HINT = "run learn login"
ACCEPTED_SET = frozenset({SyncOutput.NO_CHANGES, SyncOutput.NORMAL_SYNC})
UPLOADABLE_SET = frozenset({SyncOutput.FULL_SYNC, SyncOutput.FULL_UPLOAD})


def sync(
	directory: Path,
	sleep: Callable[[float], None],
	collection: Collection,
	params: dict[str, object],
) -> None:
	auth = _saved_auth(directory)
	try:
		_sync_with(
			directory, sleep, collection, auth, upload=params.get("upload") is True
		)
	except SyncError as error:
		if error.kind is not SyncErrorKind.AUTH:
			raise
		message = _login_needed_message(f"AnkiWeb refused the login: {error}")
		raise RuntimeError(message) from error


def schema_changed(collection: Collection, _params: dict[str, object]) -> bool:
	return bool(collection.schema_changed())


def _saved_auth(directory: Path) -> SyncAuth:
	try:
		auth = auth_file.load(directory)
	except auth_file.UnreadableAuthError as error:
		message = _login_needed_message(str(error))
		raise RuntimeError(message) from error
	if auth is None:
		message = _login_needed_message("no saved login")
		raise RuntimeError(message)
	return auth


def _sync_with(
	directory: Path,
	sleep: Callable[[float], None],
	collection: Collection,
	auth: SyncAuth,
	*,
	upload: bool,
) -> None:
	output, auth = _synced(directory, collection, auth)
	if output.required == SyncOutput.FULL_DOWNLOAD:
		_full_sync(collection, auth, output.server_media_usn, upload=False)
		output, auth = _synced(directory, collection, auth)
	if upload and output.required in UPLOADABLE_SET:
		_full_sync(collection, auth, output.server_media_usn, upload=True)
		output, auth = _synced(directory, collection, auth)
	if output.required not in ACCEPTED_SET:
		raise RuntimeError(_full_sync_message(directory))
	_wait_for_media(collection, sleep)


def _synced(
	directory: Path, collection: Collection, auth: SyncAuth
) -> tuple[SyncOutput, SyncAuth]:
	output = collection.sync_collection(auth, sync_media=True)
	if output.new_endpoint:
		auth = SyncAuth(hkey=auth.hkey, endpoint=output.new_endpoint)
		auth_file.save(directory, auth)
	return output, auth


def _full_sync(
	collection: Collection, auth: SyncAuth, server_usn: int, *, upload: bool
) -> None:
	collection.close_for_full_sync()
	try:
		collection.full_upload_or_download(
			auth=auth, server_usn=server_usn, upload=upload
		)
	finally:
		collection.reopen(after_full_sync=True)


def _wait_for_media(collection: Collection, sleep: Callable[[float], None]) -> None:
	while collection.media_sync_status().active:
		sleep(MEDIA_POLL_SECONDS)


def _login_needed_message(reason: str) -> str:
	return f"{NO_LOGIN_PREFIX}: {reason}: {LOGIN_HINT}"


def _full_sync_message(directory: Path) -> str:
	return (
		"Sync status: AnkiWeb asks a one-way full sync: do it in Anki desktop,"
		f" delete only {COLLECTION_FILE} in {directory}, then re-run to download it"
	)
