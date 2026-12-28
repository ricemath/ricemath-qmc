#!/usr/bin/env bash
# Gate of the Swift package: generator check, C library, replay data, tests, example, page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "Swift gate: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-qmc-capi
LIB_DIR="$PWD/target/release"
[ -f "$LIB_DIR/libricemath_qmc_capi.so" ] || fail "no libricemath_qmc_capi.so in target/release"

mkdir -p target/swift
CARGO_PROFILE_DEV_OPT_LEVEL=2 cargo run --offline --locked --quiet -p ricemath-qmc-wasm \
  --example fixture_results > target/swift/fixture_results.tsv
[ -s target/swift/fixture_results.tsv ] || fail "the replay data is empty"

SWIFT_FLAGS=(--package-path swift --scratch-path "$PWD/target/swift"
  -Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")

RICEMATH_QMC_RESULTS="$PWD/target/swift/fixture_results.tsv" \
  swift test -c release -Xswiftc -enable-testing "${SWIFT_FLAGS[@]}" 2>&1 | tee target/swift/test.log
grep -Eq 'Executed [1-9][0-9]* tests?, with 0 failures' target/swift/test.log \
  || fail "no XCTest line 'Executed N tests, with 0 failures'"
if grep -Eq 'skipped|Skipped' target/swift/test.log; then fail "a test was skipped"; fi
grep -q 'Swift replay: ' target/swift/test.log || fail "the replay test did not run"

swift build -c release "${SWIFT_FLAGS[@]}" --product RiceMathQmcExample
python3 -I - <<'PY'
import re
import sys
from pathlib import Path

page = Path("swift/README.md").read_text()
m = re.search(r"## Example\n.*?```swift\n(.*?)```.*?```text\n(.*?)```", page, flags=re.DOTALL)
if not m:
    sys.exit("Swift gate: the page has no example with its output")
program = Path("swift/Sources/RiceMathQmcExample/main.swift").read_text()
if program != m.group(1):
    sys.exit("Swift gate: the example on the page differs from main.swift")
Path("target/swift/example.expected").write_text(m.group(2))
PY
target/swift/release/RiceMathQmcExample > target/swift/example.out
diff -u target/swift/example.expected target/swift/example.out
echo "Swift: tests and example passed"
