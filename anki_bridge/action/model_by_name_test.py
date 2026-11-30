from typing import TYPE_CHECKING

import pytest

from anki_bridge.action.model_by_name import model_by_name

if TYPE_CHECKING:
	from anki.collection import Collection


def test_model_by_name_finds_stock_model(collection: Collection) -> None:
	assert model_by_name(collection, "Basic")["name"] == "Basic"


def test_model_by_name_of_unknown_model_fails(collection: Collection) -> None:
	with pytest.raises(ValueError, match="model was not found: Nope"):
		model_by_name(collection, "Nope")
