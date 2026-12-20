{ pkgs, source }:
let
  addonList = import ./addon/list.nix { inherit pkgs source; };
in
{
  check = {
    anki-addon = import ./check/addon.nix { inherit pkgs addonList; };
    anki-vity-theme = import ./check/theme.nix { inherit pkgs; };
  };
}
