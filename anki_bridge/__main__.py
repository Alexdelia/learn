import os
import sys
import time
from io import TextIOWrapper

from anki_bridge.main import run
from anki_bridge.reply_stream import reply_stream

request_reader = TextIOWrapper(sys.stdin.buffer, encoding="utf-8")
with reply_stream(sys.stdout.fileno(), sys.stderr.fileno()) as reply_writer:
	sys.stdout = sys.stderr
	run(request_reader, reply_writer, os.environ, time.sleep)
