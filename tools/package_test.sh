#!/usr/bin/env bash
# Tests the crate package as a user gets it: package, unpack outside the repository, run
# `cargo test --offline` with no python3, node or git. Uses bash builtins and python3 only
# for the file work, so a thin PATH is enough.
set -u
repo="$(pwd)"
fail() { echo "package test: $*"; exit 1; }
cargo package --no-verify --allow-dirty --offline >/dev/null 2>&1 || fail "cargo package failed"
shopt -s nullglob
crates=(target/package/ricemath-qmc-*.crate)
[ "${#crates[@]}" -eq 1 ] || fail "expected exactly one .crate file, found ${#crates[@]}"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/qmc-package-test.XXXXXX")" || fail "no temporary folder"
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$tmp"' EXIT
mkdir "$tmp/unpacked" "$tmp/bin" || fail "cannot make folders"
python3 -I -c "import tarfile,sys; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter='data')" \
  "$repo/${crates[0]}" "$tmp/unpacked" || fail "cannot unpack"
for tool in cargo rustc cc gcc ld as ar; do
  p="$(type -P "$tool")" && ln -s "$p" "$tmp/bin/$tool"
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$tmp/bin/$tool"
  chmod +x "$tmp/bin/$tool"
done
dirs=("$tmp"/unpacked/ricemath-qmc-*)
[ "${#dirs[@]}" -eq 1 ] || fail "expected one unpacked folder"
out="$tmp/test.out"
home_cargo="${CARGO_HOME:-$HOME/.cargo}"
(cd "${dirs[0]}" && PATH="$tmp/bin" CARGO_HOME="$home_cargo" CARGO_TARGET_DIR="$repo/target/package-test" \
  cargo test --offline --no-fail-fast) >"$out" 2>&1
code=$?
if [ "$code" -ne 0 ]; then grep -E "^(error: |    [a-z_0-9:]+$|test result: FAILED)|panicked" "$out" | head -80; fail "cargo test failed in the unpacked package (exit $code)"; fi
sum=0
while IFS= read -r line; do
  if [[ "$line" =~ test\ result:\ ok\.\ ([0-9]+)\ passed ]]; then sum=$((sum + BASH_REMATCH[1])); fi
done <"$out"
echo "package test: $sum tests passed in the unpacked package"
[ "$sum" -gt 0 ] || fail "no test ran"
