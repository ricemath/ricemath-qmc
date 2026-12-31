"""Check number-form lists and generated forms against public functions.

Usage: python3 -I tools/gen_number_forms.py --check [--complete]
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = (
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
)
HEAD = "\t".join(COLUMNS) + "\n"
FORM = re.compile(r"_(u|propagate|budget|f32|ratio)$")
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)(<(?:[^(]|\([^()]*\))*?>)?\(", re.MULTILINE)


def functions(module: str) -> set[str]:
    """Find declared public functions in module, excluding generated forms."""
    path = ROOT / f"src/{module}.rs"
    if not path.is_file():
        return set()
    text = re.sub(r"//[^\n]*", "", path.read_text(encoding="utf-8").split("#[cfg(test)]")[0])
    found = {m[1] for m in FUNCTION.finditer(text)}
    plain = {name for name in found if not FORM.search(name)}
    return plain


def modules() -> list[str]:
    """List source modules with public functions."""
    return [
        p.relative_to(ROOT / "src").with_suffix("").as_posix()
        for p in sorted((ROOT / "src").rglob("*.rs"))
        if p.parent.name != "generated"
        and p.stem not in {"lib", "number"}
        and functions(p.relative_to(ROOT / "src").with_suffix("").as_posix())
    ]


def check(complete: bool) -> None:
    """Validate available number-form lists and optional joined list."""
    listed = (
        sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
        if LISTS.exists()
        else []
    )
    missing = [m for m in modules() if m not in listed]
    faults = [f"{m}: no docs/number-forms/{m}.tsv" for m in missing] if complete else []
    for module in listed:
        path = LISTS / f"{module}.tsv"
        lines = path.read_text(encoding="utf-8").splitlines()
        if not lines or lines[0] != HEAD.rstrip("\n"):
            faults.append(f"{path.relative_to(ROOT)}: wrong header")
            continue
        rows = [line.split("\t") for line in lines[1:] if line and not line.startswith("#")]
        if any(len(row) != len(COLUMNS) for row in rows):
            faults.append(f"{path.relative_to(ROOT)}: wrong column count")
            continue
        names = {row[0] for row in rows}
        if names != functions(module):
            faults.append(f"{path.relative_to(ROOT)}: function names do not match source")
        if any("?" in row for row in rows):
            faults.append(f"{path.relative_to(ROOT)}: replace each `?`")
    if JOINED.exists():
        lines = JOINED.read_text(encoding="utf-8").splitlines()
        if lines and lines[0] != "module\t" + HEAD.rstrip("\n"):
            faults.append("docs/number-forms.tsv: wrong header")
    if faults:
        sys.exit("\n".join(faults))
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run requested check."""
    args = sys.argv[1:]
    if args and set(args) <= {"--check", "--complete"} and "--check" in args:
        check("--complete" in args)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
