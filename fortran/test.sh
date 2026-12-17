#!/usr/bin/env bash
# Build and test the Fortran package against the static C library in target/release.
# Build that library first: cargo build --release -p ricemath-qmc-capi
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"
export PATH="$PATH:$HOME/.local/rlang/bin"
export LIBRARY_PATH="$root/target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
export RICEMATH_FIXTURES="$root/tests/fixtures"
cd "$here"
fpm build --flag "-Wall -Wextra -Werror -std=f2018 -ffree-line-length-none"
fpm test --flag "-Wall -Wextra -Werror -std=f2018 -ffree-line-length-none"
