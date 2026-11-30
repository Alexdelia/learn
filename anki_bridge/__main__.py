import os
import sys
import time

from anki_bridge.main import run

reply_writer = sys.stdout
sys.stdout = sys.stderr
run(sys.stdin, reply_writer, os.environ, time.sleep)
