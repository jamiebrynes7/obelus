{
  description = "obelus — a native macOS review queue for coding agents";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixpkgs-26.05-darwin";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      crane,
    }:
    let
      system = "aarch64-darwin";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      inherit (pkgs) lib;

      buildToolchain = pkgs.rust-bin.stable.latest.default;
      devToolchain = buildToolchain.override {
        extensions = [
          "rust-src"
          "rust-analyzer"
        ];
      };

      craneLib = (crane.mkLib pkgs).overrideToolchain buildToolchain;

      commonArgs = {
        pname = "obelus";
        version = "0.1.0";
        src = lib.fileset.toSource {
          root = ./.;
          fileset = lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./crates
          ];
        };
        strictDeps = true;
        cargoExtraArgs = "--locked --workspace";
        buildInputs = [ pkgs.libiconv ];
      };
      cargoArtifacts = craneLib.buildDepsOnly commonArgs;

      obelus = craneLib.buildPackage (
        commonArgs
        // {
          inherit cargoArtifacts;
          doCheck = false;
          meta.mainProgram = "obelus";
        }
      );
    in
    {
      packages.${system}.default = obelus;

      checks.${system} = {
        build = obelus;
        rust-fmt = craneLib.cargoFmt { inherit (commonArgs) src pname version; };
        rust-clippy = craneLib.cargoClippy (
          commonArgs
          // {
            inherit cargoArtifacts;
            cargoClippyExtraArgs = "--all-targets -- -D warnings";
          }
        );
        rust-test = craneLib.cargoNextest (
          commonArgs
          // {
            inherit cargoArtifacts;
            nativeBuildInputs = [ pkgs.git ];
          }
        );
        nixfmt = pkgs.runCommandLocal "nixfmt-check" { nativeBuildInputs = [ pkgs.nixfmt ]; } ''
          nixfmt --check ${./flake.nix}
          touch $out
        '';
        ast-grep =
          let
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                ./sgconfig.yml
                ./ast-grep
                (lib.fileset.fileFilter (
                  file:
                  lib.any file.hasExt [
                    "rs"
                    "nix"
                    "yml"
                    "yaml"
                  ]
                ) ./.)
              ];
            };
          in
          pkgs.runCommandLocal "ast-grep-check" { nativeBuildInputs = [ pkgs.ast-grep ]; } ''
            cd ${src}
            ast-grep test --skip-snapshot-tests
            ast-grep scan --no-ignore hidden
            touch $out
          '';
      };

      devShells.${system}.default = pkgs.mkShell {
        packages = [
          devToolchain
          pkgs.ast-grep
          pkgs.cargo-nextest
          pkgs.nil
          pkgs.nixfmt
        ];
        RUST_SRC_PATH = "${devToolchain}/lib/rustlib/src/rust/library";
      };
    };
}
