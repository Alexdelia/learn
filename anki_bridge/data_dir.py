from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
	from collections.abc import Mapping

APPLICATION = "learn"


def data_dir(environ: Mapping[str, str]) -> Path:
	data_home = environ.get("XDG_DATA_HOME", "")
	if data_home:
		return Path(data_home) / APPLICATION
	return Path(environ["HOME"]) / ".local" / "share" / APPLICATION
