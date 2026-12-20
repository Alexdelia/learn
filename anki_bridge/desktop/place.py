from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
	from collections.abc import Mapping

USER_FILE_VARIABLE = "ANKI_NIX_ONIGIRI_USER_FILES"
PID_FILE_VARIABLE = "ANKI_NIX_PID_FILE"
BASE_FILE = "desktop-base.json"
PROC_ROOT = Path("/proc")


@dataclass(frozen=True)
class DesktopPlace:
	user_files: Path | None
	pid_file: Path | None
	base_file: Path
	proc_root: Path


def desktop_place(environ: Mapping[str, str], directory: Path) -> DesktopPlace:
	return DesktopPlace(
		user_files=_path_of(environ, USER_FILE_VARIABLE),
		pid_file=_path_of(environ, PID_FILE_VARIABLE),
		base_file=directory / BASE_FILE,
		proc_root=PROC_ROOT,
	)


def _path_of(environ: Mapping[str, str], variable: str) -> Path | None:
	value = environ.get(variable, "")
	return Path(value) if value else None
