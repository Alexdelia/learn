{ pkgs, source }:
let
  inherit (pkgs) lib;
  key = import ../launcher/deep-dive-key.nix;
  colorDefault = import ../vity/color-default.nix {
    inherit pkgs;
    dataColorFile = "${source}/src/const/theme/data_colors.py";
  };
in
pkgs.runCommand "anki-deep-dive-drift"
  {
    nativeBuildInputs = [
      pkgs.jq
      pkgs.ripgrep
    ];
    SOURCE = source;
    COLOR_DEFAULT = colorDefault;
    CONFIG_KEY = lib.concatStringsSep " " (
      [ key.presetList ] ++ key.selected ++ builtins.attrNames key.override
    );
    PRESET_FIELD = "name palette base_mode data_colors";
    DATA_COLOR_KEY = lib.concatStringsSep " " (
      builtins.attrNames (import ../vity/deep-dive-data-color.nix)
    );
  }
  ''
    bash ${./deep-dive-drift.bash}
    touch "$out"
  ''
