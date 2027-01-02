"""Write the Swift wrapper files, the replay calls and the function table of the page.

Standard library only. Run `python3 -I tools/gen_swift.py` to write the files and
`python3 -I tools/gen_swift.py --check` to find a difference.
"""
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_qmc.h"
SOURCES = ROOT / "swift/Sources/RiceMathQmc"
REPLAY = ROOT / "swift/tests/RiceMathQmcTests/ReplayCalls.generated.swift"
PAGE = ROOT / "swift/README.md"
FUNCTIONS = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- swift-functions:begin -->"
END = "<!-- swift-functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_qmc.h.\n"
SKIP = {"error_kind", "error_kind_name", "version"}
SWIFT_TYPES = {"double": "Double", "float": "Float", "uint64_t": "UInt64",
               "uint32_t": "UInt32", "size_t": "Int"}
# Wire layout of each replayed function: one token for each Swift argument.
REPLAY_SPEC = {
    "radical_inverse": "u0 w1", "van_der_corput": "u0", "unit_from_u64": "u0",
    "owen_van_der_corput": "u0 u1", "nth_prime": "i0", "mix64": "u0",
    "dimension_seed": "u0 i1", "owen_scramble_u64": "u0 u1", "halton_point": "u0 o1",
    "scrambled_radical_inverse": "u0 w1 u2", "scrambled_halton_point": "u0 u1 o2",
    "leaped_halton_point": "u0 u1 o2", "owen_sobol_point": "u0 u1 o2",
    "hammersley_point": "u0 u1 o2", "halton_points": "u0 i1 o2",
    "korobov_generator": "u0 u1 O2", "lattice_point": "u0 u1 g3:* o2",
    "shifted_lattice_point": "u0 u1 g4:+3 f$:* o2", "sobol_point": "u0 o1",
    "sobol_point_u64": "u0 O1", "sobol_point_u64_with": "t0 u1 O2",
    "sobol_point_with": "t0 u1 o2", "sobol_points_with": "t0 u1 i2 o3",
    "l2_star_discrepancy_squared": "f1:* i0", "centered_discrepancy_squared": "f1:* i0",
    "wrap_around_discrepancy_squared": "f1:* i0", "mixture_discrepancy_squared": "f1:* i0",
    "symmetric_discrepancy_squared": "f1:* i0", "unanchored_discrepancy_squared": "f1:* i0",
    "weighted_l2_star_discrepancy_squared": "f2:+1 i0 f$:*",
    "weighted_centered_discrepancy_squared": "f2:+1 i0 f$:*",
    "star_discrepancy_1d": "f1:* k0", "star_discrepancy_2d": "f1:* k0",
    "cbc_generator": "u0 f3:* O1 k2", "lattice_criterion": "u0 g2:+1 f$:*",
    "embedded_lattice_point": "u0 w1 g3:* o2", "radical_inverse_exact": "u0 w1",
    "embedded_lattice_point_u64": "u0 w1 g3:* O2", "permuted_radical_inverse": "u0 w1 u2",
    "permuted_halton_point": "u0 u1 o2", "digital_shift_sobol_point": "u0 u1 o2",
    "lms_sobol_point_u64": "u0 u1 O2", "lms_sobol_point": "u0 u1 o2",
    "interlaced_sobol_point_u64": "u0 w1 O2", "interlaced_sobol_point": "u0 w1 o2",
}


@dataclass
class Param:
    """One C parameter of a function."""

    name: str
    ctype: str
    pointer: bool
    const: bool
    length: str = ""


@dataclass
class Func:
    """One C function of the header."""

    name: str
    section: str
    params: list[Param] = field(default_factory=list)

    @property
    def base(self) -> str:
        """Give the name without the prefix and the f32 suffix."""
        return self.name.removeprefix("rm_qmc_").removesuffix("_f32")

    @property
    def is_f32(self) -> bool:
        """Tell whether this is the Float form."""
        return self.name.endswith("_f32")


def camel(name: str, *, upper: bool = False) -> str:
    """Turn a snake_case name into camelCase (or PascalCase)."""
    parts = name.split("_")
    head = parts[0].capitalize() if upper else parts[0]
    return head + "".join(p.capitalize() for p in parts[1:])


def parse_param(text: str) -> Param:
    """Parse one C parameter text."""
    text = text.strip()
    const = text.startswith("const ")
    text = text.removeprefix("const ")
    pointer = "*" in text
    pieces = text.replace("*", " ").split()
    ctype = " ".join(pieces[:-1])
    return Param(pieces[-1].split("[")[0], ctype, pointer, const)


def parse_header(text: str) -> list[Func]:
    """Read every function of the header."""
    funcs, section = [], ""
    for line in text.splitlines():
        sec = re.fullmatch(r"/\* ([a-z0-9 -]+) \*/", line)
        if sec:
            section = sec.group(1)
        m = re.fullmatch(r"(?:int32_t|const char \*) ?\*?(rm_qmc_\w+)\((.*)\);", line)
        # The forms of this language come with its own task: see swift/not-in-this-package.tsv.
        if not m or m.group(1).endswith(("_ratio", "_i64")):
            continue
        raw = [] if m.group(2) == "void" else m.group(2).split(", ")
        params = [parse_param(p) for p in raw]
        for p in params:
            for q in params:
                if q.name == p.name + "_len":
                    p.length = q.name
        funcs.append(Func(m.group(1), section, params))
    return funcs


def swift_params(f: Func) -> list[Param]:
    """Give the parameters that the Swift function takes, in order."""
    result = []
    for p in f.params:
        if p.name == "detail" or p.name.endswith("_len"):
            continue
        if p.pointer and not p.length and p.name in ("out", "criterion"):
            continue
        result.append(p)
    return result


def scalar_out(f: Func) -> Param | None:
    """Give the pointer that holds a result value, or None."""
    for p in f.params:
        if p.pointer and not p.length and p.name in ("out", "criterion") and not p.const:
            return p
    return None


def has_float_array(f: Func) -> bool:
    """Tell whether a float or double array is an argument of the function."""
    return any(p.length and p.ctype in ("float", "double") for p in f.params)


def swift_name(f: Func) -> str:
    """Give the Swift name of the function."""
    name = camel(f.base)
    return name + "F32" if f.is_f32 and not has_float_array(f) else name


def out_type(f: Func) -> str:
    """Give the Swift type of the result value."""
    p = scalar_out(f)
    if p is None:
        return ""
    if p.ctype == "rm_qmc_fraction":
        return "Fraction"
    return SWIFT_TYPES[p.ctype]


def arg_type(p: Param) -> str:
    """Give the Swift type of an argument."""
    if p.ctype == "rm_qmc_sobol_table":
        return "SobolTable"
    base = SWIFT_TYPES[p.ctype]
    if p.length:
        return f"[{base}]"
    return base


def signature(f: Func) -> str:
    """Give the Swift signature of the function without the body."""
    args = []
    for p in swift_params(f):
        label = camel(p.name)
        if p.length and not p.const:
            args.append(f"{label}: inout {arg_type(p)}")
        else:
            args.append(f"{label}: {arg_type(p)}")
    result = out_type(f)
    arrow = f" -> {result}" if result else ""
    return f"{swift_name(f)}({', '.join(args)}) throws{arrow}"


def nest(params: list[Param], inner: str) -> str:
    """Wrap the C call in the closures that give the array pointers."""
    for p in reversed(params):
        label = camel(p.name)
        if p.ctype == "rm_qmc_sobol_table":
            inner = f"{label}.withC {{ {label}Ptr in {inner} }}"
        elif p.length:
            fn, amp = ("withBuffer", "") if p.const else ("withMutableBuffer", "&")
            inner = f"{fn}({amp}{label}) {{ {label}Ptr in {inner} }}"
    return inner


def c_argument(c: Param) -> str:
    """Give the Swift text of one argument of the C call."""
    label = camel(c.name)
    if c.name == "detail":
        return "&detail"
    if c.name.endswith("_len"):
        return f"{camel(c.name[:-4])}Count"
    if c.pointer and not c.length and c.name in ("out", "criterion"):
        return "&result"
    if c.length or c.ctype == "rm_qmc_sobol_table":
        return f"{label}Ptr"
    return label


def wrapper(f: Func) -> str:
    """Write the Swift function that calls one C function."""
    params = swift_params(f)
    lines = [f"    public static func {signature(f)} {{"]
    if out_type(f) == "Fraction":
        lines.append("        var result = rm_qmc_fraction()")
    elif out_type(f):
        lines.append(f"        var result: {out_type(f)} = 0")
    lines.append("        var detail = rm_qmc_error_detail()")
    for p in params:
        label = camel(p.name)
        if p.length:
            lines.append(f"        let {label}Count = {label}.count")
        elif p.ctype == "size_t":
            lines.append(f'        try checkCount({label}, "{p.name}")')
    invocation = f"{f.name}({', '.join(c_argument(c) for c in f.params)})"
    lines.extend((f"        let code: Int32 = {nest(params, invocation)}",
                  "        try check(code, detail)"))
    if out_type(f) == "Fraction":
        lines.append("        return Fraction(result)")
    elif out_type(f):
        lines.append("        return result")
    lines.append("    }")
    return "\n".join(lines)


def doc_line(f: Func) -> str:
    """Write the doc comment of a wrapper."""
    return f"    /// Calls `{f.name}`; throws `QmcError` when the C code is not 0."


def section_file(section: str) -> str:
    """Give the file name of a header section."""
    pascal = camel(section.replace(" ", "_").replace("-", "_"), upper=True)
    return f"Qmc{pascal}.generated.swift"


def wrapper_files(funcs: list[Func]) -> dict[Path, str]:
    """Make the text of each wrapper file."""
    groups: dict[str, list[Func]] = {}
    for f in funcs:
        if f.base in SKIP or f.base == "sobol_table_init":
            continue
        groups.setdefault(f.section, []).append(f)
    files = {}
    for section, items in groups.items():
        body = [BANNER, "import CRiceMathQmc\n", "extension Qmc {"]
        for f in items:
            body += [doc_line(f), wrapper(f), ""]
        body[-1] = "}\n"
        files[SOURCES / section_file(section)] = "\n".join(body)
    files[SOURCES / "QmcTypes.generated.swift"] = types_file(funcs)
    return files


def types_file(funcs: list[Func]) -> str:
    """Make the file with the version call and the Sobol table."""
    names = {f.name for f in funcs}
    for needed in ("rm_qmc_version", "rm_qmc_sobol_table_init"):
        if needed not in names:
            message = f"the header has no {needed}"
            raise SystemExit(message)
    return BANNER + """
import CRiceMathQmc

extension Qmc {
    /// Calls `rm_qmc_version`: the version text of the C library.
    public static var version: String { String(cString: rm_qmc_version()) }
}

/// Direction numbers for Sobol points, made by `rm_qmc_sobol_table_init`.
public struct SobolTable: Sendable {
    let storage: [UInt64]

    /// Makes a table for `dimension` dimensions (`rm_qmc_sobol_table_init`).
    public init(dimension: Int) throws {
        try checkCount(dimension, "dim")
        var table = rm_qmc_sobol_table()
        var detail = rm_qmc_error_detail()
        let code = rm_qmc_sobol_table_init(dimension, &table, &detail)
        try check(code, detail)
        self.storage = withUnsafeBytes(of: &table) { Array($0.bindMemory(to: UInt64.self)) }
    }

    func withC<R>(_ body: (UnsafePointer<rm_qmc_sobol_table>) -> R) -> R {
        var table = rm_qmc_sobol_table()
        withUnsafeMutableBytes(of: &table) { raw in
            raw.copyMemory(from: storage.withUnsafeBytes { $0 })
        }
        return withUnsafePointer(to: &table) { body($0) }
    }
}
"""


def replay_tokens(f: Func, spec: str) -> list[str]:
    """Pair the wire tokens with the Swift arguments of one function."""
    tokens, params = spec.split(), swift_params(f)
    if len(tokens) != len(params):
        message = f"replay spec of {f.base} has {len(tokens)} tokens for {len(params)} arguments"
        raise SystemExit(message)
    return tokens


def wire_range(tok: str, label: str, previous: str) -> list[str]:
    """Write the lines that cut a slot range of a token such as `f2:+1` or `g$:*`."""
    start_text, stop_text = tok[1:].split(":")
    start = previous if start_text == "$" else start_text
    lines = []
    if stop_text.startswith("+"):
        lines.append(f"let {label}Len = try number(a, {stop_text[1:]})")
        stop = f"{start} + {label}Len"
    else:
        stop = "a.count" if stop_text == "*" else stop_text
    lines.extend((f"let {label}Start = {start}", f"let {label}Stop = {stop}"))
    return lines


SCALAR_ARG = {
    "u": "{label}: a[{slot}]",
    "w": "{label}: UInt32(try number(a, {slot}))",
    "i": "{label}: try number(a, {slot})",
    "t": "{label}: try SobolTable(dimension: try number(a, {slot}))",
}


def range_token(tok: str, label: str, real: str, previous: str) -> list[str]:
    """Write the lines of a `g` or `f` token that reads a slot range."""
    conv = "a[i]" if tok[0] == "g" else f"{real}(Double(bitPattern: a[i]))"
    return [
        *wire_range(tok, label, previous),
        f"let {label} = ({label}Start..<{label}Stop).map {{ i in {conv} }}",
    ]


def output_token(tok: str, label: str, real: str) -> tuple[list[str], str | None]:
    """Write the lines and the emit call of an output token."""
    elem = real if tok[0] in "ok" else "UInt64"
    lines = [
        f"let {label}Size = try number(a, {tok[1:].split(':', 1)[0]})",
        f"var {label} = [{elem}](repeating: 0, count: {label}Size)",
    ]
    if tok[0] == "k":
        return lines, None
    fn = "emitWords" if tok[0] == "O" else "emitFloats"
    return lines, f"{fn}({label}, &values)"


def replay_case(f: Func, spec: str, real: str) -> str:
    """Write the Swift lines that replay one function in one precision."""
    lines, args, emits, previous = [], [], [], ""
    for tok, p in zip(replay_tokens(f, spec), swift_params(f), strict=True):
        label, kind = camel(p.name), tok[0]
        if kind in SCALAR_ARG:
            slot = tok[1:].split(":")[0]
            args.append(SCALAR_ARG[kind].format(label=label, slot=slot))
        elif kind in ("g", "f"):
            lines += range_token(tok, label, real, previous)
            previous = f"{label}Stop"
            args.append(f"{label}: {label}")
        else:
            more, emit = output_token(tok, label, real)
            lines += more
            args.append(f"{label}: &{label}")
            if emit:
                emits.append(emit)
    call = f"Qmc.{swift_name(f)}({', '.join(args)})"
    if out_type(f):
        lines.append(f"let returned = try {call}")
        emits.append(RETURN_EMIT.get(out_type(f), "emitFloats([returned], &values)"))
    else:
        lines.append(f"try {call}")
    return "\n".join("            " + x for x in (*lines, *emits))


RETURN_EMIT = {"Fraction": "emitFraction(returned, &values)",
               "UInt64": "values.append(returned)",
               "UInt32": "emitFloats([Double(returned)], &values)",
               "Int": "emitFloats([Double(returned)], &values)"}


def replay_file(funcs: list[Func]) -> str:
    """Make the file with the replay switch of both precisions."""
    by_name = {(f.base, f.is_f32): f for f in funcs}
    out = [BANNER, "import RiceMathQmc\n"]
    for real, flag in (("Double", False), ("Float", True)):
        out.append(f"func replay{real}(_ name: String, _ a: [UInt64]) throws -> [UInt64] {{")
        out.extend(("    var values: [UInt64] = []", "    switch name {"))
        for name, spec in REPLAY_SPEC.items():
            f = by_name.get((name, flag)) or (by_name.get((name, False)) if flag else None)
            if f is None:
                continue
            out.extend((f'    case "{name}":', replay_case(f, spec, real)))
        out.extend(("    default: throw ReplayError.unmapped(name)",
                    "    }\n    return values\n}\n"))
    return "\n".join(out)


def plain_words(text: str) -> dict[str, str]:
    """Read the In plain words paragraph of each function of functions.md."""
    result = {}
    parts = re.split(r"^#{3} +(.*)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts) - 1, 2):
        m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", parts[i + 1], flags=re.DOTALL)
        if m:
            key = re.sub(r"[^a-z0-9]", "", parts[i].strip("` ").lower())
            result[key] = " ".join(m.group(1).split())
    return result


def result_text(f: Func) -> str:
    """Describe the result of a function with its unit."""
    out = scalar_out(f)
    arrays = [p for p in f.params if p.length and not p.const and p.name == "out"]
    ctype = (out or (arrays[0] if arrays else f.params[0])).ctype
    if "discrepancy" in f.base or "criterion" in f.base or "cbc" in f.base:
        return "number, no unit"
    if ctype == "rm_qmc_fraction":
        return "`Fraction` (exact), no unit"
    if ctype in ("double", "float"):
        return "numbers from 0 up to 1, no unit"
    return "whole numbers, no unit"


def inputs_text(f: Func) -> str:
    """Describe the inputs of a function."""
    items = []
    for p in swift_params(f):
        label = camel(p.name)
        if p.length and not p.const:
            items.append(f"`{label}` (output array)")
        else:
            items.append(f"`{label}`")
    return ", ".join(items) + "; no units" if items else "none"


def page_row(f: Func, forms: list[Func]) -> str:
    """Write the table line of a function and its Float form."""
    if f.base == "sobol_table_init":
        return "| `SobolTable(dimension:)` | `dimension`; no units | `SobolTable`, no unit |"
    calls = " / ".join(f"`{swift_name(g)}`" for g in forms)
    return f"| {calls} | {inputs_text(f)} | {result_text(f)} |"


def page_section(f: Func, forms: list[Func], plain: dict[str, str]) -> str:
    """Write the section of one function, or an empty text when functions.md has none."""
    table = f.base == "sobol_table_init"
    key = "soboltablenew" if table else re.sub(r"[^a-z0-9]", "", f.base)
    if key not in plain:
        return ""
    sigs = "\n".join("SobolTable(dimension: Int) throws" if table else signature(g)
                     for g in forms)
    title = "SobolTable" if table else camel(f.base)
    return (f"### {title}\n\n**In plain words:** {plain[key]}\n\n"
            f"**Call:**\n\n```swift\n{sigs}\n```\n")


def page_block(funcs: list[Func]) -> str:
    """Make the table and the function sections of the page."""
    plain = plain_words(FUNCTIONS.read_text())
    rows = ["| Swift call | Inputs | Result |", "|---|---|---|"]
    sections = []
    for f in funcs:
        if f.base in SKIP or f.is_f32:
            continue
        forms = [f, *[g for g in funcs if g.name == f.name + "_f32"]]
        rows.append(page_row(f, forms))
        sections.append(page_section(f, forms, plain))
    return "\n".join([BEGIN, "", *rows, "", *[x for x in sections if x], END])


def page_text(funcs: list[Func]) -> str:
    """Put the generated block into the page between the two marker comments."""
    text = PAGE.read_text()
    if BEGIN not in text or END not in text:
        return text
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return head + page_block(funcs) + tail


def all_outputs() -> dict[Path, str]:
    """Make the text of every generated file."""
    funcs = parse_header(HEADER.read_text())
    files = wrapper_files(funcs)
    files[REPLAY] = replay_file(funcs)
    files[PAGE] = page_text(funcs)
    return files


def main() -> int:
    """Write the files, or with --check find the files that differ."""
    check = "--check" in sys.argv[1:]
    bad = []
    for path, text in all_outputs().items():
        have = path.read_text() if path.exists() else None
        if have == text:
            continue
        bad.append(str(path.relative_to(ROOT)))
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    if check and bad:
        print("gen_swift.py: these files differ: " + ", ".join(bad))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
