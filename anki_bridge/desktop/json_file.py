import json
from pathlib import Path
from tempfile import NamedTemporaryFile
from typing import cast


def read_json(path: Path) -> dict[str, object]:
	try:
		data = json.loads(path.read_text(encoding="utf-8"))
	except json.JSONDecodeError as error:
		message = f"{path} is no valid JSON: {error}"
		raise ValueError(message) from error
	if not isinstance(data, dict):
		message = f"{path} holds no JSON object"
		raise TypeError(message)
	return cast("dict[str, object]", data)


def write_json(path: Path, data: object) -> None:
	path.parent.mkdir(parents=True, exist_ok=True)
	with NamedTemporaryFile(
		"w", encoding="utf-8", dir=path.parent, suffix=".tmp", delete=False
	) as temporary:
		json.dump(data, temporary, ensure_ascii=False, indent=4)
	Path(temporary.name).replace(path)
