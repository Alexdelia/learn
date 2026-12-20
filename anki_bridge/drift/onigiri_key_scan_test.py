from io import StringIO
from typing import TYPE_CHECKING

from anki_bridge.drift.onigiri_key_scan import (
	WriteSite,
	drifted,
	main,
	write_site_list,
)

if TYPE_CHECKING:
	from pathlib import Path

FOUND_SOURCE = """\
CONF_KEY = "onigiri_g"
collection.set_config("onigiri_a", 1)
_col_set(mw.col, "modern_menu_b", 1)
_col_conf_set("heatmapShowMonths", 1)
set_collection_config("onigiri_c", 1)
mw.col.conf["onigiri_d"] = 1
bind = {"kind": "col", "key": "onigiri_e"}
path_bind = {"kind": "col_path", "key": "onigiri_f", "path": ["x"]}
collection.conf[CONF_KEY] = 1
col.set_config(f"onigiri_font_{role}", 1)
col.set_config("onigiri_overview_icon_" + key, 1)
"""

SKIPPED_SOURCE = """\
config = {"kind": "cfg", "key": "x"}
set_config(name, 1)
col.set_config(f"{prefix}_{edge}", 1)
col.set_config(prefix + "_edge", 1)
col.set_config()
other["onigiri_h"] = 1
call()(1)
col.conf[KEY_NOT_A_CONSTANT] = 1
self.conf["study_tools_visibility"] = {}
make().conf["study_tools_visibility"] = {}
"""


def site(name: str, line: int, *, prefix: bool = False) -> WriteSite:
	return WriteSite(file="a.py", line=line, name=name, prefix=prefix)


def scan(tmp_path: Path, source: str) -> list[WriteSite]:
	(tmp_path / "a.py").write_text(source, encoding="utf-8")
	return write_site_list(tmp_path)


def test_every_write_site_kind_is_found(tmp_path: Path) -> None:
	assert sorted(scan(tmp_path, FOUND_SOURCE), key=lambda found: found.line) == [
		site("onigiri_a", 2),
		site("modern_menu_b", 3),
		site("heatmapShowMonths", 4),
		site("onigiri_c", 5),
		site("onigiri_d", 6),
		site("onigiri_e", 7),
		site("onigiri_f", 8),
		site("onigiri_g", 9),
		site("onigiri_font_", 10, prefix=True),
		site("onigiri_overview_icon_", 11, prefix=True),
	]


def test_unreadable_and_other_sites_are_skipped(tmp_path: Path) -> None:
	assert scan(tmp_path, SKIPPED_SOURCE) == []


def test_nested_folder_is_scanned(tmp_path: Path) -> None:
	(tmp_path / "core").mkdir()
	(tmp_path / "core" / "b.py").write_text('col.set_config("onigiri_a", 1)\n')
	assert write_site_list(tmp_path) == [
		WriteSite(file="core/b.py", line=1, name="onigiri_a", prefix=False)
	]


def test_drifted_names_keys_outside_the_rule() -> None:
	outside = site("fsrs_x", 1)
	outside_prefix = site("foo_", 2, prefix=True)
	site_list = [
		outside,
		outside_prefix,
		site("ba_tasks", 3),
		site("modern_menu_userName", 4),
		site("onigiri_font_", 5, prefix=True),
	]
	assert drifted(site_list) == [outside, outside_prefix]


def test_main_reports_drift(tmp_path: Path) -> None:
	(tmp_path / "a.py").write_text('set_config("fsrs_x", 1)\n')
	out = StringIO()
	assert main([str(tmp_path)], out) == 1
	assert out.getvalue() == "a.py:1 fsrs_x\n"


def test_main_is_quiet_when_clean(tmp_path: Path) -> None:
	(tmp_path / "a.py").write_text('set_config("onigiri_x", 1)\n')
	out = StringIO()
	assert main([str(tmp_path)], out) == 0
	assert out.getvalue() == ""
