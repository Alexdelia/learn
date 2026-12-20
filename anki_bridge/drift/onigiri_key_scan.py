import ast
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

from anki_bridge.setting.onigiri_key import OWNED_PREFIX, is_owned

if TYPE_CHECKING:
	from collections.abc import Iterable, Iterator, Sequence
	from typing import TextIO

KEY_ARGUMENT: dict[str, int] = {
	"set_config": 0,
	"_col_set": 1,
	"_col_conf_set": 0,
	"set_collection_config": 0,
}
COLLECTION_KIND = frozenset({"col", "col_path"})
COLLECTION_NAME = frozenset({"col", "collection"})


@dataclass(frozen=True)
class WriteSite:
	file: str
	line: int
	name: str
	prefix: bool


def write_site_list(source_root: Path) -> list[WriteSite]:
	site_list: list[WriteSite] = []
	for path in sorted(source_root.rglob("*.py")):
		tree = ast.parse(path.read_text(encoding="utf-8"))
		constant = _module_constant(tree)
		file = path.relative_to(source_root).as_posix()
		for expression in _key_expression_list(tree):
			key = _read_key(expression, constant)
			if key is not None:
				site_list.append(WriteSite(file, expression.lineno, *key))
	return site_list


def drifted(site_list: Iterable[WriteSite]) -> list[WriteSite]:
	return [site for site in site_list if not _within_rule(site)]


def main(argument_list: Sequence[str], out: TextIO) -> int:
	drift = drifted(write_site_list(Path(argument_list[0])))
	out.writelines(f"{site.file}:{site.line} {site.name}\n" for site in drift)
	return 1 if drift else 0


def _within_rule(site: WriteSite) -> bool:
	if site.prefix:
		return site.name.startswith(OWNED_PREFIX)
	return is_owned(site.name)


def _module_constant(tree: ast.Module) -> dict[str, str]:
	return {
		target.id: node.value.value
		for node in tree.body
		if isinstance(node, ast.Assign)
		and isinstance(node.value, ast.Constant)
		and isinstance(node.value.value, str)
		for target in node.targets
		if isinstance(target, ast.Name)
	}


def _key_expression_list(tree: ast.Module) -> Iterator[ast.expr]:
	for node in ast.walk(tree):
		if isinstance(node, ast.Call):
			yield from _call_key(node)
		elif isinstance(node, ast.Assign):
			yield from _conf_key(node.targets)
		elif isinstance(node, ast.Dict):
			yield from _binding_key(node)


def _call_key(call: ast.Call) -> list[ast.expr]:
	function = call.func
	if isinstance(function, ast.Attribute):
		name = function.attr
	elif isinstance(function, ast.Name):
		name = function.id
	else:
		return []
	index = KEY_ARGUMENT.get(name)
	if index is None or len(call.args) <= index:
		return []
	return [call.args[index]]


def _conf_key(target_list: list[ast.expr]) -> list[ast.expr]:
	return [
		target.slice
		for target in target_list
		if isinstance(target, ast.Subscript)
		and isinstance(target.value, ast.Attribute)
		and target.value.attr == "conf"
		and _is_collection(target.value.value)
	]


def _is_collection(receiver: ast.expr) -> bool:
	if isinstance(receiver, ast.Name):
		return receiver.id in COLLECTION_NAME
	return isinstance(receiver, ast.Attribute) and receiver.attr in COLLECTION_NAME


def _binding_key(node: ast.Dict) -> list[ast.expr]:
	entry = {
		key.value: value
		for key, value in zip(node.keys, node.values, strict=True)
		if isinstance(key, ast.Constant) and isinstance(key.value, str)
	}
	kind = entry.get("kind")
	key = entry.get("key")
	if (
		isinstance(kind, ast.Constant)
		and kind.value in COLLECTION_KIND
		and key is not None
	):
		return [key]
	return []


def _read_key(
	expression: ast.expr, constant: dict[str, str]
) -> tuple[str, bool] | None:
	if isinstance(expression, ast.Constant) and isinstance(expression.value, str):
		return expression.value, False
	if isinstance(expression, ast.Name) and expression.id in constant:
		return constant[expression.id], False
	if isinstance(expression, ast.JoinedStr):
		head = expression.values[0]
		if isinstance(head, ast.Constant) and isinstance(head.value, str):
			return head.value, True
	if isinstance(expression, ast.BinOp) and isinstance(expression.op, ast.Add):
		return _read_prefix(expression.left)
	return None


def _read_prefix(left: ast.expr) -> tuple[str, bool] | None:
	if isinstance(left, ast.Constant) and isinstance(left.value, str):
		return left.value, True
	return None
