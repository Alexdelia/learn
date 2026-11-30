import os
import socket
import subprocess
import sys
import time
from contextlib import contextmanager
from typing import TYPE_CHECKING

if TYPE_CHECKING:
	from collections.abc import Generator
	from pathlib import Path

HOST = "127.0.0.1"
USERNAME = "user"
PASSCODE = "pass"
POLL_SECONDS = 0.05
ATTEMPT_LIMIT = 200


@contextmanager
def running_sync_server(
	base: Path, attempt_limit: int = ATTEMPT_LIMIT
) -> Generator[str]:
	port = _free_port()
	process = subprocess.Popen(
		[sys.executable, "-m", "anki.syncserver"], env=_environ(base, port)
	)
	try:
		_wait_until_listening(process, port, attempt_limit)
		yield f"http://{HOST}:{port}/"
	finally:
		process.kill()
		process.wait()


def _environ(base: Path, port: int) -> dict[str, str]:
	return {
		**os.environ,
		"SYNC_USER1": f"{USERNAME}:{PASSCODE}",
		"SYNC_BASE": str(base),
		"SYNC_HOST": HOST,
		"SYNC_PORT": str(port),
	}


def _free_port() -> int:
	with socket.socket() as probe:
		probe.bind((HOST, 0))
		return int(probe.getsockname()[1])


def _wait_until_listening(
	process: subprocess.Popen[bytes], port: int, attempt_limit: int
) -> None:
	for _attempt in range(attempt_limit):
		listening = _accepts(port)
		_require_running(process)
		if listening:
			return
		time.sleep(POLL_SECONDS)
	message = f"sync server not listening on {port}"
	raise RuntimeError(message)


def _require_running(process: subprocess.Popen[bytes]) -> None:
	if process.poll() is not None:
		message = f"sync server exited with {process.returncode}"
		raise RuntimeError(message)


def _accepts(port: int) -> bool:
	try:
		connection = socket.create_connection((HOST, port))
	except ConnectionRefusedError:
		return False
	connection.close()
	return True
