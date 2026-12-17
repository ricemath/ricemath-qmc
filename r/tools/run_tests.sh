#!/usr/bin/env bash
# Build the R package against the release C library, install it under target/r and test it.
# Run from the repository root after: cargo build --release -p ricemath-qmc-capi
# RICEMATH_QMC_RESULTS names the replay rows of the Rust library.
set -euo pipefail
root=$PWD
# Use the R of $HOME/.local/rlang when it is there (only inside this script).
if [ -x "$HOME/.local/rlang/bin/Rscript" ]; then PATH="$HOME/.local/rlang/bin:$PATH"; fi
lib="$root/target/r/library"
rm -rf "$root/target/r/build"
mkdir -p "$lib" "$root/target/r/build"
cp -R "$root/r/." "$root/target/r/build/"
RICEMATH_QMC_INCLUDE="$root/capi/include" RICEMATH_QMC_LIBDIR="$root/target/release" \
  R CMD INSTALL --no-test-load -l "$lib" "$root/target/r/build"
RICEMATH_QMC_ROOT="$root" R_LIBS="$lib" Rscript -e \
  'library(testthat); library(ricemathqmc); test_dir("r/tests/testthat", package = "ricemathqmc", load_package = "installed", stop_on_failure = TRUE)'
