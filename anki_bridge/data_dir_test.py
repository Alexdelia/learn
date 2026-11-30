from pathlib import Path

from anki_bridge.data_dir import data_dir


def test_data_dir_uses_xdg_data_home() -> None:
	environ = {"XDG_DATA_HOME": "/data", "HOME": "/home/user"}
	assert data_dir(environ) == Path("/data/learn")


def test_data_dir_falls_back_to_home() -> None:
	assert data_dir({"HOME": "/home/user"}) == Path("/home/user/.local/share/learn")


def test_data_dir_ignores_empty_xdg_data_home() -> None:
	environ = {"XDG_DATA_HOME": "", "HOME": "/home/user"}
	assert data_dir(environ) == Path("/home/user/.local/share/learn")
