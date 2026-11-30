import base64
import re
import unicodedata
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
	from anki.collection import Collection

ILLEGAL_CHARACTER_PATTERN = re.compile(r'[][><:"/?*^\\|\0\r\n]')


def store_media_file(collection: Collection, params: dict[str, object]) -> str:
	data = params.get("data")
	if not data:
		message = 'You must provide a "data" field.'
		raise ValueError(message)
	name = Path(str(params["filename"])).name
	collection.media.trash_files([name])
	return collection.media.write_data(name, base64.b64decode(str(data)))


def retrieve_media_file(
	collection: Collection, params: dict[str, object]
) -> str | bool:
	path = Path(collection.media.dir()) / _safe_name(str(params["filename"]))
	if not path.exists():
		return False
	return base64.b64encode(path.read_bytes()).decode("ascii")


def _safe_name(filename: str) -> str:
	normalized = unicodedata.normalize("NFC", Path(filename).name)
	return ILLEGAL_CHARACTER_PATTERN.sub("", normalized)
