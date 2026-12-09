#!/bin/sh
# Installs Rust 1.100.1 for the test account and builds the spike.
set -eu
cd "$HOME"
if [ ! -x "$HOME/.cargo/bin/cargo" ]; then
  curl --proto '=https' --tlsv1.2 -sSf -o rustup-init https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
  chmod +x rustup-init
  ./rustup-init -y -q --profile minimal --default-toolchain 1.100.1 --no-modify-path
  rm rustup-init
fi
export PATH="$HOME/.cargo/bin:$PATH"
rustc --version
cd "$HOME/spike/text-and-theme"
cargo build --release --locked 2>&1 | grep -E '^(error|warning)|^\s+-->|Finished' | head -20
ls -l target/release/spwk-spike-text-and-theme
