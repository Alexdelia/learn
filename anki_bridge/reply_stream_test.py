import os
from typing import TYPE_CHECKING

from anki_bridge.reply_stream import reply_stream

if TYPE_CHECKING:
	from pathlib import Path


def test_reply_stream_keeps_native_stdout_writes_out_of_replies(tmp_path: Path) -> None:
	reply_path = tmp_path / "reply"
	log_path = tmp_path / "log"
	with reply_path.open("wb") as stdout_file, log_path.open("wb") as stderr_file:
		stdout_descriptor = stdout_file.fileno()
		with reply_stream(stdout_descriptor, stderr_file.fileno()) as writer:
			os.write(stdout_descriptor, b"native\n")
			writer.write('{"result": "\u00e9"}\n')
	assert reply_path.read_bytes() == '{"result": "\u00e9"}\n'.encode()
	assert log_path.read_bytes() == b"native\n"
