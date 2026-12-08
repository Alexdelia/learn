{ pkgs }:
pkgs.lib.genAttrs [
  "no-comment"
  "ascii-only"
  "file-size"
  "no-lint-suppression"
  "no-node"
  "no-unsafe"
] (import ./script.nix { inherit pkgs; })
