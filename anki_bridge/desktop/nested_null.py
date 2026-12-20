def drop_nested_null(value: object) -> object:
	if isinstance(value, dict):
		return {
			key: drop_nested_null(item)
			for key, item in value.items()
			if item is not None
		}
	if isinstance(value, list):
		return [drop_nested_null(item) for item in value if item is not None]
	return value
