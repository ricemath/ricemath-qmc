#!/usr/bin/env bash
# Kotlin package gate: generator check, compile, tests, replay and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is absent" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is absent" >&2; exit 1; }
KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "Kotlin: kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL" >&2; exit 1; }

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-qmc-capi
LIB="$PWD/target/release/libricemath_qmc_capi.so"
OUT=target/kotlin
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"

# The same command as the Java step of tools/gate.sh, with its output in target/kotlin/.
CARGO_PROFILE_DEV_OPT_LEVEL=2 cargo run --offline --locked --quiet -p ricemath-qmc-wasm \
  --example fixture_results > "$OUT/fixture_results.tsv"

javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/qmc/*.java
KT_MAIN=$(find kotlin/src/main/kotlin -name '*.kt')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" $KT_MAIN
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/test" kotlin/src/test/kotlin/TestMain.kt

CP="$OUT/java:$OUT/classes:$OUT/test:$STDLIB"
run() { java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED -Dricemath.qmc.lib="$LIB" -cp "$CP" "$@"; }
run TestMainKt coverage
run TestMainKt errors
run TestMainKt page
run TestMainKt replay "$OUT/fixture_results.tsv"

# The example of the page: take the code and the output from the page, run it, compare.
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("kotlin/README.md").read_text()
part = text.split("## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", part, re.S).group(1)
expected = re.search(r"```text\n(.*?)```", part, re.S).group(1)
Path(sys.argv[1], "Example.kt").write_text(code)
Path(sys.argv[1], "expected.txt").write_text(expected)
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example/classes" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.qmc.lib="$LIB" \
  -cp "$OUT/java:$OUT/classes:$OUT/example/classes:$STDLIB" ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Kotlin package: generator, coverage, errors, page, replay and the example of the page passed"
