"""Gate check of spec/*.yaml, standard library only: python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file (or `all`). Each `pub fn` of a function module is in the `functions`
list of exactly one spec of that module. A spec has status `implemented` exactly when all its
functions exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = ["hash", "radical", "halton", "permuted", "lattice", "owen", "sobol", "owen_sobol",
           "batch", "discrepancy", "discrepancy_periodic"]
KEYS = ["name", "module", "status", "row", "functions", "signatures", "summary", "fixture",
        "formula", "range_note", "citations", "validation", "types"]
READ = {"direct", "via", "none"}


def keys_of(fixture_file: str) -> set[str] | None:
    """Return the row keys of a fixture file, or None when the file is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        return None
    lines = path.read_text(encoding="utf-8").splitlines()
    return {line.split("\t", 1)[0] for line in lines if not line.startswith("#")}


def module_functions(errors: list[str]) -> dict[str, str]:
    """Return the map of each `pub fn` name to its module; add module errors."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns: dict[str, str] = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        text = path.read_text(encoding="utf-8")
        for name in re.findall(r"^pub fn (\w+)", text, re.MULTILINE):
            fns[name] = mod
    return fns


def check_functions(where: object, top: dict[str, str], text: str,
                    owner: dict[str, object]) -> list[str]:
    """Check the functions list of a spec and record the owner of each function."""
    errors = []
    if top["module"] not in MODULES:
        errors.append(f"{where}: module {top['module']} is not a function module")
    listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = where
        if f"pub fn {f}<" not in text and f"pub fn {f}(" not in text:
            errors.append(f"{where}: signatures do not name pub fn {f}")
    return errors


def check_fixture(where: object, top: dict[str, str]) -> list[str]:
    """Check the fixture line of a spec."""
    parts = top["fixture"].split()
    if len(parts) != 2:
        return [f"{where}: fixture must be '<file> <key>'"]
    ks = keys_of(parts[0])
    if ks is None:
        return [f"{where}: fixture file {parts[0]} missing"]
    if parts[1] != "all" and parts[1] not in ks:
        return [f"{where}: fixture key {parts[1]} has no rows in {parts[0]}"]
    return []


def check_citations(where: object, text: str) -> list[str]:
    """Check the read and via values of the citations and the validation routes."""
    errors = []
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    n_via_read = len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE))
    n_via_line = len(re.findall(r"^\s+via:", text, re.MULTILINE))
    if n_via_read != n_via_line:
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return errors


def check_status(where: object, top: dict[str, str], text: str, fns: dict[str, str]) -> list[str]:
    """Check that the status of a spec agrees with the functions in its module."""
    mod, status = top["module"], top["status"]
    listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    exist = [fns.get(f) == mod for f in listed]
    if status not in ("planned", "implemented"):
        return [f"{where}: status must be planned or implemented"]
    if any(exist) and not all(exist):
        return [f"{where}: only some of {listed} exist in src/{mod}.rs"]
    if all(exist) != (status == "implemented"):
        return [f"{where}: status {status}, but the functions in src/{mod}.rs exist: {all(exist)}"]
    if status == "implemented":
        return [f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()]
    return []


def check_spec(spec: pathlib.Path, fns: dict[str, str], owner: dict[str, object]) -> list[str]:
    """Check one spec file and return its error messages."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [k for k in KEYS if k not in top]
    if missing:
        return [f"{where}: missing keys {missing}"]
    errors = []
    if spec.stem != top["name"]:
        errors.append(f"{where}: file name differs from name {top['name']}")
    errors += check_functions(where, top, text, owner)
    errors += check_fixture(where, top)
    errors += check_citations(where, text)
    errors += check_status(where, top, text, fns)
    return errors


def main() -> None:
    """Run the checks, print the errors and exit 1 when there is one."""
    errors: list[str] = []
    fns = module_functions(errors)
    owner: dict[str, object] = {}
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        errors += check_spec(spec, fns, owner)
    errors += [f"src/{mod}.rs: pub fn {n} is in no spec"
               for n, mod in fns.items() if n not in owner]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_specs: {len(specs)} specs, {len(owner)} functions, {len(fns)} implemented, "
          "all consistent")


if __name__ == "__main__":
    main()
