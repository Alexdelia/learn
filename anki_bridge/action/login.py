from typing import TYPE_CHECKING

from anki_bridge import auth_file

if TYPE_CHECKING:
	from pathlib import Path

	from anki.collection import Collection


def login(directory: Path, collection: Collection, params: dict[str, object]) -> None:
	endpoint = params.get("endpoint")
	auth = collection.sync_login(
		str(params["username"]),
		str(params["password"]),
		None if endpoint is None else str(endpoint),
	)
	auth_file.save(directory, auth)
