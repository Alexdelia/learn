import sys

from anki_bridge.drift.onigiri_key_scan import main

sys.exit(main(sys.argv[1:], sys.stdout))
