import os
from typing import TextIO


def reply_stream(stdout_descriptor: int, stderr_descriptor: int) -> TextIO:
	writer = os.fdopen(os.dup(stdout_descriptor), "w", encoding="utf-8")
	os.dup2(stderr_descriptor, stdout_descriptor)
	return writer
