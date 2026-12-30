#!/bin/bash
# Build the browser version of the game, to be played on the website.
#
# Usage, from the root of the repository:
#
#   ./scripts/build_web.sh
#
# This needs the WebAssembly target and wasm-bindgen:
#
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version [the version of wasm-bindgen in Cargo.lock]
#
# The game is put in docs/web/game, its assets in docs/web/assets.
# These are not stored in the repository: the CI script builds them
set -e
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --no-typescript --target web \
  --out-dir docs/web/game --out-name amino_acid_fighter \
  target/wasm32-unknown-unknown/release/amino_acid_fighter.wasm
rm -rf docs/web/assets
cp -r assets docs/web/assets
ls -lh docs/web/game
