{
  pkgs,
  paletteFile,
  dataColorFile,
}:
let
  inherit (pkgs) lib;
  table = name: lib.escapeShellArg (builtins.toJSON (import name));
  colorDefault = import ./color-default.nix { inherit pkgs dataColorFile; };
  colorOf = ''
    def color_of($table):
      . as $palette
      | $table
      | map_values(. as $slot | $palette[$slot] // error("vity has no slot " + $slot)
        | "#" + ascii_downcase);
  '';
in
pkgs.runCommand "anki-vity-theme-file" { nativeBuildInputs = [ pkgs.jq ]; } ''
  ${lib.getExe pkgs.yq-go} --output-format=json '.palette' ${paletteFile} >palette.json
  mkdir "$out"

  jq --argjson token ${table ./onigiri-token.nix} \
    '${colorOf} color_of($token) as $color | {light: $color, dark: $color}' \
    palette.json >"$out/onigiri-vity.json"

  jq --argjson key ${table ./deep-dive-palette.nix} \
    --argjson data ${table ./deep-dive-data-color.nix} \
    '${colorOf} {name: "vity", palette: color_of($key), base_mode: "dark", data_colors: color_of($data)}' \
    palette.json >"$out/deep-dive-preset.json"

  jq --slurpfile default ${colorDefault} \
    --argjson data ${table ./deep-dive-data-color.nix} \
    '${colorOf} $default[0] + color_of($data)' \
    palette.json >"$out/deep-dive-color.json"
''
