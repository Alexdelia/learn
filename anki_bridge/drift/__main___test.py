import runpy
import sys
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
	from pathlib import Path


def test_main_module_exits_with_the_drift_status(
	tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
	(tmp_path / "a.py").write_text('set_config("fsrs_x", 1)\n')
	monkeypatch.setattr(sys, "argv", ["drift", str(tmp_path)])
	with pytest.raises(SystemExit) as exit_info:
		runpy.run_module("anki_bridge.drift", run_name="__main__")
	assert exit_info.value.code == 1
