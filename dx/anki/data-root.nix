let
  root = "\${XDG_DATA_HOME:-\$HOME/.local/share}/anki-nix";
in
{
  inherit root;
  addon = "${root}/addon";
  userFile = "${root}/user_files";
  meta = "${root}/meta";
  pid = "${root}/anki.pid";
}
