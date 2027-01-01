#!/bin/sh
# Builds the Worker, installing the Rust toolchain first on machines that lack it (e.g. Workers Builds).
set -e
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
if ! command -v cargo >/dev/null 2>&1; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  . "$HOME/.cargo/env"
fi
if command -v rustup >/dev/null 2>&1; then rustup target add wasm32-unknown-unknown; fi
command -v worker-build >/dev/null 2>&1 || cargo install worker-build --version 0.10.0 --locked
worker-build --release
