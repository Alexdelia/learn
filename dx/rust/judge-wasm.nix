{
  pkgs,
  craneLib,
  src,
  committed,
}:
let
  target = "wasm32-unknown-unknown";
  media = "_learn-judge.wasm";
  build = {
    inherit src;
    strictDeps = true;
    doCheck = false;
    cargoExtraArgs = "--locked --package judge_wasm --target ${target}";
    CARGO_PROFILE_RELEASE_OPT_LEVEL = "s";
    CARGO_PROFILE_RELEASE_LTO = "true";
    CARGO_PROFILE_RELEASE_STRIP = "true";
  };
  cargoArtifacts = craneLib.buildDepsOnly build;
  package = craneLib.mkCargoDerivation (
    build
    // {
      inherit cargoArtifacts;
      pname = "judge-wasm";
      inherit (craneLib.crateNameFromCargoToml { cargoToml = ../../Cargo.toml; }) version;
      doInstallCargoArtifacts = false;
      buildPhaseCargoCommand = "cargo rustc --release ${build.cargoExtraArgs} --lib --crate-type cdylib";
      installPhaseCommand = ''
        install -D target/${target}/release/judge_wasm.wasm $out/${media}
      '';
    }
  );
in
{
  inherit package;
  check = pkgs.runCommand "judge-wasm-fresh" { } ''
    cmp ${package}/${media} ${committed} || {
      echo "anki/media/${media} is stale, run: nix run .#judge-wasm"
      exit 1
    }
    touch $out
  '';
  app = {
    type = "app";
    program = pkgs.lib.getExe (
      pkgs.writeShellApplication {
        name = "judge-wasm";
        text = ''
          root=$(git rev-parse --show-toplevel)
          install -D -m 644 ${package}/${media} "$root/anki/media/${media}"
        '';
        runtimeInputs = [
          pkgs.coreutils
          pkgs.git
        ];
      }
    );
  };
}
