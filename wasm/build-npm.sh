#!/usr/bin/env bash
# Fill the npm package folder wasm/js/: the wasm32-unknown-unknown module as qmc.wasm, and the licence
# files and NOTICE of the repository root. The copied files are git-ignored. This script publishes nothing.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
cargo build --locked --release --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
target=${CARGO_TARGET_DIR:-$root/target}
cp "$target/wasm32-unknown-unknown/release/ricemath_qmc_wasm.wasm" wasm/js/qmc.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/qmc.wasm $(wc -c < wasm/js/qmc.wasm) bytes"
