import base64
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

from anki_bridge.action.media import retrieve_media_file, store_media_file

if TYPE_CHECKING:
	from anki.collection import Collection


def encoded(data: bytes) -> str:
	return base64.b64encode(data).decode("ascii")


def test_store_then_retrieve_media_round_trips_bytes(collection: Collection) -> None:
	data = bytes(range(256))
	stored = store_media_file(
		collection, {"filename": "gold.jpg", "data": encoded(data)}
	)
	assert stored == "gold.jpg"
	assert (Path(collection.media.dir()) / "gold.jpg").read_bytes() == data
	assert retrieve_media_file(collection, {"filename": "gold.jpg"}) == encoded(data)


def test_store_media_replaces_existing_file(collection: Collection) -> None:
	store_media_file(collection, {"filename": "gold.jpg", "data": encoded(b"old")})
	stored = store_media_file(
		collection, {"filename": "gold.jpg", "data": encoded(b"new")}
	)
	assert stored == "gold.jpg"
	assert retrieve_media_file(collection, {"filename": "gold.jpg"}) == encoded(b"new")


def test_store_media_keeps_only_base_name(collection: Collection) -> None:
	params: dict[str, object] = {"filename": "a/b:c.jpg", "data": encoded(b"Au")}
	assert store_media_file(collection, params) == "bc.jpg"
	assert retrieve_media_file(collection, {"filename": "a/b:c.jpg"}) == encoded(b"Au")


def test_store_media_without_data_fails(collection: Collection) -> None:
	with pytest.raises(ValueError, match='You must provide a "data" field'):
		store_media_file(collection, {"filename": "gold.jpg"})


def test_retrieve_missing_media_is_false(collection: Collection) -> None:
	assert retrieve_media_file(collection, {"filename": "nope.jpg"}) is False


def test_retrieve_media_strips_folder_and_illegal_characters(
	collection: Collection,
) -> None:
	store_media_file(collection, {"filename": "gold.jpg", "data": encoded(b"Au")})
	params: dict[str, object] = {"filename": "../other/go:ld.jpg"}
	assert retrieve_media_file(collection, params) == encoded(b"Au")
