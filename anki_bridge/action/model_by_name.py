from typing import TYPE_CHECKING

if TYPE_CHECKING:
	from anki.collection import Collection
	from anki.models import NotetypeDict


def model_by_name(collection: Collection, name: str) -> NotetypeDict:
	model = collection.models.by_name(name)
	if model is None:
		message = f"model was not found: {name}"
		raise ValueError(message)
	return model
