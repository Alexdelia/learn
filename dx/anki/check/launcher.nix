{
  pkgs,
  addonList,
  theme,
  shellHook,
}:
let
  stub = pkgs.writeShellApplication {
    name = "anki";
    text = ''
      {
        echo "$ANKI_ADDONS"
        echo "$$"
        printf '%s\n' "$@"
      } >"$ANKI_NIX_STUB_OUT"
    '';
  };
  launcher = import ../launcher {
    inherit pkgs addonList theme;
    anki = stub;
  };
in
pkgs.runCommand "anki-launcher"
  {
    nativeBuildInputs = [
      pkgs.jq
      pkgs.ripgrep
      pkgs.diffutils
    ];
    LAUNCHER = pkgs.lib.getExe launcher;
    MANIFEST = pkgs.writeText "anki-addon-manifest.json" (builtins.toJSON addonList);
    ONIGIRI_THEME = "${theme}/onigiri-vity.json";
    DEEP_DIVE_PRESET = "${theme}/deep-dive-preset.json";
    DEEP_DIVE_COLOR = "${theme}/deep-dive-color.json";
    SHELL_HOOK = shellHook;
  }
  ''
    bash ${./launcher-test.bash}
    touch "$out"
  ''
