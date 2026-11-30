from typing import TYPE_CHECKING

import pytest
from anki.consts import MODEL_CLOZE, MODEL_STD

from anki_bridge.action.model import (
	create_model,
	model_field_names,
	model_names,
	model_styling,
	model_templates,
	update_model_styling,
	update_model_templates,
)

if TYPE_CHECKING:
	from anki.collection import Collection


def chem_model(name: str) -> dict[str, object]:
	return {
		"modelName": name,
		"inOrderFields": ["Symbol", "Name"],
		"css": ".card {}",
		"isCloze": False,
		"cardTemplates": [
			{"Name": "Second", "Front": "{{Name}}", "Back": "{{Symbol}}"},
			{"Name": "First", "Front": "{{Symbol}}", "Back": "{{Name}}"},
		],
	}


def test_model_names_lists_stock_models(collection: Collection) -> None:
	assert "Basic" in model_names(collection, {})


def test_create_model_then_templates_and_styling_round_trip(
	collection: Collection,
) -> None:
	created = create_model(collection, chem_model("Chem"))
	assert created["name"] == "Chem"
	assert created["type"] == MODEL_STD
	assert "Chem" in model_names(collection, {})
	templates = model_templates(collection, {"modelName": "Chem"})
	assert list(templates) == ["Second", "First"]
	assert templates["First"] == {"Front": "{{Symbol}}", "Back": "{{Name}}"}
	assert model_styling(collection, {"modelName": "Chem"}) == {"css": ".card {}"}


def test_create_model_names_unnamed_templates_by_position(
	collection: Collection,
) -> None:
	params = chem_model("Chem")
	params["cardTemplates"] = [
		{"Front": "{{cloze:Symbol}}", "Back": "{{cloze:Symbol}}"}
	]
	params["isCloze"] = True
	created = create_model(collection, params)
	assert created["type"] == MODEL_CLOZE
	assert list(model_templates(collection, {"modelName": "Chem"})) == ["Card 1"]


def test_create_model_existing_name_fails(collection: Collection) -> None:
	create_model(collection, chem_model("Chem"))
	with pytest.raises(ValueError, match="Model name already exists"):
		create_model(collection, chem_model("Chem"))


@pytest.mark.parametrize(
	("key", "message"),
	[
		("inOrderFields", "at least one field"),
		("cardTemplates", "at least one card"),
	],
)
def test_create_model_without_fields_or_templates_fails(
	collection: Collection, key: str, message: str
) -> None:
	params = chem_model("Chem")
	params[key] = []
	with pytest.raises(ValueError, match=message):
		create_model(collection, params)
	assert "Chem" not in model_names(collection, {})


def test_model_field_names_in_order(collection: Collection) -> None:
	create_model(collection, chem_model("Chem"))
	assert model_field_names(collection, {"modelName": "Chem"}) == ["Symbol", "Name"]


def test_model_field_names_of_unknown_model_fails(collection: Collection) -> None:
	with pytest.raises(ValueError, match="model was not found: Nope"):
		model_field_names(collection, {"modelName": "Nope"})


def test_update_model_templates_sets_given_non_empty_sides(
	collection: Collection,
) -> None:
	create_model(collection, chem_model("Chem"))
	update_model_templates(
		collection,
		{
			"model": {
				"name": "Chem",
				"templates": {
					"First": {"Front": "new {{Symbol}}", "Back": ""},
					"Unknown": {"Front": "x", "Back": "y"},
				},
			}
		},
	)
	templates = model_templates(collection, {"modelName": "Chem"})
	assert templates == {
		"Second": {"Front": "{{Name}}", "Back": "{{Symbol}}"},
		"First": {"Front": "new {{Symbol}}", "Back": "{{Name}}"},
	}


def test_update_model_styling_sets_css(collection: Collection) -> None:
	create_model(collection, chem_model("Chem"))
	update_model_styling(collection, {"model": {"name": "Chem", "css": "b {}"}})
	assert model_styling(collection, {"modelName": "Chem"}) == {"css": "b {}"}
