"""Enforce lint standard v1 and its explicit exception baselines."""

import argparse
import collections
import json
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

CONFIGS = {
    ".cargo/config.toml": '[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n',
    "tools/lint/clippy.toml": "cognitive-complexity-threshold = 20\ntoo-many-lines-threshold = 80\ntoo-many-arguments-threshold = 8\nallow-unwrap-in-tests = true\nallow-expect-in-tests = true\nallow-panic-in-tests = true\nallow-indexing-slicing-in-tests = true\nallow-print-in-tests = true\n",
    "tools/lint/ruff.toml": 'line-length = 100\n\n[lint]\nselect = ["ALL"]\nignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]\n',
    "tools/lint/clang-tidy.yaml": "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\nWarningsAsErrors: '*'\nHeaderFilterRegex: 'capi/'\nCheckOptions:\n  readability-function-cognitive-complexity.Threshold: 20\n  readability-function-size.LineThreshold: 80\n",
    "tools/lint/tsconfig.lint.json": '{\n  "compilerOptions": {\n    "strict": true,\n    "allowJs": true,\n    "checkJs": true,\n    "noEmit": true,\n    "noUnusedLocals": true,\n    "noUnusedParameters": true,\n    "noImplicitReturns": true,\n    "noFallthroughCasesInSwitch": true,\n    "exactOptionalPropertyTypes": true,\n    "noImplicitOverride": true,\n    "target": "es2022",\n    "lib": [\n      "es2022",\n      "dom"\n    ],\n    "module": "nodenext",\n    "moduleResolution": "nodenext",\n    "types": []\n  },\n  "include": [\n    "../../wasm/js/*.js",\n    "../../wasm/js/*.d.ts"\n  ]\n}\n',
}
TABLES = '[workspace.lints.rust]\nrust_2018_idioms = { level = "deny", priority = -1 }\nmissing_docs = "deny"\nmissing_debug_implementations = "deny"\nunreachable_pub = "deny"\ntrivial_casts = "deny"\ntrivial_numeric_casts = "deny"\nunused_qualifications = "deny"\nunsafe_op_in_unsafe_fn = "deny"\n\n[workspace.lints.clippy]\nall = { level = "deny", priority = -1 }\npedantic = { level = "deny", priority = -1 }\nmany_single_char_names = "allow"\nallow_attributes = "deny"\nallow_attributes_without_reason = "deny"\ncognitive_complexity = "deny"\ndbg_macro = "deny"\nexpect_used = "deny"\nfloat_cmp_const = "deny"\nindexing_slicing = "deny"\nlossy_float_literal = "deny"\nmultiple_unsafe_ops_per_block = "deny"\npanic = "deny"\nprint_stderr = "deny"\nprint_stdout = "deny"\nstd_instead_of_core = "deny"\ntodo = "deny"\nundocumented_unsafe_blocks = "deny"\nunimplemented = "deny"\nunreachable = "deny"\nunwrap_used = "deny"\n'


ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules"}


def files(root):
    """Walk source files without build output or vendor directories."""
    for directory, folders, names in os.walk(root):
        folders[:] = sorted(folder for folder in folders if folder not in SKIP)
        for name in sorted(names):
            yield Path(directory, name)


def significant(text):
    """Ignore blank lines and standalone configuration comments."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def rust_attributes(text):
    """Extract complete attributes, ignoring comments and ordinary string literals."""
    token = re.compile(r'//[^\n]*|/\*.*?\*/|r(\#*)".*?"\1|"(?:\\.|[^"\\])*"|#\s*!?\s*\[', re.DOTALL)
    position = 0
    while match := token.search(text, position):
        position = match.end()
        if not match.group().startswith("#"):
            continue
        depth = 1
        start = position
        while position < len(text) and depth:
            if text[position] == '"':
                string = re.match(r'"(?:\\.|[^"\\])*"', text[position:], re.DOTALL)
                if string:
                    position += string.end()
                    continue
            depth += (text[position] == "[") - (text[position] == "]")
            position += 1
        yield text[start : position - 1]


def ruff_pairs(root):
    """Collect unsuppressed Python diagnostics, using only the standard config."""
    paths = [
        str(path.relative_to(root))
        for path in files(root)
        if path.suffix == ".py" and path.relative_to(root).parts[0] in {"tools", "tests"}
    ]
    result = subprocess.run(
        ["ruff", "check", "--config", "tools/lint/ruff.toml", "--output-format", "json", *paths],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in {0, 1}:
        raise ValueError(f"ruff failed: {result.stderr.strip()}")
    return {
        (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
        for item in json.loads(result.stdout)
    }


def check(root):
    """Return every violation of the lint standard for a repository copy."""
    faults = []

    def fault(path, message):
        faults.append(f"check_lints: {path}: {message}")

    def read(path):
        return (root / path).read_text(encoding="utf-8")

    def toml(path):
        return tomllib.loads(read(path))

    try:
        cargo = toml("Cargo.toml")
        expected = tomllib.loads(TABLES)["workspace"]["lints"]
        if cargo.get("workspace", {}).get("lints") != expected:
            fault("Cargo.toml", "workspace lint tables differ from standard v1")
        sections = re.findall(
            r"(?ms)^\[workspace\.lints\.(?:rust|clippy)\]\n.*?(?=^\[|\Z)", read("Cargo.toml")
        )
        if significant("\n".join(sections)) != significant(TABLES):
            fault("Cargo.toml", "workspace lint table text or order differs")
        for path in files(root):
            if path.name == "Cargo.toml":
                name = path.relative_to(root).as_posix()
                if toml(name).get("lints") != {"workspace": True}:
                    fault(name, "expected only [lints] workspace = true")
        if not re.search(r"^#!\[forbid\(unsafe_code\)\]$", read("src/lib.rs"), re.MULTILINE):
            fault("src/lib.rs", "missing forbid(unsafe_code)")
        for name, expected_text in CONFIGS.items():
            actual = read(name)
            equal = (
                json.loads(actual) == json.loads(expected_text)
                if name.endswith(".json")
                else significant(actual) == significant(expected_text)
            )
            if not equal:
                fault(name, "configuration differs from standard v1")

        counts = collections.Counter()
        for path in files(root):
            name = path.relative_to(root).as_posix()
            if path.suffix not in {".rs", ".py", ".c", ".h", ".cpp", ".hpp", ".js", ".mjs", ".go"}:
                continue
            text = path.read_text(encoding="utf-8")
            if path.suffix == ".rs":
                for attribute in rust_attributes(text):
                    if re.search(r"\ballow\s*\(", attribute):
                        fault(name, "allow attribute is forbidden")
                    for match in re.finditer(r"\bexpect\s*\((.*?)\)", attribute, re.DOTALL):
                        body = match.group(1)
                        if not re.search(r'\breason\s*=\s*"', body):
                            fault(name, "expect attribute needs a reason string")
                        lints = re.split(r"\breason\s*=", body)[0]
                        counts[name] += len([lint for lint in lints.split(",") if lint.strip()])
            if path.suffix == ".py" and re.search(r"#\s*noqa\b", text, re.IGNORECASE):
                fault(name, "noqa comment is forbidden")
            # Suppression markers are comments in C, C++, Go and JavaScript sources.
            if path.suffix in {".rs", ".c", ".h", ".cpp", ".hpp", ".js", ".mjs", ".go"}:
                comments = re.findall(r"//[^\n]*|/\*.*?\*/", text, re.DOTALL)
                counts[name] += sum(
                    len(
                        re.findall(
                            r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", comment
                        )
                    )
                    for comment in comments
                )
        counts = {name: count for name, count in counts.items() if count}
        baseline = {}
        for line in significant(read("tools/lint/baseline.txt")):
            name, count = line.split()
            if name in baseline or int(count) <= 0:
                fault("tools/lint/baseline.txt", "duplicate or nonpositive entry")
            baseline[name] = int(count)
        for name in sorted(counts.keys() | baseline.keys()):
            if counts.get(name, 0) != baseline.get(name, 0):
                fault(
                    name,
                    f"exception count {counts.get(name, 0)} differs from baseline {baseline.get(name, 0)}",
                )
        python_baseline = toml("tools/lint/ruff-baseline.toml")
        if (
            set(python_baseline) != {"extend", "lint"}
            or python_baseline.get("extend") != "ruff.toml"
            or set(python_baseline.get("lint", {})) != {"extend-per-file-ignores"}
        ):
            fault("tools/lint/ruff-baseline.toml", "unexpected baseline keys")
        pairs = {
            (name, code)
            for name, codes in python_baseline.get("lint", {})
            .get("extend-per-file-ignores", {})
            .items()
            for code in codes
        }
        if shutil.which("ruff") and pairs != ruff_pairs(root):
            fault("tools/lint/ruff-baseline.toml", "Python (file, code) pairs differ from ruff")
    except (OSError, ValueError, KeyError, TypeError) as error:
        fault("configuration", str(error))
    return faults


def self_test():
    """Given a valid copy, reject each specified regression independently."""
    with tempfile.TemporaryDirectory(prefix="qmc-lint-") as directory:
        root = Path(directory) / "repo"
        shutil.copytree(
            ROOT, root, ignore=shutil.ignore_patterns(*SKIP, "__pycache__", ".ruff_cache")
        )
        faults = check(root)
        if faults:
            return faults
        mutations = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lint_probe.rs",
                lambda text: (
                    text + '#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        mutations.extend(
            [
                ("src/lint_probe.rs", lambda text: text + "#[cfg_attr(test, allow(dead_code))]\n"),
                ("src/lint_probe.rs", lambda text: text + "#[expect(dead_code)]\n"),
                (
                    "src/lint_probe.rs",
                    lambda text: text + '#[expect(dead_code, unused_imports, reason = "x")]\n',
                ),
                ("src/lib.rs", lambda text: text.replace("#![forbid(unsafe_code)]", "")),
                (
                    "tools/lint/clippy.toml",
                    lambda text: text.replace("threshold = 20", "threshold = 21"),
                ),
                ("tools/lint/baseline.txt", lambda text: text + "src/missing.rs 1\n"),
                ("tools/lint/ruff-baseline.toml", lambda text: "unexpected = true\n" + text),
            ]
        )
        for name, mutate in mutations:
            path = root / name
            existed = path.exists()
            original = path.read_text() if existed else ""
            path.write_text(mutate(original))
            rejected = check(root)
            if existed:
                path.write_text(original)
            else:
                path.unlink()
            if not rejected:
                return [f"check_lints: {name}: self-test mutation was accepted"]
    return []


def main():
    """Check the current tree or exercise the mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    faults = self_test() if args.self_test else check(ROOT)
    if faults:
        print("\n".join(faults))
        return 1
    total = sum(
        int(line.split()[1]) for line in significant((ROOT / "tools/lint/baseline.txt").read_text())
    )
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
