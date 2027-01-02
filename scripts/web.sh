#!/bin/sh
# Builds the web version into dist/web. Needs the wasm32-unknown-unknown target
# and wasm-bindgen-cli of the same version as the wasm-bindgen in Cargo.lock.
set -eu
cd "$(dirname "$0")/.."
PATH="$PATH:${CARGO_HOME:-$HOME/.cargo}/bin"
cargo build --release --locked --target wasm32-unknown-unknown
rm -rf dist/web
wasm-bindgen --target web --no-typescript --out-dir dist/web \
    target/wasm32-unknown-unknown/release/orbitcalc.wasm
cp web/index.html LICENSE NOTICE THIRD_PARTY_LICENSES.txt dist/web/
ls -l dist/web
