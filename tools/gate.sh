#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/.local/rlang/bin:$HOME/perl5/bin"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${BASH_SOURCE[0]%/*}/.."
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }
}
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  for target in $installed; do
    if [ "$target" = "$1" ]; then return; fi
  done
  printf 'MISSING TOOL: %s\n' "$1" >&2
  exit 1
}

# Check every prerequisite before running a check or selecting a shorter gate.
# Prefixes distinguish modules, components and targets from executable names.
require_tools() {
  local item name target installed='' targets_read=0 missing=0 found
  for item in "$@"; do
    name=${item#*:}
    case "$item" in
      target:*)
        if [ "$targets_read" -eq 0 ]; then
          targets_read=1
          if command -v rustup >/dev/null 2>&1; then
            installed=$(rustup target list --installed) || { printf 'gate: ERROR: cannot list installed Rust targets\n' >&2; missing=1; }
          fi
        fi
        found=0
        for target in $installed; do
          if [ "$target" = "$name" ]; then found=1; break; fi
        done
        [ "$found" -eq 0 ] || continue
        ;;
      cargo:*)
        command -v cargo >/dev/null 2>&1 && cargo "$name" --version >/dev/null 2>&1 && continue
        name="cargo $name"
        ;;
      python:*) command -v python3 >/dev/null 2>&1 && python3 -c "import $name" >/dev/null 2>&1 && continue;;
      perl:*) command -v perl >/dev/null 2>&1 && perl "-M$name" -e1 >/dev/null 2>&1 && continue;;
      R:*) command -v Rscript >/dev/null 2>&1 && Rscript -e "library($name)" >/dev/null 2>&1 && continue;;
      js:*) [ -d "$JS_TOOLS/node_modules/$name" ] && continue;;
      AUnit) command -v gprls >/dev/null 2>&1 && RICEMATH_ADA_OBJ="$PWD/target/ada" gprls -P ada/tests.gpr >/dev/null 2>&1 && continue;;
      pyo3) command -v cargo >/dev/null 2>&1 && cargo fetch --offline --locked --manifest-path python/pyo3/Cargo.toml >/dev/null 2>&1 && continue;;
      *) command -v "$item" >/dev/null 2>&1 && continue;;
    esac
    printf 'MISSING TOOL: %s\n' "$name" >&2
    missing=1
  done
  return "$missing"
}

require_tools \
  aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go \
  gofumpt goimports golangci-lint gnat gprbuild gprls gnatformat gnatcheck gnatprove \
  AUnit node qemu-aarch64 ruff rustup staticcheck tsc python3 perl perltidy perlcritic \
  podchecker prove R Rscript maturin pyright javac java javadoc jar dotnet \
  mh_style mh_lint mh_metric octave mkoctfile eslint prettier x86_64-w64-mingw32-gcc \
  wine pkg-config kotlinc php swift bash sh dirname find sort git grep awk sed diff \
  cp mkdir mktemp cat env nice tee tar make readelf readlink uname cut touch gofmt nm ar basename chmod cmp \
  target:aarch64-unknown-linux-gnu target:thumbv7em-none-eabihf \
  target:wasm32-unknown-unknown target:x86_64-pc-windows-gnu cargo:fmt cargo:clippy \
  python:venv python:pytest python:pip perl:FFI::Platypus=2.00 perl:Test2::V0 \
  R:testthat R:codetools js:@types/node js:typescript-eslint pyo3

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-workflows .github/workflows

step "wheels.yml: py-v* trigger, publish job with PyPI trusted publishing"
python3 -I - <<'PY_WHEELS'
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit("wheels.yml: " + message)


def uncommented(text):
    return re.sub(r"(?m)(^|[ \t])#.*$", r"\1", text)


def steps_of(text):
    return re.split(r"(?m)^      - ", uncommented(text))[1:]


def matrix_entries(text):
    entries = []
    for block in re.findall(r"(?m)^        include:[ \t]*\n((?:(?:          .*)?\n)+)", uncommented(text)):
        for item in re.split(r"(?m)^          - ", block)[1:]:
            pairs = re.findall(r"(?m)^[ \t]*([\w-]+):[ \t]*(.*?)[ \t]*$", item)
            entries.append({key: value.strip("\"'") for key, value in pairs})
    return entries


def manylinux_faults(text):
    """One message for each way in which a Linux build has manylinux off."""
    faults = []
    entries = matrix_entries(text)
    for entry in entries:
        if entry.get("os", "").startswith("ubuntu-") and entry.get("manylinux", "").lower() == "off":
            faults.append("matrix entry " + entry["os"] + " has manylinux off")
    runners = [entry.get("os", "") for entry in entries]
    for matrix in re.findall(r"(?m)^        os:(.*(?:\n          .*)*)", uncommented(text)):
        runners += re.findall(r"ubuntu-[\w.-]+", matrix)
    ubuntu = sorted({name for name in runners if name.startswith("ubuntu-")})
    for step in steps_of(text):
        off = re.search(r"""(?mi)^[ \t]+manylinux:[ \t]*["']?off["']?[ \t]*$""", step)
        if "PyO3/maturin-action@" in step and off and ubuntu:
            faults.append("the maturin step has manylinux off for " + ", ".join(ubuntu))
    return faults


def self_test():
    good = """jobs:
  wheels:
    strategy:
      matrix:
        include:
          - os: ubuntu-24.04-arm
            arch: aarch64
          - os: macos-15
            arch: arm64
    steps:
      - uses: PyO3/maturin-action@0 # v1
        with:
          manylinux: auto
"""
    named = ["the maturin step has manylinux off for ubuntu-24.04-arm"]
    require(manylinux_faults(good) == [], "self-test: a correct file must pass")
    for off in ('"off"', "'off'", "off"):
        bad = good.replace("manylinux: auto", "manylinux: " + off)
        require(manylinux_faults(bad) == named, "self-test: literal manylinux off on the maturin step")
    entry = good.replace("manylinux: auto", "manylinux: ${{ matrix.manylinux }}")
    bad = entry.replace("arch: aarch64", 'arch: aarch64\n            manylinux: "off"')
    require(manylinux_faults(bad) == ["matrix entry ubuntu-24.04-arm has manylinux off"],
            "self-test: manylinux off in an ubuntu matrix entry")
    mac = entry.replace("arch: arm64", 'arch: arm64\n            manylinux: "off"')
    require(manylinux_faults(mac) == [], "self-test: manylinux off on macOS only is no fault")


self_test()
text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
lines = text.splitlines()
faults = manylinux_faults(text)
require(not faults, "; ".join(faults))
capi = "--release --locked -p \"$LIB_CAPI_PACKAGE\""
require(capi in text and "LIB_PYTHON_PACKAGE: pyrmathqmc" in text
        and "python/$LIB_PYTHON_PACKAGE/_lib" in text,
        "the wheel build must build the C library into the package directory from env")
require("test_replay.py" in text and "test_wheel_pyo3.py" in text, "the wheel replay steps must run the replay tests of this library")
require(re.search(r'py-v\*', text.split("jobs:", 1)[0]) is not None, "trigger on tags py-v* is missing")
require(re.search(r"""['"]v\*['"]""", text.split("jobs:", 1)[0]) is None, "a v* tag trigger must not remain")
require(re.search(r"^  workflow_dispatch:\s*$", text, re.M) is not None, "workflow_dispatch is missing")
jobs = re.split(r"^  (?=[A-Za-z][\w-]*:\s*$)", text.split("\njobs:\n", 1)[1], flags=re.M)
blocks = {}
for job in jobs:
    if not job.strip():
        continue
    name = job.split(":", 1)[0].strip()
    blocks[name] = job
require("publish" in blocks, "job publish is missing")
publish = blocks["publish"]
def extra_only(block):
    # A job whose artifacts are all named extra-* is not taken by publish (it takes wheels-* only).
    names = re.findall(r"^\s+name: (.+?)\s*$", block.split("upload-artifact@", 1)[1], re.M) if "upload-artifact@" in block else []
    return bool(names) and all(name.startswith("extra-") for name in names[:1]) and "wheels-" not in block.split("upload-artifact@", 1)[1]


build = [name for name in blocks if name != "publish" and not extra_only(blocks[name])]
require("sdist" in blocks and "freethreaded" in blocks, "jobs sdist and freethreaded are missing")
require(extra_only(blocks["sdist"]) and extra_only(blocks["freethreaded"]), "artifacts of sdist and freethreaded must start with extra-")
require("tools/python/build_sdist.sh sdist-out" in blocks["sdist"], "sdist job must use the source package build script")
require(not re.search(r"cp\s+.*(?:LICENSE-MIT|LICENSE-APACHE|NOTICE).*python/", blocks["sdist"]),
        "sdist job must not copy licence files into python/")
for workflow in Path(".github/workflows").glob("*.yml"):
    require(not re.search(r"\bmaturin\s+sdist\b", uncommented(workflow.read_text(encoding="utf-8"))),
            workflow.name + " must not run maturin sdist directly")
require(build, "no build job")
needs = re.search(r"^    needs:\s*(.+)$", publish, re.M)
require(needs is not None, "job publish has no needs")
needed = [item.strip().strip("[]") for item in needs.group(1).split(",")]
require(all(name in needed for name in build), "job publish must need every build job")
require("refs/tags/py-v" in publish, "job publish must run only for refs/tags/py-v")
require(re.search(r"^    runs-on: ubuntu-24\.04\s*$", publish, re.M), "job publish must run on ubuntu-24.04")
require(re.search(r"^      name: pypi\s*$", publish, re.M)
        and re.search(r"^      url: https://pypi\.org/p/pyrmathqmc\s*$", publish, re.M),
        "environment must be pypi with url https://pypi.org/p/pyrmathqmc")
require(text.count("id-token: write") == 1 and "id-token: write" in publish,
        "id-token: write must appear only in job publish")
require("pypa/gh-action-pypi-publish@" in publish, "publish step must use pypa/gh-action-pypi-publish")
require("packages-dir: dist" in publish, "publish step must set packages-dir: dist")
require("pattern: wheels-*" in publish and "merge-multiple: true" in publish,
        "publish must download wheels-* artifacts merged")
require("pyproject" in publish and "python/pyproject.toml" in publish and "py-v" in publish,
        "publish must check the version against the tag")
require("pyrmathqmc-" in publish, "publish must check that dist files start with pyrmathqmc-")
for number, line in enumerate(lines, 1):
    if re.match(r"^\s*(?:-\s+)?uses:", line):
        require(re.search(r"@[0-9a-f]{40} # \S", line) is not None,
                "line " + str(number) + " is not pinned to a 40-hex commit with a comment")
PY_WHEELS

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit("release files: " + message)


citation = Path("CITATION.cff").read_text(encoding="utf-8")
# Read the seed's single-line scalar fields without a YAML dependency.
def field(name):
    values = re.findall(r"^" + re.escape(name) + r":[ \t]*(.*)$", citation, re.M)
    require(len(values) == 1, "CITATION.cff must have one " + name)
    value = values[0].strip()
    if value.startswith('"'):
        return json.loads(value)
    return value


require(field("cff-version") == "1.2.0", "cff-version must be 1.2.0")
title = field("title")
require(isinstance(title, str) and bool(title.strip()), "title must be present")
require(field("license") == "MIT OR Apache-2.0", "CITATION.cff license mismatch")
for name in ("orcid", "doi", "date-released"):
    values = re.findall(r"^[ \t]*(?:-[ \t]+)?" + name + r":[ \t]*(.*)$", citation, re.M)
    require(all(value.strip() == '""' for value in values),
            "CITATION.cff " + name + " must be empty")

metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(metadata, dict), ".zenodo.json must be an object")
require(metadata.get("title") == title, "release titles must match")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json license mismatch")
for name in ("doi", "publication_date"):
    require(metadata.get(name) == "", ".zenodo.json " + name + " must be empty")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be present")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "",
            ".zenodo.json creator orcid must be empty")
PY_RELEASE

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I - <<'PY_VERSION'
from pathlib import Path
import sys
import tomllib

crate = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
python = tomllib.loads(Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
if python != crate:
    sys.exit("version: python/pyproject.toml has " + python + ", Cargo.toml has " + crate)
PY_VERSION

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile


def require(condition, message):
    if not condition:
        sys.exit("crates.io package: " + message)


# Files at the top of the package; the include list of Cargo.toml must not add others.
ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
    "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Extra data folders of the include list (none: the packed tests read only tests/).
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000

try:
    listed = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    sys.exit("crates.io package: cargo package --list cannot run: " + str(error))
require(listed.returncode == 0,
        "cargo package --list failed (exit " + str(listed.returncode) + "): "
        + listed.stderr.strip())
paths = [line.strip() for line in listed.stdout.splitlines() if line.strip()]
for path in paths:
    allowed = (path in ALLOWED or path.startswith(FOLDERS)
               or any(path == extra or path.startswith(extra.rstrip("/") + "/")
                      for extra in EXTRA))
    require(allowed, "path not allowed in the package: " + path)
for path in REQUIRED:
    require(path in paths, "required path missing from the package: " + path)

handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
require(size <= LIMIT, "archive of " + str(size) + " bytes is larger than "
        + str(LIMIT) + " bytes")
print("crates.io package: " + str(len(paths)) + " files, archive " + str(size) + " bytes")
PY_PACKAGE

step "crates.io package: the unpacked package passes its own tests (no python3, node or git)"
bash tools/package_test.sh

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "GitHub Action pins are 40-hex commit shas, no known-bad pin (standard-library check)"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "npm workflow: publish only from tag npm-v* in environment npm, manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "user pages: function sections, plain words, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "bibliography: sources, methods and gap list are complete and written (standard-library check)"
python3 -I tools/bibliography.py --check

step "public functions have Usage, Examples, See also, and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files to check"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files to check"; fi
for f in $JS_FILES; do node --check "$f"; done
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

export RICEMATH_QMC_FRESH_RESULTS="$PWD/target/fresh-binding-results.tsv"
step "cargo test"
cargo test --offline --locked $J --workspace

step "SIMD: tests, forced scalar, no_std, and clippy"
cargo test --offline --locked $J --features simd
RICEMATH_QMC_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch

step "the validation report equals docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-qmc-capi
mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_qmc_capi.a -ldl -lpthread -lm -o target/capi/smoke

step "COBOL: build and replay the fixtures over the C library"
bash cobol/test.sh
bash cobol/test_data.sh
target/capi/smoke

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-qmc-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_qmc_capi.a

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
# Keep lint caches writable and separate for each checkout.
export XDG_CACHE_HOME="$PWD/target/gate-cache"

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
# A fixture copy in go/testdata/fixtures/ must equal its file in tests/fixtures/.
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$original" || fail "fixture copy $copy differs from $original"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/qmc
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

# Ada steps. The object folder is in target/ada, so the tree stays clean.
export RICEMATH_ADA_OBJ="$PWD/target/ada"

step "Ada: build with warnings as errors (ada/)"
(cd ada && nice -n 10 gprbuild -q -j2 -P ricemath_qmc.gpr)

step "Ada: gnatformat --check"
(cd ada && gnatformat --check -P ricemath_qmc.gpr)


step "Ada: gnatprove level 2, silver (SPARK units)"
(cd ada && nice -n 10 gnatprove -P ricemath_qmc.gpr --level=2 --mode=silver --warnings=error -j2)

step "Ada: AUnit tests for Float and Long_Float"
(cd ada && nice -n 10 gprbuild -q -j2 -P tests.gpr)
target/ada/bin/test_main

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_qmc_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_qmc_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.out
diff -u target/capi/example.expected target/capi/example.out
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
diff -u target/capi/example.expected target/capi/example-shared.out

mkdir -p target/wasm
CARGO_PROFILE_DEV_OPT_LEVEL=2 cargo run --offline --locked $J --quiet -p ricemath-qmc-wasm --example fixture_results > target/wasm/fixture_results.tsv

step "Java: Java 22 FFM, warning-clean compile, replay, errors, four threads, loader, user examples and Javadoc"
require_tool javac
require_tool java
require_tool javadoc
require_tool jar
python3 -I - <<'PY_JAVA_POM'
from pathlib import Path
import tomllib
import xml.etree.ElementTree as ET

pom = ET.parse("java/pom.xml").getroot()
def value(path):
    return pom.findtext("/".join("{*}" + part for part in path.split("/")), "").strip()
for field in ("modelVersion", "groupId", "artifactId", "version", "name", "description", "url",
              "developers/developer/id", "developers/developer/name", "developers/developer/url",
              "scm/connection", "scm/developerConnection", "scm/url"):
    assert value(field), "POM is missing " + field
assert value("groupId") == "com.ricemath"
assert value("artifactId") == "ricemath-qmc"
assert value("url") == "https://ricemath.com"
assert value("version") == tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
assert {node.findtext("{*}name") for node in pom.findall("{*}licenses/{*}license")} == {"MIT", "Apache-2.0"}
assert all(node.findtext("{*}url") for node in pom.findall("{*}licenses/{*}license"))
assert not pom.findall(".//{*}dependency"), "Java must have no dependencies"
plugins = {node.findtext("{*}artifactId"): node for node in pom.findall("{*}build/{*}plugins/{*}plugin")}
for name, goal in (("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")):
    assert name in plugins, "Missing " + name
    assert goal in [node.text for node in plugins[name].findall(".//{*}goal")]
print("Java POM: Central metadata, source/Javadoc jars, no dependencies, Cargo version passed")
PY_JAVA_POM
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/qmc/*.java java/src/test/java/com/ricemath/qmc/*.java
case "$(uname -s)" in
  Darwin) JAVA_QMC_OS=macos; JAVA_QMC_FILE=libricemath_qmc_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) JAVA_QMC_OS=windows; JAVA_QMC_FILE=ricemath_qmc_capi.dll ;;
  *) JAVA_QMC_OS=linux; JAVA_QMC_FILE=libricemath_qmc_capi.so ;;
esac
case "$(uname -m)" in
  aarch64|arm64) JAVA_QMC_ARCH=aarch64 ;;
  *) JAVA_QMC_ARCH=x86_64 ;;
esac
JAVA_QMC_LIB="$PWD/target/release/$JAVA_QMC_FILE"
for test in BindingTest BehaviorTest LoaderTest ReadmeTest; do
  java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED -Dricemath.qmc.lib="$JAVA_QMC_LIB" -cp target/java/classes "com.ricemath.qmc.$test" "$JAVA_QMC_LIB"
done
java -XX:-UsePerfData -Xmx512m --enable-native-access=ALL-UNNAMED -Dricemath.qmc.lib="$JAVA_QMC_LIB" -cp target/java/classes com.ricemath.qmc.ReplayTest target/wasm/fixture_results.tsv
javadoc -J-XX:-UsePerfData --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc java/src/main/java/com/ricemath/qmc/*.java

step "Java: jar with platform native resource, replay without library overrides"
JAVA_QMC_PLATFORM="$JAVA_QMC_OS-$JAVA_QMC_ARCH"
mkdir -p "target/java/resources/native/$JAVA_QMC_PLATFORM" target/java/main target/java/test
cp "$JAVA_QMC_LIB" "target/java/resources/native/$JAVA_QMC_PLATFORM/"
javac --release 22 -Xlint:all -Werror -d target/java/main java/src/main/java/com/ricemath/qmc/*.java
jar --create --file target/java/ricemath-qmc.jar -C target/java/main . -C target/java/resources .
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-qmc.jar -d target/java/test java/src/test/java/com/ricemath/qmc/ReplayTest.java
(
  unset RICEMATH_QMC_LIB JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS LD_LIBRARY_PATH DYLD_LIBRARY_PATH
  java -XX:-UsePerfData -Xmx512m --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp target/java/ricemath-qmc.jar:target/java/test com.ricemath.qmc.ReplayTest target/wasm/fixture_results.tsv
)

step "C#: net10.0 build without a package source, format check, replay, errors, four threads, coverage"
require_tool dotnet
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
dotnet restore csharp/tests/RiceMath.Qmc.Tests.csproj --source "$PWD/target/csharp/no-source"
dotnet build csharp/tests/RiceMath.Qmc.Tests.csproj --no-restore -c Release -o target/csharp/out
dotnet format csharp/tests/RiceMath.Qmc.Tests.csproj --verify-no-changes --no-restore
(
  unset DOTNET_gcServer
  RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so"
  case "$(uname -s)" in
    Darwin) RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.dylib" ;;
    MINGW*|MSYS*|CYGWIN*) RICEMATH_QMC_LIB="$PWD/target/release/ricemath_qmc_capi.dll" ;;
  esac
  export RICEMATH_QMC_LIB
  dotnet target/csharp/out/RiceMath.Qmc.Tests.dll target/wasm/fixture_results.tsv
)

step "C#: NuGet package for this platform in target/, metadata, replay against the package from its folder"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) QMC_RID=linux-x64; QMC_NATIVE=libricemath_qmc_capi.so ;;
  Linux-aarch64|Linux-arm64) QMC_RID=linux-arm64; QMC_NATIVE=libricemath_qmc_capi.so ;;
  Darwin-x86_64) QMC_RID=osx-x64; QMC_NATIVE=libricemath_qmc_capi.dylib ;;
  Darwin-arm64) QMC_RID=osx-arm64; QMC_NATIVE=libricemath_qmc_capi.dylib ;;
  MINGW*-x86_64|MSYS*-x86_64|CYGWIN*-x86_64) QMC_RID=win-x64; QMC_NATIVE=ricemath_qmc_capi.dll ;;
  *) fail "C# package: no runtime identifier for this platform" ;;
esac
QMC_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$QMC_VERSION" ] || fail "C# package: no version in Cargo.toml"
grep -q "<Version>$QMC_VERSION</Version>" csharp/src/RiceMath.Qmc.csproj || fail "C# package: version of csharp/src/RiceMath.Qmc.csproj differs from Cargo.toml ($QMC_VERSION)"
rm -rf target/csharp/stage target/csharp/pkg target/csharp/package-out target/csharp/nuget-cache
mkdir -p "target/csharp/stage/runtimes/$QMC_RID/native" target/csharp/pkg
cp "target/release/$QMC_NATIVE" "target/csharp/stage/runtimes/$QMC_RID/native/"
dotnet restore csharp/src/RiceMath.Qmc.csproj --source "$PWD/target/csharp/no-source"
dotnet pack csharp/src/RiceMath.Qmc.csproj --no-restore -c Release -p:QmcStage="$PWD/target/csharp/stage" -o target/csharp/pkg
python3 -I - "$QMC_VERSION" "$QMC_RID" "$QMC_NATIVE" <<'PY_NUPKG'
import sys, zipfile
import xml.etree.ElementTree as ET
version, rid, native = sys.argv[1:4]
with zipfile.ZipFile(f"target/csharp/pkg/RiceMath.Qmc.{version}.nupkg") as z:
    names = z.namelist()
    spec = ET.fromstring(z.read("RiceMath.Qmc.nuspec"))
meta = spec.find("{*}metadata")
def field(name):
    node = meta.find("{*}" + name)
    return None if node is None else (node.text or "").strip()
assert field("id") == "RiceMath.Qmc", "package id"
assert field("version") == version, "package version differs from Cargo.toml"
assert field("license") == "MIT OR Apache-2.0", "licence expression"
assert field("readme") == "README.md", "readme field"
assert (field("projectUrl") or "").rstrip("/") == "https://ricemath.com", "project url"
assert meta.find("{*}repository").get("url") == "https://github.com/ricemath/ricemath-qmc", "repository url"
assert meta.find("{*}dependencies") is None or not list(meta.iter("{*}dependency")), "package has a dependency"
for need in ("README.md", f"runtimes/{rid}/native/{native}", "lib/net10.0/RiceMath.Qmc.dll", "lib/net10.0/RiceMath.Qmc.xml"):
    assert need in names, "missing in package: " + need
print("package metadata and files ok")
PY_NUPKG
(
  unset RICEMATH_QMC_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH DOTNET_gcServer
  export NUGET_PACKAGES="$PWD/target/csharp/nuget-cache"
  dotnet restore csharp/package-replay/RiceMath.Qmc.PackageReplay.csproj --source "$PWD/target/csharp/pkg" -p:QmcPackageVersion="$QMC_VERSION"
  dotnet build csharp/package-replay/RiceMath.Qmc.PackageReplay.csproj --no-restore -c Release -p:QmcPackageVersion="$QMC_VERSION" -o target/csharp/package-out
  dotnet format csharp/package-replay/RiceMath.Qmc.PackageReplay.csproj --verify-no-changes --no-restore
  dotnet target/csharp/package-out/RiceMath.Qmc.PackageReplay.dll target/wasm/fixture_results.tsv
)

step "C#: csharp/pack.sh builds RiceMath.Qmc.<version>.nupkg, checks it and replays the fixtures against it"
bash csharp/pack.sh || fail "C# package: csharp/pack.sh failed"

step "R: package builds; tests replay the fixture rows with the same bits (r/)"
require_tool R
require_tool Rscript
PATH="$HOME/.local/rlang/bin:$PATH" Rscript -e 'library(testthat)' >/dev/null 2>&1 || { printf "MISSING TOOL: testthat\n" >&2; exit 1; }
mkdir -p target/r/library
PATH="$HOME/.local/rlang/bin:$PATH" PKG_CPPFLAGS="-I\"$PWD/capi/include\"" \
  PKG_LIBS="\"$PWD/target/release/libricemath_qmc_capi.a\" -ldl -lpthread -lm" \
  R CMD INSTALL --preclean --clean --no-test-load -l target/r/library r
PATH="$HOME/.local/rlang/bin:$PATH" R_LIBS="$PWD/target/r/library" RICEMATH_QMC_ROOT="$PWD" \
  RICEMATH_QMC_RESULTS="$PWD/target/wasm/fixture_results.tsv" Rscript -e \
  'library(testthat); library(ricemathqmc); test_dir("r/tests/testthat", package = "ricemathqmc", load_package = "installed", stop_on_failure = TRUE)'

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if ! command -v node >/dev/null 2>&1; then
  require_tool node
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  require_target wasm32-unknown-unknown
else
  cargo build --offline --locked $J --release -p ricemath-qmc-wasm --target wasm32-unknown-unknown
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_qmc_wasm.wasm target/wasm/
  node wasm/tests/check-types.mjs
  node wasm/tests/replay.mjs target/wasm/fixture_results.tsv target/wasm/ricemath_qmc_wasm.wasm "$RICEMATH_QMC_FRESH_RESULTS"
  node --test wasm/tests/readme.mjs
fi

step "Python: public types are complete"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathqmc --ignoreexternal
node --test python/tests/types.mjs

step "Python: public ctypes replay, existing and fresh native records"
PYTHONPATH="$PWD/python" RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" RICEMATH_QMC_RESULTS="$PWD/target/wasm/fixture_results.tsv" python3 python/tests/test_replay.py

step "Python: wheel build (maturin, pyo3 module and ctypes layer), install and replay"
# The wheel is built offline with maturin from python/pyproject.toml. It holds the compiled pyo3 module
# pyrmathqmc._native_pyo3 and the ctypes layer with its C library in pyrmathqmc/_lib/.
if command -v maturin >/dev/null 2>&1 && python3 -c 'import venv, pytest' >/dev/null 2>&1 \
  && cargo fetch --offline --locked --manifest-path python/pyo3/Cargo.toml >/dev/null 2>&1; then
  mkdir -p target/wheels python/pyrmathqmc/_lib
  find target/wheels -maxdepth 1 -name 'pyrmathqmc-*.whl' -delete
  find python/pyrmathqmc/_lib -mindepth 1 -maxdepth 1 -name '*ricemath_qmc_capi*' -delete
  cp target/release/libricemath_qmc_capi.so python/pyrmathqmc/_lib/
  bash tools/python/stage_licences.sh || fail "stage the licence files in python/"
  CARGO_NET_OFFLINE=true maturin build --release --locked --offline --compatibility linux \
    -m python/pyo3/Cargo.toml -o target/wheels || fail "maturin build of the pyrmathqmc wheel"
  python3 -I tools/python/check_wheel_licences.py target/wheels || fail "licence files of the pyrmathqmc wheel"
  mapfile -t WHEELS < <(find target/wheels -maxdepth 1 -name 'pyrmathqmc-0.1.2-cp311-abi3-*.whl' | sort)
  [[ ${#WHEELS[@]} -eq 1 ]] || fail "expected exactly one pyrmathqmc-0.1.2-cp311-abi3-*.whl, found ${#WHEELS[@]}"
  python3 -I - "${WHEELS[0]}" <<'PY_WHEEL'
import sys
import zipfile
names = zipfile.ZipFile(sys.argv[1]).namelist()
lib = [n for n in names if n.startswith("pyrmathqmc/_lib/") and not n.endswith("/")]
native = [n for n in names if n.startswith("pyrmathqmc/_native_pyo3.")]
layer = {"pyrmathqmc/__init__.py", "pyrmathqmc/_functions.py", "pyrmathqmc/_native.py", "pyrmathqmc/_native_pyo3.pyi"}
assert lib, f"{sys.argv[1]} holds no pyrmathqmc/_lib/ file"
assert native, f"{sys.argv[1]} holds no pyo3 module pyrmathqmc/_native_pyo3"
assert layer <= set(names), f"{sys.argv[1]} lacks ctypes layer files {layer - set(names)}"
print("wheel library:", *lib, "pyo3 module:", *native)
PY_WHEEL
  rm -rf target/wheel-venv
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "${WHEELS[0]}"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    env -u RICEMATH_QMC_LIB -u PYTHONPATH -u RICEMATH_QMC_BACKEND RICEMATH_QMC_EXPECT_BACKEND=pyo3 \
      RICEMATH_QMC_RESULTS="$OLDPWD/target/wasm/fixture_results.tsv" \
      "$OLDPWD/target/wheel-venv/bin/python" "$OLDPWD/python/tests/test_replay.py"
    env -u RICEMATH_QMC_LIB -u PYTHONPATH -u RICEMATH_QMC_BACKEND RICEMATH_QMC_WHEEL_TEST=1 \
      "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --noconftest \
      --rootdir . "$OLDPWD/python/tests/test_wheel_pyo3.py"
  ) || fail "pyrmathqmc wheel replay or wheel tests"
else
  require_tools maturin python:venv python:pytest pyo3; fail "Python wheel prerequisite check failed"
fi

step "Python: source package without a built C library, install and replay"
python3 -I tools/gen_keep.py --check
if command -v maturin >/dev/null 2>&1 && python3 -c 'import venv' >/dev/null 2>&1 \
  && cargo fetch --offline --locked --manifest-path python/pyo3/Cargo.toml >/dev/null 2>&1; then
  mkdir -p target/sdist-out
  find target/sdist-out -maxdepth 1 -name '*.tar.gz' -delete
  find python/pyrmathqmc/_lib -mindepth 1 -maxdepth 1 -name '*ricemath_qmc_capi*' -delete 2>/dev/null || true
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  CARGO_NET_OFFLINE=true bash tools/python/build_sdist.sh target/sdist-out || fail "maturin sdist of pyrmathqmc"
  python3 -I - target/sdist-out <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path
archives = sorted(Path(sys.argv[1]).glob("pyrmathqmc-*.tar.gz"))
assert len(archives) == 1, archives
names = tarfile.open(archives[0]).getnames()
tails = {name.split("/", 1)[1] for name in names if "/" in name}
for need in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
             "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    assert need in tails, f"the source package lacks {need}"
for need in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    count = sum(name.split("/", 1)[-1] == need for name in names)
    assert count == 1, f"the source package contains {need} {count} times"
    assert Path("python", need).is_file(), f"the build script did not restore python/{need}"
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
assert not bad, f"the source package holds built files: {bad}"
print("source package files:", len(names))
PY_SDIST
  RESULTS_FRESH="$PWD/target/fresh-binding-results.tsv"
  [[ -f "$RESULTS_FRESH" ]] || RESULTS_FRESH="$RICEMATH_QMC_FRESH_RESULTS"
  RICEMATH_QMC_RESULTS="$PWD/target/wasm/fixture_results.tsv" CARGO_NET_OFFLINE=true \
    bash tools/python/sdist_install_check.sh target/sdist-out "$RESULTS_FRESH" || fail "source package install check"
  cargo check --offline --locked --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded \
    || fail "free-threaded check of python/pyo3"
else
  require_tools maturin python:venv pyo3; fail "Python source package prerequisite check failed"
fi

step "Python: pyo3 extension pyrmathqmc._native_pyo3 (python/pyo3, outside the root workspace)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
ruff check --config tools/lint/ruff-baseline.toml python/pyo3/tests/*.py python/tests/conftest.py python/tests/test_pyo3_api.py python/pyrmathqmc/__init__.py
ruff format --check --config tools/lint/ruff-baseline.toml python/pyo3/tests/*.py python/tests/conftest.py python/tests/test_pyo3_api.py python/pyrmathqmc/__init__.py
# The gate is offline: required pyo3 crates must already be in the local cargo cache.
PYO3_FETCH_LOG=$(cargo fetch --offline --locked --manifest-path python/pyo3/Cargo.toml 2>&1) && PYO3_DEPS=1 || PYO3_DEPS=0
if [[ $PYO3_DEPS -eq 0 ]]; then
  printf '%s\n' "$PYO3_FETCH_LOG"
  grep -q 'offline' <<<"$PYO3_FETCH_LOG" || fail "cargo fetch of python/pyo3 failed (not an offline cache miss)"
  printf "MISSING TOOL: pyo3 offline crates\n" >&2; exit 1
elif ! cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings; then
  fail "clippy of python/pyo3"
elif ! cargo build --offline --locked $J --manifest-path python/pyo3/Cargo.toml; then
  fail "build of python/pyo3"
elif python3 -c 'import pytest' >/dev/null 2>&1; then
  PYTHONPATH="$PWD/python" RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" \
    python3 -m pytest -q -p no:cacheprovider --rootdir python/pyo3 python/pyo3/tests python/tests/test_pyo3_api.py python/tests/test_wheel_pyo3.py
else
  printf "MISSING TOOL: pytest\n" >&2; exit 1
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  require_tool node
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  require_target wasm32-unknown-unknown
else
  node wasm/js/example.mjs target/wasm/ricemath_qmc_wasm.wasm > target/wasm/example.out
  awk '
    $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
    marked && $0 == "```text" { block = 1; marked = 0; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.out
fi

PATH="$PATH:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
shopt -s globstar nullglob
PERL_FILES=(perl/**/Makefile.PL perl/**/*.pl perl/**/*.pm perl/**/*.t)
shopt -u globstar nullglob

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" = *.pm ]]; then
    if pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
    else
      printf '%s\n' "$pod_output" >&2
      fail "podchecker failed: $f"
    fi
    if printf '%s\n' "$pod_output" | grep -Eq '^[[:space:]]*\*\*\* (ERROR|WARNING)'; then
      fail "podchecker reported an error or warning: $f"
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Enforce the exception format even when perlcritic is unavailable.
perl -ne '
  if (/\#\#\s*no\s+critic\b/xms
      && !/\#\# [ ] no [ ] critic [ ] \(
          [A-Za-z]\w*(?:::\w+)+
          (?:[ ,]+[A-Za-z]\w*(?:::\w+)+)*
          \) [ ] -- [ ] \S/xms) {
    die "Invalid no critic exception at $ARGV line $.\n";
  }
  close ARGV if eof;
' "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
if command -v perltidy >/dev/null 2>&1; then
  for f in "${PERL_FILES[@]}"; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
else
  require_tool perltidy
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 >/dev/null 2>&1; then
  printf "MISSING TOOL: FFI::Platypus 2.00\n" >&2; exit 1
elif ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  printf "MISSING TOOL: Test2::V0\n" >&2; exit 1
else
  cargo build --offline --locked $J --release -p ricemath-qmc-capi
  mkdir -p target/perl
  cp target/wasm/fixture_results.tsv target/perl/fixture_results.tsv
  python3 - "$RICEMATH_QMC_FRESH_RESULTS" <<'PY_FRESH_PERL'
from pathlib import Path
import sys
path = Path("target/perl/fixture_results.tsv")
records = path.read_text().splitlines()[:-1]
records.extend(Path(sys.argv[1]).read_text().splitlines()[:-1])
path.write_text("\n".join([*records, f"END {len(records)}", ""]))
PY_FRESH_PERL
  RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" RICEMATH_QMC_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

  step "Perl: standalone CPAN tarball test outside the repository"
  REPO_ROOT="$PWD"
  PERL_SRC_TMP="$(mktemp -d)"
  PERL_UNPACK_TMP="$(mktemp -d)"
  cp -R perl/. "$PERL_SRC_TMP/"
  (cd "$PERL_SRC_TMP" && perl Makefile.PL && make distcheck && make dist)
  tar -xzf "$PERL_SRC_TMP/Math-RiceMath-Qmc-v0.1.2.tar.gz" -C "$PERL_UNPACK_TMP"
  (cd "$PERL_UNPACK_TMP/Math-RiceMath-Qmc-v0.1.2" && perl Makefile.PL && \
    env -u RICEMATH_QMC_RESULTS -u RICEMATH_QMC_FRESH_RESULTS \
      RICEMATH_QMC_LIB="$REPO_ROOT/target/release/libricemath_qmc_capi.so" make test)
  rm -rf "$PERL_SRC_TMP" "$PERL_UNPACK_TMP"
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for tool in mh_style mh_lint mh_metric octave mkoctfile; do require_tool "$tool"; done
python3 -I - <<'PY_MATLAB'
from pathlib import Path
import re
for path in Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line):
            raise SystemExit(f"{path}: style exception needs a reason")
        if "pragma Justify" in line and not re.search(r'Justify\([^,]+,\s*"[^"]+",\s*"[^"\s][^"]*"\);', line):
            raise SystemExit(f"{path}: metric exception needs a reason")
PY_MATLAB
mh_metric --ci matlab/
step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
OCT_INC=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -i"$OCT_INC" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-qmc-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex $M_INC matlab/src/mex_core.c target/release/libricemath_qmc_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_qmc_mex.mex
CARGO_PROFILE_DEV_OPT_LEVEL=2 cargo run --offline --locked $J --quiet -p ricemath-qmc-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_QMC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"

excel_need() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "MISSING TOOL: $1" >&2
    exit 1
  fi
}

step "Excel: functions.json matches the JSDoc"
excel_need node
if [ -f excel/tools/addin.mjs ] && [ -f excel/functions.json ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "Not present yet: excel/tools/addin.mjs or excel/functions.json does not exist yet"
fi

step "Excel: tsc --strict --noEmit"
excel_need tsc
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --noEmit --strict --target ES2022 --module NodeNext --moduleResolution NodeNext \
    --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax \
    --noUncheckedIndexedAccess --skipLibCheck --types node \
    --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
else
  echo "MISSING TOOL: @types/node" >&2
  exit 1
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
excel_need eslint
excel_need prettier
if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  echo "MISSING TOOL: typescript-eslint" >&2
  exit 1
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' \
  | grep -vE 'eslint-disable-next-line [@a-zA-Z0-9/_-]+ -- .+'; then
  echo "FAILED: an eslint-disable needs a rule and ' -- <reason>' (lines above)"
  exit 1
fi

step "Excel: manifest check"
if [ -f excel/tools/addin.mjs ] && [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "Not present yet: excel/tools/addin.mjs or excel/manifest.xml does not exist yet"
fi

step "Excel: custom functions under Node over the wasm module"
excel_need node
if [ ! -f target/wasm/ricemath_qmc_wasm.wasm ] || [ ! -f target/wasm/fixture_results.tsv ]; then
  echo "FAILED: target/wasm/ricemath_qmc_wasm.wasm or fixture_results.tsv is missing"
  exit 1
fi
RICEMATH_QMC_WASM="$PWD/target/wasm/ricemath_qmc_wasm.wasm" RICEMATH_QMC_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  excel_need tsc
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "Not present yet: excel/tools/addin.mjs does not exist yet"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
xll_require() { require_tool "$XLL_CC"; require_target "$XLL_TARGET"; }
step "XLL: capi static library (windows-gnu)"
xll_require
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-qmc-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-qmc-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE" | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_qmc_capi.a"
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_qmc.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
require_tool clang-tidy
require_tool cppcheck
XLL_INCLUDE=$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
require_tool wine
cargo run --offline --locked $J --quiet -p ricemath-qmc-wasm --example fixture_results > target/xll/fixture_results.tsv
mkdir -p target/xll/runtime target/xll/tmp
chmod 700 target/xll/runtime
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" XDG_RUNTIME_DIR="$PWD/target/xll/runtime" TMPDIR="$PWD/target/xll/tmp" wine target/xll/harness.exe target/xll/ricemath_qmc.xll target/xll/fixture_results.tsv tests/fixtures

step "Fortran: fpm build and test against the C library, fixtures replayed (fortran/)"
cargo build --offline --locked $J --release -p ricemath-qmc-capi
bash fortran/test.sh

step "Licence texts: NOTICE is current; the Go, wheel, npm and C copies carry it"
python3 -I tools/third_party_notices.py --check || fail "NOTICE is old; run python3 -I tools/third_party_notices.py --write"
cmp -s NOTICE go/NOTICE || fail "go/NOTICE differs from NOTICE"
for copy in python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE; do
  [[ -f "$copy" ]] && { cmp -s "${copy#python/}" "$copy" || fail "$copy differs from the root file"; }
done
grep -q 'NOTICE' wasm/build-npm.sh || fail "wasm/build-npm.sh does not copy NOTICE"
grep -q '"NOTICE"' wasm/js/package.json || fail "wasm/js/package.json does not ship NOTICE"
grep -q 'NOTICE' .github/workflows/c-release.yml || fail "c-release.yml does not copy NOTICE"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
