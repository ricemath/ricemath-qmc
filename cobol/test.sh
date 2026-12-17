#!/usr/bin/env bash
# Build and run the COBOL tests against the static C library in target/release.
# Build that library first: cargo build --release -p ricemath-qmc-capi
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"
export RICEMATH_FIXTURES="$root/tests/fixtures"
out="$root/target/cobol"
mkdir -p "$out"
cobc --version | head -n 1
cobc -x -free -Wall -fstatic-call -I "$here/copy" -o "$out/replay" "$here/test/replay.cob" \
  "$root/target/release/libricemath_qmc_capi.a" -lpthread -ldl -lm
"$out/replay"
