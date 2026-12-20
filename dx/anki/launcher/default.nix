{
  pkgs,
  anki,
  addonList,
  theme,
}:
let
  root = import ../data-root.nix;
  name = import ../addon/name.nix;
in
pkgs.writeShellApplication {
  name = "anki";
  runtimeInputs = [
    pkgs.jq
    pkgs.coreutils
  ];
  runtimeEnv = {
    ANKI_NIX_ANKI = pkgs.lib.getExe anki;
    ANKI_NIX_MANIFEST = pkgs.writeText "anki-addon-manifest.json" (builtins.toJSON addonList);
    ANKI_NIX_ONIGIRI_THEME = "${theme}/onigiri-vity.json";
    ANKI_NIX_DEEP_DIVE_PRESET = "${theme}/deep-dive-preset.json";
    ANKI_NIX_DEEP_DIVE_COLOR = "${theme}/deep-dive-color.json";
    ANKI_NIX_ONIGIRI_NAME = name.onigiri;
    ANKI_NIX_DEEP_DIVE_NAME = name.deepDiveStats;
  };
  text = ''
    ${builtins.readFile ./launcher.bash}
    launch "${root.addon}" "${root.userFile}" "${root.meta}" "${root.pid}" "$@"
  '';
}
