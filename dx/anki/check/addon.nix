{ pkgs, addonList }:
let
  inherit (pkgs) lib;
  pathOf =
    name:
    (lib.findFirst (addon: addon.name == name) (throw "anki-addon: no add-on named ${name}") addonList)
    .path;
  nameList = map (addon: addon.name) addonList;
in
pkgs.runCommand "anki-addon" { } ''
  fail() {
    echo "anki-addon: $1" >&2
    exit 1
  }
  entry_list() {
    ls -A "$1" | LC_ALL=C sort | tr '\n' ' '
  }

  deep_dive=${pathOf "deep-dive-stats"}
  [[ "$(entry_list "$deep_dive")" == "LICENSE __init__.py src user_files " ]] \
    || fail "deep-dive-stats holds $(entry_list "$deep_dive")"
  [[ -z "$(entry_list "$deep_dive/user_files")" ]] || fail "deep-dive-stats ships user_files content"

  onigiri=${pathOf "onigiri"}
  [[ -f "$onigiri/__init__.py" ]] || fail "onigiri lacks __init__.py"
  [[ -f "$onigiri/core/config.py" ]] || fail "onigiri lacks core/config.py"

  for name in ${lib.escapeShellArgs nameList}; do
    [[ ! "$name" =~ ^[0-9]+$ ]] || fail "add-on folder $name is all digits"
    [[ "$name" != review-heatmap && "$name" != nixos ]] || fail "add-on $name is listed"
  done

  for declared in ${pathOf "advanced-browser"} ${pathOf "fsrs4anki-helper"}; do
    [[ -z "$(entry_list "$declared/user_files")" ]] || fail "$declared ships user_files content"
  done

  touch "$out"
''
