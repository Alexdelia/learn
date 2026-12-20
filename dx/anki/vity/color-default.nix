{ pkgs, dataColorFile }:
let
  program = ''
    import ast
    import json
    import sys

    tree = ast.parse(open(sys.argv[1]).read())
    match_list = [
        node.value
        for node in tree.body
        if isinstance(node, ast.AnnAssign)
        and isinstance(node.target, ast.Name)
        and node.target.id == "COLOR_DEFAULTS"
    ]
    if len(match_list) != 1:
        sys.exit(f"COLOR_DEFAULTS found {len(match_list)} times in {sys.argv[1]}")
    json.dump(ast.literal_eval(match_list[0]), sys.stdout)
  '';
in
pkgs.runCommand "deep-dive-color-default.json" { nativeBuildInputs = [ pkgs.python3 ]; } ''
  python3 -c ${pkgs.lib.escapeShellArg program} ${dataColorFile} >"$out"
''
