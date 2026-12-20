from typing import TYPE_CHECKING

from anki_bridge.desktop.place import DesktopPlace
from anki_bridge.desktop.running import desktop_running

if TYPE_CHECKING:
	from pathlib import Path

PID = "4242"


def place_with_pid(tmp_path: Path, pid_text: str | None) -> DesktopPlace:
	pid_file = tmp_path / "anki.pid"
	if pid_text is not None:
		pid_file.write_text(pid_text, encoding="utf-8")
	return DesktopPlace(
		user_files=None,
		pid_file=pid_file,
		base_file=tmp_path / "base.json",
		proc_root=tmp_path / "proc",
	)


def with_cmdline(place: DesktopPlace, cmdline: bytes) -> DesktopPlace:
	process = place.proc_root / PID
	process.mkdir(parents=True)
	(process / "cmdline").write_bytes(cmdline)
	return place


def test_unset_pid_file_is_not_running(tmp_path: Path) -> None:
	place = DesktopPlace(None, None, tmp_path / "base.json", tmp_path / "proc")
	assert not desktop_running(place)


def test_missing_pid_file_is_not_running(tmp_path: Path) -> None:
	assert not desktop_running(place_with_pid(tmp_path, None))


def test_pid_absent_from_proc_is_not_running(tmp_path: Path) -> None:
	assert not desktop_running(place_with_pid(tmp_path, f"{PID}\n"))


def test_live_pid_of_other_program_is_not_running(tmp_path: Path) -> None:
	place = with_cmdline(place_with_pid(tmp_path, f"{PID}\n"), b"bash\0")
	assert not desktop_running(place)


def test_live_anki_pid_is_running(tmp_path: Path) -> None:
	place = place_with_pid(tmp_path, f"{PID}\n")
	assert desktop_running(with_cmdline(place, b"/nix/store/x-anki/bin/anki\0"))


def test_unparsable_pid_file_is_not_running(tmp_path: Path) -> None:
	place = with_cmdline(place_with_pid(tmp_path, "anki"), b"anki\0")
	assert not desktop_running(place)
