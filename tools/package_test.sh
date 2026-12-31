#!/usr/bin/env bash
# Test the distributed crate in a temporary tree with no repository files or tools.
set -euo pipefail
repo="$(pwd)"
fail() { echo "package test: $*" >&2; exit 1; }
tmp="$(mktemp -d "${TMPDIR:-/tmp}/qmc-package-test.XXXXXX")" || fail "no temporary folder"
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$tmp"' EXIT
mkdir "$tmp/unpacked" "$tmp/bin"
config=()
# The offline dependency is copied beside the package, never read from the checkout
# while its tests run. The crate itself still comes only from the .crate archive.
if [ -d "$repo/vendor/generated/num-core" ]; then
  python3 -I -c 'import shutil,sys; shutil.copytree(sys.argv[1], sys.argv[2])' \
    "$repo/vendor/generated/num-core" "$tmp/num-core"
  config=(--config "patch.crates-io.ricemath-core.path='$tmp/num-core'")
fi
nice -n 10 cargo package --no-verify --allow-dirty --offline "${config[@]}" \
  --target-dir "$tmp/packaging"
shopt -s nullglob
crates=("$tmp"/packaging/package/ricemath-qmc-*.crate)
[ "${#crates[@]}" -eq 1 ] || fail "expected exactly one .crate file, found ${#crates[@]}"
python3 -I -c 'import tarfile,sys
with tarfile.open(sys.argv[1]) as archive:
    archive.extractall(sys.argv[2], filter="data")' \
  "${crates[0]}" "$tmp/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  if p="$(type -P "$tool")"; then ln -s "$p" "$tmp/bin/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$tmp/bin/$tool"
  chmod +x "$tmp/bin/$tool"
done
dirs=("$tmp"/unpacked/ricemath-qmc-*)
[ "${#dirs[@]}" -eq 1 ] || fail "expected one unpacked folder"
home_cargo="${CARGO_HOME:-$HOME/.cargo}"
# Fresh build output ensures CARGO_MANIFEST_DIR cannot refer to a previous unpack.
# Capture output in memory so a failing command retains all cargo diagnostics.
for features in std no_std; do
  flags=()
  if [ "$features" = no_std ]; then flags=(--no-default-features); fi
  if output=$(cd "${dirs[0]}" && unset RICEMATH_REPO_TESTS && PATH="$tmp/bin" CARGO_PROFILE_DEV_DEBUG=0 \
    CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_HOME="$home_cargo" \
    CARGO_TARGET_DIR="$tmp/build" \
    cargo test --offline --locked -j 2 "${config[@]}" "${flags[@]}" --no-fail-fast 2>&1); then
    printf '%s\n' "$output"
    sum=0
    while IFS= read -r line; do
      if [[ "$line" =~ test\ result:\ ok\.\ ([0-9]+)\ passed ]]; then
        sum=$((sum + BASH_REMATCH[1]))
      fi
    done <<< "$output"
    [ "$sum" -gt 0 ] || fail "no test ran ($features)"
  else
    printf '%s\n' "$output" >&2
    fail "cargo test failed in the unpacked package ($features)"
  fi
done
echo "package test: unpacked crate passed (std and no_std; no python3, node or git)"
