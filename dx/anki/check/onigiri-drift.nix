{
  pkgs,
  python,
  source,
}:
let
  bridgeSource = pkgs.lib.fileset.toSource {
    root = ../../..;
    fileset = ../../../anki_bridge;
  };
in
pkgs.runCommand "anki-onigiri-drift" { nativeBuildInputs = [ python ]; } ''
  PYTHONPATH=${bridgeSource} python -m anki_bridge.drift ${source}
  touch "$out"
''
