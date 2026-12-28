#!/usr/bin/env bash
# Visual Basic gate: build the example and the tests over the C# assembly, replay, and run the page example.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1

echo "== Visual Basic: C library"
cargo build --release --offline --locked -p ricemath-qmc-capi
LIB="$PWD/target/release/libricemath_qmc_capi.so"
case "$(uname -s)" in
  Darwin) LIB="$PWD/target/release/libricemath_qmc_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) LIB="$PWD/target/release/ricemath_qmc_capi.dll" ;;
esac
[ -f "$LIB" ] || { echo "FAILED: $LIB is missing"; exit 1; }

echo "== Visual Basic: replay data"
mkdir -p target/vb target/vb/nosrc
CARGO_PROFILE_DEV_OPT_LEVEL=2 cargo run --offline --locked --quiet -p ricemath-qmc-wasm --example fixture_results > target/vb/fixture_results.tsv

echo "== Visual Basic: restore and build without a package source"
for proj in vb/example/Example.vbproj vb/tests/RiceMath.Qmc.Vb.Tests.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$proj" --no-restore -c Release -warnaserror
done

echo "== Visual Basic: tests"
EX_OUT=target/vb/bin/Example/Release/net10.0
TS_OUT=target/vb/bin/RiceMath.Qmc.Vb.Tests/Release/net10.0
RICEMATH_QMC_LIB="$LIB" dotnet "$TS_OUT/RiceMath.Qmc.Vb.Tests.dll" target/vb/fixture_results.tsv

echo "== Visual Basic: example of the page"
python3 -I - <<'PY'
import re, sys
from pathlib import Path
page = Path("vb/README.md").read_text()
code = re.search(r"```vb\n(.*?)```", page, re.S)
out = re.search(r"\nOutput:\n\n```text\n(.*?)```", page, re.S)
if not code or not out:
    sys.exit("FAILED: vb/README.md has no vb example or no output block")
if code.group(1) != Path("vb/example/Program.vb").read_text():
    sys.exit("FAILED: the example of vb/README.md differs from vb/example/Program.vb")
Path("target/vb/expected.txt").write_text(out.group(1))
PY
RICEMATH_QMC_LIB="$LIB" dotnet "$EX_OUT/Example.dll" > target/vb/actual.txt
diff target/vb/expected.txt target/vb/actual.txt || { echo "FAILED: the output of the example differs from the page"; exit 1; }
echo "Visual Basic: tests and example passed"
