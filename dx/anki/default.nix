{
  pkgs,
  python,
  source,
}:
let
  addonList = import ./addon/list.nix { inherit pkgs source; };
  theme = import ./vity/theme.nix {
    inherit pkgs;
    paletteFile = "${source.vity}/vity.yaml";
    dataColorFile = "${source.deepDiveStats}/src/const/theme/data_colors.py";
  };
  shellHook = import ./shell-hook.nix;
in
{
  inherit shellHook;
  launcher = import ./launcher {
    inherit pkgs addonList theme;
    inherit (pkgs) anki;
  };
  check = {
    anki-addon = import ./check/addon.nix { inherit pkgs addonList; };
    anki-vity-theme = import ./check/theme.nix { inherit pkgs; };
    anki-launcher = import ./check/launcher.nix {
      inherit
        pkgs
        addonList
        theme
        shellHook
        ;
    };
    anki-deep-dive-drift = import ./check/deep-dive-drift.nix {
      inherit pkgs;
      source = source.deepDiveStats;
    };
    anki-onigiri-drift = import ./check/onigiri-drift.nix {
      inherit pkgs python;
      source = source.onigiri;
    };
  };
}
