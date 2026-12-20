from typing import TYPE_CHECKING, TextIO

from anki.collection import Collection

from anki_bridge.collection_file import COLLECTION_FILE
from anki_bridge.data_dir import data_dir
from anki_bridge.desktop.place import desktop_place
from anki_bridge.handler_map import handler_map
from anki_bridge.serve import serve

if TYPE_CHECKING:
	from collections.abc import Callable, Mapping


def run(
	reader: TextIO,
	writer: TextIO,
	environ: Mapping[str, str],
	sleep: Callable[[float], None],
) -> None:
	directory = data_dir(environ)
	directory.mkdir(parents=True, exist_ok=True)
	collection = Collection(str(directory / COLLECTION_FILE))
	try:
		mapping = handler_map(directory, sleep, desktop_place(environ, directory))
		serve(reader, writer, mapping, collection)
	finally:
		collection.close()
