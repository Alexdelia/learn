from typing import TYPE_CHECKING

if TYPE_CHECKING:
	from pathlib import Path

	from anki_bridge.desktop.place import DesktopPlace

ANKI_MARK = b"anki"


def desktop_running(place: DesktopPlace) -> bool:
	pid = _read_pid(place.pid_file)
	if pid is None:
		return False
	try:
		cmdline = (place.proc_root / pid / "cmdline").read_bytes()
	except FileNotFoundError:
		return False
	return ANKI_MARK in cmdline


def _read_pid(pid_file: Path | None) -> str | None:
	if pid_file is None:
		return None
	try:
		pid = pid_file.read_text(encoding="utf-8").strip()
	except FileNotFoundError:
		return None
	return pid if pid.isdigit() else None
