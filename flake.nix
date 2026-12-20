{
  description = "Rust package using webrtc crate";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
          config.allowUnfree = true;
        };

        # Force LLVM/Clang stdenv globally for the derivation context
        stdenv = pkgs.llvmPackages.stdenv;

        rust = pkgs.rust-bin.nightly.latest.default.override {
          targets = [
            "wasm32-unknown-unknown"
            "wasm32-wasip2"
            "wasm32-wasip1"
            "wasm32-wasip3"
          ];
        };

        rustPlatform = pkgs.makeRustPlatform {
          cargo = rust;
          rustc = rust;
        };

      in
      {
        packages.default = rustPlatform.buildRustPackage {
          pname = "openfab-sdk";
          version = "0.0.1alpha0";

          src = ./.;

          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          # Explicitly bind compiler wrapper environments to Clang
          # Use LLVM stdenv to strip out GCC
          inherit stdenv;

          nativeBuildInputs = with pkgs; [
            pkg-config
            llvmPackages.clang
            llvmPackages.bintools # LLD linker
            openssl
            aws-lc
          ];

          buildInputs = with pkgs; [
            mdbook
            openssl
            llvmPackages.libcxx
            aws-lc
          ];

          # Force cargo/rustc and build scripts (cc-rs) to use clang & lld
          CC = "clang";
          CXX = "clang++";
          AR = "llvm-ar";
          RANLIB = "llvm-ranlib";
          CARGO_BUILD_TARGET = "x86_64-unknown-linux-gnu";
          CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER = "clang";

          RUSTFLAGS = "-C linker=clang -C link-arg=-fuse-ld=lld -C link-arg=-Wl,-rpath,$ORIGIN";

          PKG_CONFIG_PATH = pkgs.lib.makeSearchPath "lib/pkgconfig" [
            pkgs.openssl.dev
            pkgs.aws-lc.dev
            pkgs.libclang
            pkgs.fontconfig
          ];
        };

        devShells.default = pkgs.mkShell.override { inherit stdenv; } {
          buildInputs = with pkgs; [
            cargo
            rust
            mdbook
            pkg-config
            openssl.dev
            
            fontconfig
            llvmPackages.clang
            llvmPackages.bintools
          ];

        PKG_CONFIG_PATH = pkgs.lib.makeSearchPath "lib/pkgconfig" [
            
            pkgs.aws-lc.dev
            pkgs.libclang
            pkgs.fontconfig
          ];

        shellHook = ''
          # Enforce Clang/LLD in the local dev shell environment
          export CC="clang";
          export CXX="clang++";
          export AR="llvm-ar";
          export RANLIB="llvm-ranlib";
          export RUSTFLAGS="-C linker=clang -C link-arg=-fuse-ld=lld";
          export AWS_LC_DIR="${pkgs.aws-lc.dev}";
          export LIBCLANG_PATH="${pkgs.libclang.lib}/lib";
          
          export RUST_BACKTRACE="1";
          '';
        };
      });
}