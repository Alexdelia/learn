let
  root = import ./data-root.nix;
  name = import ./addon/name.nix;
in
''
  export ANKI_NIX_ONIGIRI_USER_FILES="${root.userFile}/${name.onigiri}"
  export ANKI_NIX_PID_FILE="${root.pid}"
''
