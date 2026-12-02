"""Generate the C99 interface from the restricted Rust export forms."""

import argparse
import re
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_qmc.h"
TYPES = dict(zip(
    ("f64", "f32", "i32", "u32", "u64", "usize", "c_char",
     "RmQmcFraction", "RmQmcSobolTable", "RmQmcErrorDetail"),
    ("double", "float", "int32_t", "uint32_t", "uint64_t", "size_t", "char",
     "rm_qmc_fraction", "rm_qmc_sobol_table", "rm_qmc_error_detail"), strict=True,
))
FIXED = {"rm_qmc_error_kind", "rm_qmc_error_kind_name", "rm_qmc_version"}
GROUPS = ("codes", "radical", "halton", "hash", "owen", "permuted", "owen_sobol",
          "batch", "lattice", "sobol", "sobol_table", "discrepancy")
COMMENT = """/*
 * Codes: 0 success; otherwise kind + 256 * (position + 1), with zero-based
 * failed argument position, or kind alone when no argument is identified.
 * Kinds: 1 invalid_input, 2 length_mismatch, 3 null_pointer, 4 panic,
 * 5 unknown_error. Decode with rm_qmc_error_kind and rm_qmc_error_kind_name.
 * Outputs are written only on code 0. Each slice is a pointer and length;
 * a point fills out_len coordinates in out. Null pointers give null_pointer,
 * even at length zero. A null detail is allowed and never a null pointer error.
 * Coordinates lie in [0, 1), fixed bit for bit by truncation (PLAN.md).
 * Sobol tables are caller-owned storage for RM_QMC_SOBOL_TABLE_CAPACITY
 * dimensions, written only by rm_qmc_sobol_table_init.
 * Calls have no state and may run concurrently on any thread; many threads
 * may read a table. Returned strings are static and must not be freed.
 */"""


def c_type(text: str) -> str:
    """Translate one supported Rust type, rejecting all other forms."""
    text = text.strip()
    if text.startswith(("*const ", "*mut ")):
        prefix = "const " if text.startswith("*const ") else ""
        return prefix + c_type(text.split(" ", 1)[1]) + " *"
    return TYPES[text]


def declaration(field: str) -> str:
    """Translate a named scalar, pointer or fixed array."""
    name, ty = (part.strip() for part in field.removeprefix("pub ").split(":", 1))
    array = re.fullmatch(r"\[(\w+); (\d+)\]", ty)
    if array:
        return f"{c_type(array[1])} {name}[{array[2]}]"
    translated = c_type(ty)
    return translated + ("" if translated.endswith("*") else " ") + name


def arguments(text: str) -> list[str]:
    """Translate a comma-separated argument list."""
    return [declaration(field.strip()) for field in text.split(",") if field.strip()]


def signature(name: str, args: str, result: str) -> str:
    """Render an export and enforce its final detail parameter."""
    fields = arguments(args)
    if name not in FIXED and fields[-1:] != ["rm_qmc_error_detail *detail"]:
        msg = f"{name}: missing final detail argument"
        raise ValueError(msg)
    ret = c_type(result)
    return ret + ("" if ret.endswith("*") else " ") + name + f"({', '.join(fields) or 'void'});"


def macro_exports(text: str) -> tuple[str, list[str]]:
    """Expand one supported macro invocation into concrete signatures."""
    match = re.fullmatch(r'(\w+)!\(\s*"(?:[^"\\]|\\.)*",\s*(.*?)\s*\);', text, re.DOTALL)
    if not match:
        raise ValueError(text)
    kind, rest = match.groups()
    names, core = rest.split("ricemath_qmc::", 1)
    names = [name.strip() for name in names.rstrip(", ").split(",")]
    module, tail = core.split("::", 1)
    params = re.search(r"\(([^()]*)\)", tail)
    args = params[1] if params else ""
    types = ["f64", "f32"] if kind.startswith("float_") else ["u64"]
    if kind == "int_fn":
        types = [tail.rsplit(",", 1)[1].strip()]
    if kind == "table_point":
        names, types = names[:1], names[1:]
        args = "table: *const RmQmcSobolTable, " + args
    if kind not in {"float_fn", "int_fn", "float_point", "int_point",
                    "table_point", "float_disc"}:
        raise ValueError(kind)
    declarations = []
    for name, ty in zip(names, types, strict=True):
        fields = args + (", " if args else "") + f"out: *mut {ty}"
        if kind.endswith("point"):
            fields += ", out_len: usize"
        if kind == "float_disc":
            fields = f"points: *const {ty}, points_len: usize, dim: usize, " + fields
        declarations.append(signature(name, fields + ", detail: *mut RmQmcErrorDetail", "i32"))
    return ("discrepancy" if module == "discrepancy_periodic" else module), declarations


def constant(line: str) -> str:
    """Read a numeric ABI constant, resolving the core dimension limit."""
    match = re.fullmatch(r"pub const (RM_QMC_\w+): (?:i32|u32|usize) = (.*);", line)
    name, value = match.groups()
    if value == "ricemath_qmc::MAX_DIMENSION":
        value = re.search(r"pub const MAX_DIMENSION: usize = (\d+);",
                          (ROOT / "src/halton.rs").read_text())[1]
    if not re.fullmatch(r"-?\d+", value):
        raise ValueError(value)
    return f"#define {name} {value}"


def explicit(line: str) -> tuple[str, list[str]]:
    """Translate a handwritten export or validate a macro's export template."""
    if "$name" in line:
        if not line.split("->", maxsplit=1)[0].rstrip().endswith("detail: *mut RmQmcErrorDetail)"):
            raise ValueError(line)
        return "codes", []
    match = re.fullmatch(r'pub (?:unsafe )?extern "C" fn (\w+)\((.*?)\) -> (.*?) \{', line)
    name, args, result = match.groups()
    group = "codes" if name in FIXED else "lattice"
    group = {"rm_qmc_radical_inverse_exact": "radical",
             "rm_qmc_sobol_table_init": "sobol_table"}.get(name, group)
    return group, [signature(name, args, result)]


def structure(name: str, lines: Iterator[tuple[int, str]]) -> str:
    """Translate the fields of one C representation struct."""
    fields = []
    for _, field in lines:
        if field == "}":
            return f"typedef struct {name} {{ {' '.join(fields)} }} {name};"
        if field.strip() and not field.strip().startswith("///"):
            fields.append(declaration(field.strip().rstrip(",")) + ";")
    raise ValueError(name)


def statement(first: str, lines: Iterator[tuple[int, str]], end: str) -> str:
    """Join a multiline declaration through its required terminator."""
    while not first.endswith(end):
        first += " " + next(lines)[1].strip()
    return first.strip()


def generate(source: str) -> str:
    """Read constants, C structs, macro calls and explicit exports in source order."""
    constants, structs = [], []
    groups: dict[str, list[str]] = {group: [] for group in GROUPS}
    lines = iter(enumerate(source.splitlines(), 1))
    for number, line in lines:
        try:
            if line.startswith("pub const RM_QMC_"):
                constants.append(constant(line))
            elif line.startswith("pub struct RmQmc") and line.split()[2] in TYPES:
                name = TYPES[line.split()[2]]
                structs.append(structure(name, lines))
            elif re.match(r'\s*pub (?:unsafe )?extern "C" fn ', line):
                group, exports = explicit(statement(line, lines, "{"))
                groups[group].extend(exports)
            elif re.match(r"^\w+!\(", line) and not line.startswith("plain_result!"):
                group, exports = macro_exports(statement(line, lines, ");"))
                groups["sobol_table" if line.startswith("table_point!") else group].extend(exports)
        except (ValueError, KeyError, AttributeError, IndexError, StopIteration) as error:
            msg = f"capi/src/lib.rs:{number}: unsupported declaration: {line}"
            raise ValueError(msg) from error
    output = ["/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
              "#ifndef RICEMATH_QMC_H", "#define RICEMATH_QMC_H",
              "#include <stddef.h>", "#include <stdint.h>", "#ifdef __cplusplus",
              'extern "C" {', "#endif", COMMENT, *constants, *structs]
    for group, exports in groups.items():
        label = "sobol table" if group == "sobol_table" else group.replace("_", "-")
        output.extend([f"/* {label} */", *exports])
    return "\n".join([*output, "#ifdef __cplusplus", "}", "#endif", "#endif", ""])


def main() -> int:
    """Write the generated header, or check it without changing any file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    options = parser.parse_args()
    try:
        text = generate((ROOT / "capi/src/lib.rs").read_text())
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    if options.check:
        if not HEADER.exists() or HEADER.read_text() != text:
            print("capi/include/ricemath_qmc.h is stale: run python3 -I tools/gen_capi.py")
            return 1
    else:
        HEADER.parent.mkdir(parents=True, exist_ok=True)
        HEADER.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
