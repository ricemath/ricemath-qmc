"""Generate the C99 interface from the restricted Rust export forms."""

import argparse
import re
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_qmc.h"
TYPES: dict[str, str] = {
    "f64": "double", "i64": "int64_t", "RmRatio": "rm_ratio",
    "f32": "float", "i32": "int32_t", "u32": "uint32_t", "u64": "uint64_t",
    "usize": "size_t", "c_char": "char", "RmQmcFraction": "rm_qmc_fraction",
    "RmQmcSobolTable": "rm_qmc_sobol_table", "RmQmcErrorDetail": "rm_qmc_error_detail"}
FIXED = {"rm_qmc_error_kind", "rm_qmc_error_kind_name", "rm_qmc_version"}
GROUPS = ("codes", "radical", "halton", "hash", "owen", "permuted", "owen_sobol",
          "batch", "lattice", "sobol", "sobol_table", "discrepancy")
COMMENT = """/* Codes: 0 success; else kind + 256 * (position + 1), zero-based failed argument,
 * or kind alone. Kinds: 1 invalid_input, 2 length_mismatch, 3 null_pointer, 4 panic,
 * 5 unknown_error. Decode: rm_qmc_error_kind, rm_qmc_error_kind_name. Outputs are written
 * only on code 0; points fill out_len coordinates in out. Slices are pointer/length
 * pairs; null gives null_pointer even at length 0. Null detail is allowed and never
 * a null pointer error. Coordinates are in [0, 1), fixed bit for bit by truncation
 * (PLAN.md). Sobol tables are caller-owned storage for
 * RM_QMC_SOBOL_TABLE_CAPACITY dimensions, written only by rm_qmc_sobol_table_init.
 * No state: calls may run concurrently on any thread; many threads may read a table.
 * Returned strings are static; never free them. */"""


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


def signature(name: str, args: str, result: str) -> str:
    """Render an export and enforce its final detail parameter."""
    fields = [declaration(field.strip()) for field in args.split(",") if field.strip()]
    if name not in FIXED and fields[-1:] != ["rm_qmc_error_detail *detail"]:
        msg = f"{name}: missing final detail argument"
        raise ValueError(msg)
    ret = c_type(result)
    return ret + ("" if ret.endswith("*") else " ") + name + f"({', '.join(fields) or 'void'});"


def macro_exports(text: str) -> tuple[str, list[str]]:
    """Expand one supported macro invocation into concrete signatures."""
    kind, rest = re.findall(
        r'^(\w+)!\(\s*"(?:[^"\\]|\\.)*",\s*(.*?)\s*\);\Z', text, re.DOTALL)[0]
    if kind == "buffer_fn":
        name, core = rest.split(", ricemath_qmc::", 1)
        module = core.split("::", 1)[0]
        args = re.search(r"\(([^()]*)\)", core)[1]
        return module, [signature(name, args + ", detail: *mut RmQmcErrorDetail", "i32")]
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


def explicit(line: str) -> tuple[str, list[str]]:
    """Translate a handwritten export or validate a macro's export template."""
    if "$name" in line:
        if not line.split("->", maxsplit=1)[0].rstrip().endswith("detail: *mut RmQmcErrorDetail)"):
            raise ValueError(line)
        return "codes", []
    name, args, result = re.findall(
        r'^pub (?:unsafe )?extern "C" fn (\w+)\((.*?)\) -> (.*?) \{$', line)[0]
    group = {"rm_qmc_radical_inverse_exact": "radical", "rm_qmc_sobol_table_init": "sobol_table"}
    default = "discrepancy" if "discrepancy" in name else "lattice"
    return group.get(name, "codes" if name in FIXED else default), [signature(name, args, result)]


def statement(first: str, lines: Iterator[tuple[int, str]], end: str) -> str:
    """Join a multiline declaration through its required terminator."""
    while not first.endswith(end):
        field = next(lines)[1].strip()
        if not field.startswith("///"):
            first += " " + field
    return first.strip()


def generate(source: str) -> str:
    """Read constants, C structs, macro calls and explicit exports in source order."""
    constants, structs = [], []
    groups: dict[str, list[str]] = {group: [] for group in GROUPS}
    lines = iter(enumerate(source.splitlines(), 1))
    for number, line in lines:
        try:
            if line.startswith("pub const RM_QMC_"):
                name, value = re.findall(
                    r"^pub const (RM_QMC_\w+): (?:i32|u32|usize) = (.*);$", line)[0]
                if value == "ricemath_qmc::MAX_DIMENSION":
                    value = re.findall(r"pub const MAX_DIMENSION: usize = (\d+);",
                                       (ROOT / "src/halton.rs").read_text())[0]
                value = re.findall(r"^-?\d+$", value)[0]
                constants.append(f"#define {name} {value}")
            elif (line.startswith(("pub struct RmQmc", "pub struct RmRatio"))
                  and line.split()[2] in TYPES):
                name = TYPES[line.split()[2]]
                body = statement("{", lines, "}")[1:-1]
                fields = [declaration(f.strip()) for f in body.split(",") if f.strip()]
                structs.append(f"typedef struct {name} {{ {'; '.join(fields)}; }} {name};")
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
        text = generate((ROOT / "capi/src/lib.rs").read_text()
                        + (ROOT / "capi/src/number_forms.rs").read_text())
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
