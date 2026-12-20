{ pkgs, input }:
pkgs.anki-utils.buildAnkiAddon {
  pname = "onigiri";
  version = import ./version.nix input;
  src = input;
}
