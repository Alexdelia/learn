{ pkgs }:
let
  theme = import ../vity/theme.nix {
    inherit pkgs;
    paletteFile = ./fixture/palette.json;
    dataColorFile = ./fixture/data-color-default.txt;
  };
in
pkgs.runCommand "anki-vity-theme" { nativeBuildInputs = [ pkgs.jq ]; } ''
  expect() {
    jq --exit-status "$2" "${theme}/$1" >/dev/null || {
      echo "anki-vity-theme: $1 fails $2" >&2
      exit 1
    }
  }

  expect onigiri-vity.json '.dark["--bg"] == "#000000"'
  expect onigiri-vity.json '.dark["--accent-color"] == "#0e0e0e"'
  expect onigiri-vity.json '.dark["--star-color"] == "#131313"'
  expect onigiri-vity.json '.light == .dark'
  expect onigiri-vity.json '.dark | length == 16'

  expect deep-dive-preset.json '.palette.accent_hover == "#171717"'
  expect deep-dive-preset.json '.base_mode == "dark"'
  expect deep-dive-preset.json '.name == "vity"'
  expect deep-dive-preset.json '.data_colors.Color_Again == "#121212"'

  expect deep-dive-color.json '.Color_Fixture_Only == "#abcdef"'
  expect deep-dive-color.json '.Heatmap_Color == "#0e0e0e"'

  touch "$out"
''
