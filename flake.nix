{
  description = "obelus — a native macOS review queue for coding agents";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixpkgs-26.05-darwin";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
    home-manager = {
      url = "github:nix-community/home-manager/release-26.05";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      crane,
      home-manager,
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

      appFonts = import ./nix/fonts.nix { inherit pkgs; };

      commonArgs = {
        pname = "obelus";
        version = (lib.importTOML ./Cargo.toml).workspace.package.version;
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
        OBELUS_APP_FONTS = appFonts;
      };
      cargoArtifacts = craneLib.buildDepsOnly (
        commonArgs
        // {
          cargoCheckCommand = "true";
          doCheck = false;
          zstdCompressionExtraArgs = "--long=27";
        }
      );

      checkArgs = commonArgs // {
        CARGO_PROFILE = "dev";
        CARGO_PROFILE_DEV_DEBUG = "false";
      };
      checkCargoArtifacts = craneLib.buildDepsOnly (
        checkArgs
        // {
          cargoBuildCommand = "true";
          zstdCompressionExtraArgs = "--long=27";
        }
      );

      obelus = import ./nix/package.nix {
        inherit
          pkgs
          lib
          craneLib
          commonArgs
          appFonts
          cargoArtifacts
          ;
      };
    in
    {
      packages.${system}.default = obelus;

      homeModules.default = import ./nix/home-manager.nix self.packages;

      checks.${system} = {
        build = obelus;
        rust-fmt = craneLib.cargoFmt { inherit (commonArgs) src pname version; };
        rust-clippy = craneLib.cargoClippy (
          checkArgs
          // {
            cargoArtifacts = checkCargoArtifacts;
            doInstallCargoArtifacts = false;
            cargoClippyExtraArgs = "--all-targets -- -D warnings";
          }
        );
        rust-test = craneLib.cargoNextest (
          checkArgs
          // {
            cargoArtifacts = checkCargoArtifacts;
            doInstallCargoArtifacts = false;
            nativeBuildInputs = [ pkgs.git ];
          }
        );
        bundle-layout = import ./nix/checks/bundle-layout.nix { inherit pkgs obelus; };
        home-manager-module = import ./nix/checks/home-manager-module.nix {
          inherit pkgs home-manager obelus;
          homeModule = self.homeModules.default;
        };
        deny-plannotator = import ./nix/checks/deny-plannotator.nix { inherit pkgs lib; };
        nixfmt = pkgs.runCommandLocal "nixfmt-check" { nativeBuildInputs = [ pkgs.nixfmt ]; } ''
          nixfmt --check ${./flake.nix} ${./nix}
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
        OBELUS_APP_FONTS = appFonts;
      };
    };
}
