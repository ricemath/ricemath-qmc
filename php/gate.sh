#!/usr/bin/env bash
# Gate of the PHP package: works alone in a new clone. A missing php is the only SKIPPED case.
set -euo pipefail
HERE="${BASH_SOURCE[0]%/*}"; [ "$HERE" != "${BASH_SOURCE[0]}" ] || HERE=.
cd "$HERE/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' \
  || { echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' \
  || { echo "PHP: the ffi extension is not loaded" >&2; exit 1; }

python3 -I tools/gen_php.py --check
python3 -I tools/check_pages.py

J="-j 2"
nice -n 10 cargo build --release --offline --locked $J -p ricemath-qmc-capi
case "$(uname -s)" in
  Darwin) PHP_QMC_FILE=libricemath_qmc_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) PHP_QMC_FILE=ricemath_qmc_capi.dll ;;
  *) PHP_QMC_FILE=libricemath_qmc_capi.so ;;
esac
PHP_QMC_LIB="$PWD/target/release/$PHP_QMC_FILE"
[ -f "$PHP_QMC_LIB" ] || { echo "PHP: the C library was not built: $PHP_QMC_LIB" >&2; exit 1; }

# The replay data: the same command as the Java step of tools/gate.sh, with its own output.
mkdir -p target/php
CARGO_PROFILE_DEV_OPT_LEVEL=2 nice -n 10 cargo run --offline --locked $J --quiet \
  -p ricemath-qmc-wasm --example fixture_results > target/php/fixture_results.tsv

while IFS= read -r f; do php -l "$f" >/dev/null; done < <(find php -name '*.php' | sort)

export RICEMATH_QMC_LIB="$PHP_QMC_LIB"
for t in coverage errors loader page; do
  php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$t.php"
done
php -d ffi.enable=1 -d memory_limit=1G php/tests/replay.php target/php/fixture_results.tsv
echo "PHP: gate passed"
