{
  description = "Spot GPU Autoscaler development environment";

  inputs = {
    nixpkgs = {
      url = "github:NixOS/nixpkgs/nixos-unstable";
    };

    nix-rust-wrangler = {
      url = "github:Janrupf/nix-rust-wrangler";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    flake-utils = {
      url = "github:numtide/flake-utils";
    };
  };

  outputs = {
    nixpkgs
  , flake-utils
  , rust-overlay
  , nix-rust-wrangler
  , ...
  }:
  let
    # We can re-use this across all nixpkgs instances
    rustOverlayInstance = (import rust-overlay);
  in (flake-utils.lib.eachDefaultSystem (system: let
    pkgs = import nixpkgs {
      inherit system;
      overlays = [ rustOverlayInstance nix-rust-wrangler.overlays.default ];
    };

    nix-rust-wrangler-lib = nix-rust-wrangler.lib.${system};

    toolchainCollection = nix-rust-wrangler-lib.mkToolchainCollection [
      (nix-rust-wrangler-lib.deriveToolchainInstance (
        pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "clippy" "rust-analyzer" "llvm-tools-preview" ];
        }
      ))
    ];
  in {
    devShells.default = pkgs.mkShell {
      NIX_RUST_WRANGLER_TOOLCHAIN_COLLECTION = toolchainCollection;
      NIX_RUST_WRANGLER_INSIDE_NIX_DEVELOP = "1";
      NIX_RUST_WRANGLER_DISABLE_NIX = "1";

      buildInputs = [
        pkgs.stdenv.cc
        pkgs.nix-rust-wrangler
        pkgs.pkg-config
        pkgs.openssl
      ];
    };
  }));
}
