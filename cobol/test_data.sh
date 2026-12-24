#!/usr/bin/env bash
# Build and run the COBOL replay of tests/data against the static C library in target/release.
# Build that library first: cargo build --release -p ricemath-qmc-capi
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"
export RICEMATH_DATA="$root/tests/data"
out="$root/target/cobol"
mkdir -p "$out"
cobc -x -free -Wall -fstatic-call -I "$here/copy" -o "$out/replay_data" "$here/test/replay_data.cob" \
  "$root/target/release/libricemath_qmc_capi.a" -lpthread -ldl -lm
"$out/replay_data"
