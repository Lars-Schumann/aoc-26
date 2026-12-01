{
  description = "AOC 26 C++";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    { nixpkgs, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        llvm = pkgs.llvmPackages_latest;
      in
      {
        devShells.default = pkgs.mkShell.override { stdenv = llvm.stdenv; } {
          packages = [
            llvm.clang-tools # clangd, clang-format, clang-tidy
            llvm.lldb
            llvm.llvm # llvm-symbolizer: file:line in sanitizer traces

            pkgs.hyperfine # benchmarking
          ];
        };
      }
    );
}
