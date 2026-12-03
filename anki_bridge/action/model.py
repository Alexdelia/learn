from typing import TYPE_CHECKING, cast

from anki.consts import MODEL_CLOZE, MODEL_STD

from anki_bridge.action.model_by_name import model_by_name

if TYPE_CHECKING:
	from anki.collection import Collection
	from anki.models import NotetypeDict


def model_names(collection: Collection, _params: dict[str, object]) -> list[str]:
	return [model.name for model in collection.models.all_names_and_ids()]


def model_field_names(collection: Collection, params: dict[str, object]) -> list[str]:
	model = model_by_name(collection, str(params["modelName"]))
	return [field["name"] for field in model["flds"]]


def model_styling(collection: Collection, params: dict[str, object]) -> dict[str, str]:
	return {"css": model_by_name(collection, str(params["modelName"]))["css"]}


def model_templates(
	collection: Collection, params: dict[str, object]
) -> dict[str, dict[str, str]]:
	model = model_by_name(collection, str(params["modelName"]))
	return {
		template["name"]: {"Front": template["qfmt"], "Back": template["afmt"]}
		for template in model["tmpls"]
	}


def create_model(collection: Collection, params: dict[str, object]) -> NotetypeDict:
	name = str(params["modelName"])
	field_name_list = cast("list[str]", params["inOrderFields"])
	template_list = cast("list[dict[str, str]]", params["cardTemplates"])
	_check_new_model(collection, name, field_name_list, template_list)
	models = collection.models
	model = models.new(name)
	model["type"] = MODEL_CLOZE if params.get("isCloze") else MODEL_STD
	model["css"] = params.get("css", model["css"])
	for field_name in field_name_list:
		models.add_field(model, models.new_field(field_name))
	for position, side_map in enumerate(template_list, start=1):
		template = models.new_template(side_map.get("Name", f"Card {position}"))
		template["qfmt"] = side_map["Front"]
		template["afmt"] = side_map["Back"]
		models.add_template(model, template)
	models.add_dict(model)
	return model_by_name(collection, name)


def model_field_add(collection: Collection, params: dict[str, object]) -> None:
	model = model_by_name(collection, str(params["modelName"]))
	models = collection.models
	models.add_field(model, models.new_field(str(params["fieldName"])))
	models.update_dict(model)


def model_template_add(collection: Collection, params: dict[str, object]) -> None:
	model = model_by_name(collection, str(params["modelName"]))
	side_map = cast("dict[str, str]", params["template"])
	models = collection.models
	template = models.new_template(side_map["Name"])
	template["qfmt"] = side_map["Front"]
	template["afmt"] = side_map["Back"]
	models.add_template(model, template)
	models.update_dict(model)


def update_model_templates(collection: Collection, params: dict[str, object]) -> None:
	given = cast("dict[str, object]", params["model"])
	model = model_by_name(collection, str(given["name"]))
	side_map_by_name = cast("dict[str, dict[str, str]]", given["templates"])
	for template in model["tmpls"]:
		side_map = side_map_by_name.get(template["name"], {})
		template["qfmt"] = side_map.get("Front") or template["qfmt"]
		template["afmt"] = side_map.get("Back") or template["afmt"]
	collection.models.update_dict(model)


def update_model_styling(collection: Collection, params: dict[str, object]) -> None:
	given = cast("dict[str, object]", params["model"])
	model = model_by_name(collection, str(given["name"]))
	model["css"] = str(given["css"])
	collection.models.update_dict(model)


def _check_new_model(
	collection: Collection,
	name: str,
	field_name_list: list[str],
	template_list: list[dict[str, str]],
) -> None:
	if not field_name_list:
		message = "Must provide at least one field for inOrderFields"
		raise ValueError(message)
	if not template_list:
		message = "Must provide at least one card for cardTemplates"
		raise ValueError(message)
	if collection.models.id_for_name(name) is not None:
		message = "Model name already exists"
		raise ValueError(message)
