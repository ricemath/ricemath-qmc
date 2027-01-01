"""Write capi/src/number_forms.rs: the `_ratio` and `_i64` exports of the C library.

usage, always with `python3 -I tools/gen_capi_forms.py [--check]`.
It reads docs/number-forms.tsv (a function with `-` in the `ratio` column has no such export here)
and the signatures of the Rust forms in src/generated/. Each export is written as full text.
"""

from __future__ import annotations

import argparse
import ast
import re
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "capi/src/number_forms.rs"
SIGNATURE = re.compile(r"pub fn (\w+)_ratio\(\s*(.*?)\s*\) -> Result<f64, Error> \{", re.DOTALL)
SUFFIX = re.compile(r"_(?:f|i|u)(?:32|64)\b")
SAFE = "all nulls were checked; the caller guarantees aligned storage of the stated length."


def functions() -> list[tuple[str, str]]:
    """Give the (module, function) pairs that have a ratio form in the list."""
    rows = [line.split("\t") for line in (ROOT / "docs/number-forms.tsv").read_text().splitlines()]
    column = rows[0].index("ratio")
    return [(row[0], row[1]) for row in rows[1:] if row[column] != "-"]


def example(text: str) -> list:
    """Give the arguments of an example of the list as Python values."""
    text = SUFFIX.sub("", re.sub(r"&(?:mut )?", "", text))
    return list(ast.literal_eval("(" + text + ",)"))


def parameters(module: str, name: str) -> list[tuple[str, str]]:
    """Give the (name, kind) pairs of a generated Rust `_ratio` form."""
    source = (ROOT / f"src/generated/{module}.rs").read_text()
    for found, args in SIGNATURE.findall(source):
        if found == name:
            pairs = [part.strip().split(": ", 1) for part in args.split(",\n") if part.strip()]
            return [(p[0], p[1].strip().rstrip(",")) for p in pairs]
    msg = f"{name}_ratio is not in src/generated/{module}.rs"
    raise SystemExit(msg)


def ratio(value: object, *, whole: bool) -> tuple[int, int]:
    """One example number as a pair; `whole` rounds it to an integer."""
    fraction = Fraction(str(value))
    if whole:
        return round(fraction), 1
    return fraction.numerator, fraction.denominator


def read_slice(name: str, *, mutable: bool) -> str:
    """Give the lines that make a Rust slice from a pointer and a length."""
    make = "from_raw_parts_mut" if mutable else "from_raw_parts"
    return f"// SAFETY: {SAFE}\nlet {name} = unsafe {{ core::slice::{make}({name}, {name}_len) }};"


def export(module: str, name: str, form: str, params: list[tuple[str, str]]) -> str:
    """Give the full text of one C export."""
    elem = "RmRatio" if form == "ratio" else "i64"
    args, checks, prep, call, slices = [], [], [], [], []
    for pname, kind in params:
        if kind in {"usize", "u64"}:
            args.append(f"{pname}: {kind}")
            call.append(pname)
        elif kind.startswith("&[impl ExactNumber]"):
            args += [f"{pname}: *const {elem}", f"{pname}_len: usize"]
            slices.append(pname)
            checks.append(pname)
            call.append(f"{pname}_f64")
        elif kind == "&[u64]":
            args += [f"{pname}: *const u64", f"{pname}_len: usize"]
            checks.append(pname)
            prep.append(read_slice(pname, mutable=False))
            call.append(pname)
        elif kind == "&mut [f64]":
            args += [f"{pname}: *mut f64", f"{pname}_len: usize"]
            checks.append(pname)
            prep.append(read_slice(pname, mutable=True))
        else:
            msg = f"{name}: a parameter of type {kind} has no C form"
            raise SystemExit(msg)
    args.append("out: *mut f64")
    checks.append("out")
    names = [a.split(":")[0] for a in args]
    convert = "ratio_to_f64" if form == "ratio" else "ExactNumber::to_f64"
    for i, pname in enumerate(slices):
        last = i == len(slices) - 1
        rest = "_work" if last else "work"
        quoted = f'"{pname}"'
        widened = f"widen({pname}, work, {quoted}, inputs, {convert})"
        prep.append(f"let ({pname}_f64, {rest}) = {widened}?;")
    null = ", ".join(f'("{c}", {c}.is_null())' for c in checks)
    slice_lines = "\n        ".join(read_slice(p, mutable=False) for p in slices)
    # Order: read slices, then the others, then the conversions (which need `work`).
    plain = ", ".join(call)
    first = [line for line in prep if not line.startswith("let (")]
    later = [line for line in prep if line.startswith("let (")]
    lines = "\n        ".join([slice_lines, *first, *later])
    signature = ", ".join(args) + ", detail: *mut RmQmcErrorDetail"
    quoted_names = ", ".join(f'"{n}"' for n in names)
    module_call = f"ricemath_qmc::{module}::{name}"
    what = "exact ratios" if form == "ratio" else "`int64_t` numbers"
    return f"""/// Call core `{name}` with {what}; the result is rounded to `double`.
/// Each number is rounded one time to `f64` in the caller-owned `work` buffer, which needs a place
/// for each number of the lists. A denominator 0 or an integer that `f64` cannot hold is an error.
/// # Safety
/// Every pointer is null or aligned storage for its stated element count, also at length zero.
/// Inputs are readable; `work` and `out` are exclusive and writable. `detail` is null or aligned
/// exclusive writable storage for one struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_qmc_{name}_{form}({signature}) -> i32 {{
    let inputs = &[{quoted_names}];
    let result = (|| {{
        for (name, null) in [{null}] {{
            if null {{
                let at = inputs.iter().position(|n| *n == name).unwrap_or_default();
                return Err(null_fault(at, inputs));
            }}
        }}
        {lines}
        run(out, {len(names) - 1}, inputs, || {module_call}({plain}))
    }})();
    finish(result, detail)
}}
"""


def literals(pairs: list[tuple[int, int]], *, whole: bool) -> tuple[str, str]:
    """Give a C array literal of the numbers and the `f64` slice of the plain function."""
    if whole:
        lit = ", ".join(str(n) for n, _ in pairs)
        return f"[{lit}]", "&[" + ", ".join(f"{n}.0_f64" for n, _ in pairs) + "]"
    lit = ", ".join(f"RmRatio {{ num: {n}, den: {d} }}" for n, d in pairs)
    return f"[{lit}]", "&[" + ", ".join(f"{n}.0_f64 / {d}.0" for n, d in pairs) + "]"


def tests(module: str, name: str, form: str, params: list[tuple[str, str]], values: list) -> str:
    """One unit test of an export: the example, a denominator 0 and 2^53 + 1."""
    whole = form == "i64"
    shown, plain = [], []
    todo = [p for p in params if p[0] != "work"]
    first = None
    for (pname, kind), value in zip(todo, values, strict=True):
        if kind.startswith("&[impl"):
            first = first or (pname, len(value))
            lit, as_plain = literals([ratio(v, whole=whole) for v in value], whole=whole)
            plain.append(as_plain)
            shown.append((pname, lit, "slice"))
        elif kind == "&[u64]":
            lit = "[" + ", ".join(str(v) for v in value) + "]"
            shown.append((pname, lit, "u64s"))
            plain.append("&" + lit)
        else:
            shown.append((pname, str(value), "scalar"))
            plain.append(str(value))
    if first is None:
        raise SystemExit("no array parameter in " + name)
    decl, args = [], []
    for pname, lit, kind in shown:
        if kind == "scalar":
            args.append(lit)
        else:
            mut = "mut " if pname == first[0] else ""
            decl.append(f"let {mut}{pname} = {lit};")
            args += [f"{pname}.as_ptr()", f"{pname}.len()"]
    args += ["work.as_mut_ptr()", "work.len()", "&raw mut out", "core::ptr::null_mut()"]
    # The arguments of the C call follow the order of the Rust form, with the work buffer last.
    order = []
    cursor = 0
    for pname, kind in params:
        if pname == "work":
            continue
        if kind in {"usize", "u64"}:
            order.append(args[cursor])
            cursor += 1
        else:
            order += args[cursor:cursor + 2]
            cursor += 2
    call = ", ".join([*order, *args[-4:]])
    bad = first[0]
    bad_literals = (
        [
            "RmRatio { num: 1, den: 0 }",
            "RmRatio { num: 9_007_199_254_740_993, den: 1 }",
            "RmRatio { num: -9_007_199_254_740_993, den: -1 }",
            "RmRatio { num: 27_021_597_764_222_979, den: 3 }",
        ]
        if form == "ratio" else ["9_007_199_254_740_993_i64", "-9_007_199_254_740_993_i64"]
    )
    bad_cases = ", ".join(bad_literals)
    fn = f"rm_qmc_{name}_{form}"
    return f"""
    #[test]
    fn {name}_{form}() {{
        let mut work = [0.0_f64; 64];
        let mut out = 0.0_f64;
        {chr(10).join("        " + d for d in decl).lstrip()}
        // SAFETY: the pointers come from live arrays of the stated length.
        let code = unsafe {{ {fn}({call}) }};
        let want = ricemath_qmc::{module}::{name}({", ".join(plain)});
        match want {{
            Ok(v) => {{
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), v.to_bits());
            }}
            Err(_) => assert_ne!(code, 0),
        }}
        for invalid in [{bad_cases}] {{
            {bad}[0] = invalid;
            out = -1.0;
            // SAFETY: the pointers come from live arrays of the stated length.
            let code = unsafe {{ {fn}({call}) }};
            assert_eq!(code & 255, RM_QMC_INVALID_INPUT);
            assert_eq!(out.to_bits(), (-1.0_f64).to_bits());
        }}
    }}
"""


def generate() -> str:
    """Give the text of the generated file."""
    exports, cases = [], []
    for module, name in functions():
        params = parameters(module, name)
        row = next(r for r in (ROOT / "docs/number-forms.tsv").read_text().splitlines()
                   if r.split("\t")[:2] == [module, name]).split("\t")
        values = example(row[8])
        for form in ("ratio", "i64"):
            exports.append(export(module, name, form, params))
            cases.append(tests(module, name, form, params, values))
    head = ("// @generated by tools/gen_capi_forms.py. Do not edit. Change docs/number-forms.tsv.\n"
            "//! The `_ratio` and `_i64` exports: exact numbers in, a rounded `double` out.\n"
            "use super::{RmQmcErrorDetail, RmRatio, finish, null_fault, "
            "ratio_to_f64, run, widen};\n"
            "use ricemath_qmc::ExactNumber;\n\n")
    test = ("\n#[cfg(test)]\nmod tests {\n    use super::*;\n    use crate::RM_QMC_INVALID_INPUT;\n"
            + "".join(cases) + "}\n")
    text = head + "\n".join(exports) + test
    done = subprocess.run(
        ["/usr/bin/env", "rustfmt", "--edition", "2024", "--emit", "stdout"],
        input=text, capture_output=True, text=True, check=True, cwd=ROOT)
    return done.stdout


def main() -> int:
    """Write the file, or compare it with `--check`."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    text = generate()
    if parser.parse_args().check:
        if not TARGET.exists() or TARGET.read_text() != text:
            print("capi/src/number_forms.rs is stale: run python3 -I tools/gen_capi_forms.py")
            return 1
        return 0
    TARGET.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
