import json


def parse(line: str) -> tuple[str, dict[str, object]]:
	request = json.loads(line)
	return str(request["action"]), dict(request.get("params", {}))


def success(result: object) -> str:
	return json.dumps({"result": result, "error": None})


def failure(message: str) -> str:
	return json.dumps({"result": None, "error": message})
