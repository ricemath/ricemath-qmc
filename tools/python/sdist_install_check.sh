#!/usr/bin/env bash
# Install the pyrmathqmc source package in a fresh virtual environment with no built C library, then
# run the replay test on it.
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# The Rust fixture records come from RICEMATH_QMC_RESULTS (default target/wasm/fixture_results.tsv).
set -euo pipefail
dir=${1:?folder with the source package}
results=${2:?replay results file}
root=$(cd "$(dirname "$0")/../.." && pwd)
dir=$(cd "$dir" && pwd)
results=$(cd "$(dirname "$results")" && pwd)/$(basename "$results")
records=${RICEMATH_QMC_RESULTS:-$root/target/wasm/fixture_results.tsv}
unset RICEMATH_QMC_FRESH_LIB RICEMATH_QMC_LIB PYTHONPATH
work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
archive=$(ls "$dir"/*.tar.gz | head -n 1)
python3 -m venv --system-site-packages "$work/venv"
if [ -x "$work/venv/Scripts/python.exe" ]; then py="$work/venv/Scripts/python.exe"; else py="$work/venv/bin/python"; fi
cd "$work"
if "$py" -c "import maturin" 2>/dev/null; then
  "$py" -m pip install --no-deps --no-build-isolation "$archive"
else
  mkdir unpacked wheelhouse
  tar -xzf "$archive" -C unpacked
  (cd unpacked/* && maturin build --release --offline --out "$work/wheelhouse")
  "$py" -m pip install --no-deps --no-index --find-links wheelhouse pyrmathqmc
fi
site=$("$py" -c "import sysconfig; print(sysconfig.get_paths()['purelib'])")
if [ -e "$site/pyrmathqmc/_lib" ]; then echo "sdist check: _lib/ exists in the install" >&2; exit 1; fi
mkdir run
cd run
"$py" -I - <<'PY'
import pathlib
from pyrmathqmc import _functions, _native
module = _native._module_file()
assert module is not None and module.is_file(), "module file not found"
assert not (pathlib.Path(_native.__file__).parent / "_lib").exists()
assert _functions._LIB._name == str(module), (_functions._LIB._name, module)
PY
RICEMATH_QMC_EXPECT_BACKEND=pyo3 RICEMATH_QMC_RESULTS="$records" RICEMATH_QMC_FRESH_RESULTS="$results" \
  "$py" "$root/python/tests/test_replay.py"
echo "sdist check: ok"
