{ pkgs, input }:
pkgs.anki-utils.buildAnkiAddon {
  pname = (import ./name.nix).deepDiveStats;
  version = import ./version.nix input;
  src = input;
  preInstall = ''
    find . -mindepth 1 -maxdepth 1 \
      ! -name __init__.py ! -name LICENSE ! -name src \
      -exec rm -rf {} +
  '';
}
