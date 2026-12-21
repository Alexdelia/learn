{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    crane.url = "github:ipetkov/crane";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    onigiri = {
      url = "github:thepeacemonk/Onigiri";
      flake = false;
    };

    deep-dive-stats = {
      url = "github:mathieulabs/Deep-Dive-Stats";
      flake = false;
    };

    vity-base24 = {
      url = "github:Alexdelia/vity-base24";
      flake = false;
    };
  };

  outputs =
    {
      nixpkgs,
      git-hooks,
      treefmt-nix,
      crane,
      rust-overlay,
      onigiri,
      deep-dive-stats,
      vity-base24,
      ...
    }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      inherit (pkgs) lib;
      rustBin = rust-overlay.lib.mkRustBin { } pkgs;
      toolchain = rustBin.fromRustupToolchainFile ./dx/rust/rust-toolchain.toml;
      craneLib = (crane.mkLib pkgs).overrideToolchain (_: toolchain);
      rustSrc = lib.cleanSourceWith {
        src = ./.;
        filter =
          path: type:
          craneLib.filterCargoSources path type
          || lib.hasInfix "/chemistry/" "${path}/"
          || lib.hasInfix "/geography/" "${path}/";
      };
      contentRoot = [
        "${toString ./.}/chemistry/"
        "${toString ./.}/geography/"
      ];
      judgeSrc = lib.cleanSourceWith {
        src = ./.;
        filter =
          path: type:
          craneLib.filterCargoSources path type && !lib.any (root: lib.hasPrefix root "${path}/") contentRoot;
      };
      rustCheck = import ./dx/rust/check.nix {
        inherit pkgs craneLib;
        src = rustSrc;
        buildArgument = {
          buildInputs = [ pkgs.openssl ];
          nativeBuildInputs = [ pkgs.pkg-config ];
        };
      };
      judgeWasm = import ./dx/rust/judge-wasm.nix {
        inherit pkgs craneLib;
        src = judgeSrc;
        committed = ./anki/media/_learn-judge.wasm;
      };
      format = treefmt-nix.lib.evalModule pkgs {
        imports = [ ./dx/format/treefmt.nix ];
        programs.rustfmt.package = toolchain;
      };
      python =
        (import ./dx/python/environment.nix {
          inherit pkgs;
          packageList = [ (pkgs.python3Packages.toPythonModule pkgs.anki.lib) ];
        }).override
          { ignoreCollisions = true; };
      pythonCheck = import ./dx/python/check.nix {
        inherit pkgs python;
        src = ./.;
      };
      ankiDesktop = import ./dx/anki {
        inherit pkgs python;
        source = {
          inherit onigiri;
          deepDiveStats = deep-dive-stats;
          vity = vity-base24;
        };
      };
      formatCheck = format.config.build.check;
      treefmt = format.config.build.wrapper;
      hook = import ./dx/hook {
        inherit git-hooks pkgs treefmt;
        src = ./.;
        extraHook = lib.mkMerge [
          (import ./dx/rust/hook { inherit pkgs; })
          (import ./dx/python/hook { inherit pkgs python; })
          {
            python-coverage.after = [ "ty-check" ];
            ascii-only.excludes = [
              "^chemistry/.*\\.(toml|tsv)$"
              "^geography/.*\\.(toml|tsv|svg)$"
              "^anki/collection/onigiri\\.toml$"
              "^anki/desktop/onigiri\\.toml$"
              "^anki/synced\\.toml$"
            ];
            file-size.excludes = [
              "^Cargo\\.lock$"
              "^LICENSE$"
              "^geography/source/.*\\.json$"
              "^geography/order\\.tsv$"
              "^anki/collection/onigiri\\.toml$"
              "^anki/desktop/onigiri\\.toml$"
              "^anki/synced\\.toml$"
            ];
          }
        ];
      };
      devShell = import ./dx/nix/shell.nix {
        inherit pkgs hook;
        packageList = [
          toolchain
          pkgs.cargo-llvm-cov
          pkgs.cargo-outdated
          pkgs.openssl
          pkgs.pkg-config
          ankiDesktop.launcher
          python
          pkgs.ruff
          pkgs.ty
          (import ./dx/python/coverage { inherit pkgs python; })
        ]
        ++ import ./dx/rust/wrapper { inherit pkgs; };
        shellHook = ''
          export COVERAGE_RCFILE="$DX_DIR/python/coverage.toml"
          ${ankiDesktop.shellHook}
        '';
      };
    in
    {
      formatter.${system} = treefmt;

      devShells.${system}.default = devShell;

      packages.${system}.judge-wasm = judgeWasm.package;

      apps.${system}.judge-wasm = judgeWasm.app;

      checks.${system} = {
        pre-commit = hook;
        inherit (rustCheck)
          clippy
          clippy-subset
          coverage
          deny
          workspace-lint
          ;
        judge-wasm-fresh = judgeWasm.check;
        treefmt = formatCheck ./.;
        inherit (pythonCheck) ruff ty;
        python-coverage = pythonCheck.coverage;
      }
      // ankiDesktop.check;
    };
}
