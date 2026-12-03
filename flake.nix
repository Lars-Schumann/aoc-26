{
  description = "AOC 26 C++ & Rust";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs =
    {
      nixpkgs,
      flake-utils,
      rust-overlay,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };
        llvm = pkgs.llvmPackages_latest;
      in
      {
        devShells.default = pkgs.mkShell.override { stdenv = llvm.stdenv; } {
          packages = [
            llvm.clang-tools # clangd, clang-format, clang-tidy
            llvm.lldb
            llvm.llvm # llvm-symbolizer: file:line in sanitizer traces

            pkgs.nanobench # benchmarking

            (pkgs.rust-bin.fromRustupToolchainFile ./rust/rust-toolchain.toml)
            pkgs.bacon

            pkgs.nixfmt
            pkgs.nixd
          ];
          env = {
            RUST_BACKTRACE = "1";
          };
        };
      }
    );
}
