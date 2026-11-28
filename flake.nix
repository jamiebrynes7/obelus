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
      # obelus is a macOS app (gpui), so there is no Linux output to build or check.
      system = "aarch64-darwin";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      inherit (pkgs) lib;

      # Built binaries embed rust-src paths, which would pull the whole toolchain into
      # the runtime closure, so the build toolchain leaves it out and only the
      # devShell adds it.
      buildToolchain = pkgs.rust-bin.stable.latest.default;
      devToolchain = buildToolchain.override {
        extensions = [
          "rust-src"
          "rust-analyzer"
        ];
      };

      craneLib = (crane.mkLib pkgs).overrideToolchain buildToolchain;

      # Shared by the package and every check, so dependencies compile once into
      # `cargoArtifacts`.
      commonArgs = {
        # The root manifest is a virtual workspace, so crane cannot infer a name.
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
          # Tests run in the rust-test check instead.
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
        rust-test = craneLib.cargoNextest (commonArgs // { inherit cargoArtifacts; });
        nixfmt = pkgs.runCommandLocal "nixfmt-check" { nativeBuildInputs = [ pkgs.nixfmt ]; } ''
          nixfmt --check ${./flake.nix}
          touch $out
        '';
      };

      devShells.${system}.default = pkgs.mkShell {
        packages = [
          devToolchain
          pkgs.cargo-nextest
          pkgs.nil
          pkgs.nixfmt
        ];
        RUST_SRC_PATH = "${devToolchain}/lib/rustlib/src/rust/library";
      };
    };
}
