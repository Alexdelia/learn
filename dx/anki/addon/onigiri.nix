{ pkgs, input }:
pkgs.anki-utils.buildAnkiAddon {
  pname = (import ./name.nix).onigiri;
  version = import ./version.nix input;
  src = input;
}
