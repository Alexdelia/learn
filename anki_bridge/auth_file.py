import json
import os
import tempfile
from pathlib import Path

from anki.sync import SyncAuth

AUTH_FILE = "auth.json"


class UnreadableAuthError(ValueError):
	pass


def load(directory: Path) -> SyncAuth | None:
	path = directory / AUTH_FILE
	if not path.exists():
		return None
	try:
		stored = json.loads(path.read_text())
		return SyncAuth(hkey=stored["hkey"], endpoint=stored["endpoint"] or None)
	except (KeyError, TypeError, ValueError) as error:
		message = f"{path} unreadable: {error}"
		raise UnreadableAuthError(message) from error


def save(directory: Path, auth: SyncAuth) -> None:
	descriptor, temporary = tempfile.mkstemp(dir=directory, suffix=".tmp")
	try:
		with os.fdopen(descriptor, "w") as file:
			json.dump({"hkey": auth.hkey, "endpoint": auth.endpoint}, file)
		Path(temporary).replace(directory / AUTH_FILE)
	finally:
		Path(temporary).unlink(missing_ok=True)
