"""Make the PHP declarations, the wrapper classes and the function table from the C header.

Standard library only. Use `--check` to compare the files on disk with the output
without a write. The files are php/src/declarations.h, php/src/Qmc.php,
php/src/Fraction.php, php/src/*Result.php and the table of php/README.md.
"""
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_qmc.h"
SRC = ROOT / "php/src"
PAGE = ROOT / "php/README.md"
FUNCTIONS = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- functions:begin (made by tools/gen_php.py) -->"
END = "<!-- functions:end -->"
NOTICE = "DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_qmc.h"
FUNC_RE = re.compile(r"^(?P<ret>[\w ]+?[ *]+)(?P<name>rm_qmc_\w+)\((?P<args>[^)]*)\);$")
DEFINE_RE = re.compile(r"^#define RM_QMC_(\w+) (\d+)$")
PHP_TYPES = {"double": "float", "float": "float", "uint64_t": "int", "uint32_t": "int",
             "size_t": "int", "int32_t": "int"}
PHRASE = {"double": "float", "float": "float", "uint64_t": "whole number",
          "uint32_t": "whole number", "size_t": "count"}


@dataclass
class Param:
    """One C parameter."""

    ctype: str
    name: str
    const: bool
    ptr: bool


@dataclass
class Func:
    """One C function."""

    cname: str
    ret: str
    params: list[Param]


def camel(name: str) -> str:
    """Give the lowerCamelCase form of a snake_case name."""
    head, *rest = name.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    const = text.startswith("const ")
    body = text.removeprefix("const ").strip()
    m = re.fullmatch(r"(.*?)\s*(\*?)\s*(\w+)", body)
    if m is None:
        message = f"cannot read parameter: {text}"
        raise ValueError(message)
    return Param(m.group(1).strip(), m.group(3), const, m.group(2) == "*")


def parse(header: str) -> tuple[list[Func], list[tuple[str, str]]]:
    """Return the functions and the integer constants of the header."""
    funcs, consts = [], []
    for line in header.splitlines():
        d = DEFINE_RE.match(line)
        if d:
            consts.append((d.group(1), d.group(2)))
        m = FUNC_RE.match(line)
        # The forms of this language come with its own task: see php/not-in-this-package.tsv.
        if m and not m.group("name").endswith(("_ratio", "_i64")):
            args = [] if m.group("args") == "void" else m.group("args").split(", ")
            funcs.append(Func(m.group("name"), m.group("ret").strip(),
                              [parse_param(a) for a in args]))
    return funcs, consts


def declarations(header: str) -> str:
    """Give the C declarations for FFI::cdef: no preprocessor line, each type once."""
    out = [f"/* {NOTICE} */"]
    seen = set()
    for line in header.splitlines():
        keep = line.startswith(("typedef struct", "int32_t ", "const char "))
        if keep and line not in seen:
            seen.add(line)
            out.append(line)
    return "\n".join(out) + "\n"


def has_len(f: Func, i: int) -> bool:
    """Tell whether the parameter after position i is its length."""
    return i + 1 < len(f.params) and f.params[i + 1].name == f.params[i].name + "_len"


@dataclass
class Out:
    """One output of a wrapper."""

    php: str
    ctype: str
    isarray: bool


class Builder:
    """Build the PHP method of one function."""

    def __init__(self, f: Func) -> None:
        """Start the method of function f."""
        self.f = f
        self.sig: list[str] = []
        self.pre: list[str] = []
        self.call: list[str] = []
        self.outs: list[Out] = []
        self.doc: list[str] = []

    def add_scalar(self, p: Param) -> None:
        """Add a scalar input."""
        self.sig.append(f"int ${camel(p.name)}")
        self.call.append(f"${camel(p.name)}")
        self.doc.append(f"{camel(p.name)}: {PHRASE.get(p.ctype, p.ctype)}")

    def add_input(self, p: Param, *, counted: bool) -> None:
        """Add an input pointer."""
        v = camel(p.name)
        if p.ctype == "rm_qmc_sobol_table":
            self.sig.append(f"SobolTable ${v}")
            self.call.append(f"${v}->handle()")
            return
        self.sig.append(f"array ${v}")
        self.pre.append(f"${v}C = Support::input($ffi, '{p.ctype}', ${v}, '{p.name}');")
        self.call.append(f"${v}C")
        if counted:
            self.call.append(f"count(${v})")
        self.doc.append(f"{v}: list of {PHRASE.get(p.ctype, p.ctype)}")

    def add_output(self, p: Param, *, counted: bool) -> None:
        """Add an output pointer."""
        v = camel(p.name)
        size = f"${v}Len" if counted else "1"
        if counted:
            self.sig.append(f"int ${v}Len")
        self.pre.append(f"${v}C = Support::alloc($ffi, '{p.ctype}', {size}, '{p.name}');")
        self.call.append(f"${v}C")
        if counted:
            self.call.append(f"${v}Len")
        if p.name == "work":
            return
        self.outs.append(Out(v, p.ctype, counted))

    def build(self) -> None:
        """Walk the parameters."""
        params = self.f.params
        skip = False
        for i, p in enumerate(params):
            if skip or p.name == "detail":
                skip = False
                continue
            counted = has_len(self.f, i)
            skip = counted
            if not p.ptr:
                self.add_scalar(p)
            elif p.const:
                self.add_input(p, counted=counted)
            elif p.ctype == "rm_qmc_sobol_table":
                self.add_output(p, counted=False)
            else:
                self.add_output(p, counted=counted)


def result_class(f: Func) -> str:
    """Name the result class of a function with several outputs."""
    words = f.cname.removeprefix("rm_qmc_").split("_")
    return "".join(p[:1].upper() + p[1:] for p in words) + "Result"


def convert(o: Out, cls: str) -> str:
    """Give the PHP expression that reads one output."""
    v = f"${o.php}C"
    if o.ctype == "rm_qmc_fraction":
        return (f"new Fraction({v}[0]->num_lo, {v}[0]->num_hi, "
                f"{v}[0]->den_lo, {v}[0]->den_hi)")
    if o.ctype == "rm_qmc_sobol_table":
        return f"new SobolTable({v})"
    if o.isarray:
        return f"Support::toList({v}, ${o.php}Len)"
    del cls
    return f"{v}[0]"


def method(f: Func) -> tuple[str, str | None]:
    """Give the PHP method text and the result class name, if any."""
    name = camel(f.cname.removeprefix("rm_qmc_"))
    b = Builder(f)
    b.build()
    has_detail = any(p.name == "detail" for p in f.params)
    cls = result_class(f) if len(b.outs) > 1 else None
    if not has_detail:
        ret = "string" if f.ret.startswith("const char") else "int"
    elif cls:
        ret = cls
    elif not b.outs:
        ret = "void"
    else:
        o = b.outs[0]
        ret = PHP_TYPES.get(o.ctype, o.ctype.removeprefix("rm_qmc_"))
        ret = {"fraction": "Fraction", "sobol_table": "SobolTable"}.get(ret, ret)
        ret = "array" if o.isarray else ret
    doc = ": " + "; ".join(b.doc) if b.doc else ""
    lines = [f"    /** Call {f.cname}{doc}. */",
             f"    public static function {name}({', '.join(b.sig)}): {ret}", "    {",
             "        $ffi = Support::ffi();"]
    lines += [f"        {x}" for x in b.pre]
    args = ", ".join(b.call)
    if not has_detail:
        call = f"$ffi->{f.cname}({args})"
        lines.append(f"        return {call};")
        return "\n".join([*lines, "    }"]), None
    lines.append("        $detail = Support::detail($ffi);")
    sep = ", " if args else ""
    lines.extend((f"        $code = $ffi->{f.cname}({args}{sep}$detail);",
                  "        Support::check($code, $detail);"))
    if cls:
        parts = ", ".join(convert(o, cls) for o in b.outs)
        lines.append(f"        return new {cls}({parts});")
    elif b.outs:
        lines.append(f"        return {convert(b.outs[0], '')};")
    return "\n".join([*lines, "    }"]), cls


def result_php(cls: str, outs: list[Out]) -> str:
    """Give the text of a readonly result class."""
    params = ",\n".join(f"        public {'array' if o.isarray else PHP_TYPES[o.ctype]} ${o.php}"
                        for o in outs)
    return (f"<?php\n// {NOTICE}\n\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Qmc;\n\n"
            f"/** The result of one call with several outputs. */\nfinal readonly class {cls}\n"
            f"{{\n    public function __construct(\n{params},\n    ) {{\n    }}\n}}\n")


FRACTION = (
    "<?php\n// " + NOTICE + "\n\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Qmc;\n\n"
    "/** An exact fraction: two 128-bit whole numbers, each as two 64-bit halves. */\n"
    "final readonly class Fraction\n{\n    public function __construct(\n"
    "        public int $numLo,\n        public int $numHi,\n        public int $denLo,\n"
    "        public int $denHi,\n    ) {\n    }\n}\n")


def outs_of(f: Func) -> list[Out]:
    """Give the outputs of a function."""
    b = Builder(f)
    b.build()
    return b.outs


def generate(header: str) -> dict[Path, str]:
    """Make all the generated files, as a map from path to text."""
    funcs, consts = parse(header)
    methods, results = [], {}
    for f in funcs:
        text, cls = method(f)
        methods.append(text)
        if cls:
            results[cls] = result_php(cls, outs_of(f))
    cons = "\n".join(f"    public const {n} = {v};" for n, v in consts)
    qmc = (f"<?php\n// {NOTICE}\n\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Qmc;\n\n"
           "/** All the functions of the C library, as static methods. */\n"
           f"final class Qmc\n{{\n{cons}\n\n" + "\n\n".join(methods) + "\n}\n")
    files = {SRC / "declarations.h": declarations(header), SRC / "Qmc.php": qmc,
             SRC / "Fraction.php": FRACTION}
    files.update({SRC / f"{c}.php": t for c, t in results.items()})
    files[PAGE] = page_text(funcs)
    return files


def input_cell(f: Func) -> str:
    """Describe the inputs of a function with the unit of each."""
    items = []
    for i, p in enumerate(f.params):
        if p.name == "detail" or (i and f.params[i - 1].name + "_len" == p.name):
            continue
        if p.ptr and not p.const and p.ctype != "rm_qmc_sobol_table":
            if has_len(f, i):
                items.append(f"`{camel(p.name)}Len`: count of slots, no unit")
            continue
        kind = "list of " if p.ptr else ""
        base = PHRASE.get(p.ctype, "table")
        unit = "coordinate, no unit" if p.ctype in ("double", "float") else "no unit"
        items.append(f"`{camel(p.name)}`: {kind}{base}, {unit}")
    return "; ".join(items) or "none"


def result_cell(f: Func) -> str:
    """Describe the result of a function with its unit."""
    outs = outs_of(f)
    if not any(p.name == "detail" for p in f.params):
        return "text" if f.ret.startswith("const char") else "whole number, no unit"
    if not outs:
        return "nothing"
    words = []
    for o in outs:
        kind = {"double": "float", "float": "float", "rm_qmc_fraction": "`Fraction`",
                "rm_qmc_sobol_table": "`SobolTable`"}.get(o.ctype, "whole number")
        words.append(("list of " if o.isarray else "") + kind + ", no unit")
    return "; ".join(words)


def table(funcs: list[Func]) -> str:
    """Make the table: one line for each function, the `float` form on the same line."""
    rows, order = {}, []
    for f in funcs:
        base = f.cname.removeprefix("rm_qmc_").removesuffix("_f32")
        if base not in rows:
            rows[base] = []
            order.append(base)
        rows[base].append(f)
    lines = ["| Method | Inputs | Result |", "| --- | --- | --- |"]
    for base in order:
        group = rows[base]
        names = " and ".join(f"`Qmc::{camel(f.cname.removeprefix('rm_qmc_'))}`" for f in group)
        lines.append(f"| {names} | {input_cell(group[0])} | {result_cell(group[0])} |")
    return "\n".join(lines)


def plain_words() -> list[tuple[str, str]]:
    """Read the title and the plain paragraph of each function of docs/pages/functions.md."""
    text = FUNCTIONS.read_text()
    out = []
    for m in re.finditer(r"^### (.*?)\n(.*?)(?=^#{1,6} |\Z)", text, flags=re.MULTILINE | re.DOTALL):
        p = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", m.group(2), flags=re.DOTALL)
        if p:
            out.append((m.group(1).strip(), " ".join(p.group(1).split())))
    return out


def sections() -> str:
    """Make one section for each function of functions.md."""
    parts = []
    for title, words in plain_words():
        php = camel(title) if "::" not in title else "Qmc::sobolTableInit"
        parts.append(f"### {title}\n\n**In plain words:** {words}\n\n"
                     f"**Call:** `{php}`; see the table for the inputs and the result.")
    return "\n\n".join(parts)


def region(funcs: list[Func]) -> str:
    """Make the generated region of the page."""
    return f"{BEGIN}\n\n{table(funcs)}\n\n{sections()}\n\n{END}"


def page_text(funcs: list[Func]) -> str:
    """Put the generated region between the two marker comments of the page."""
    text = PAGE.read_text()
    a, b = text.find(BEGIN), text.find(END)
    if a < 0 or b < 0:
        message = "php/README.md has no marker comments for the function table"
        raise ValueError(message)
    return text[:a] + region(funcs) + text[b + len(END):]


def main() -> int:
    """Write the files, or with `--check` compare them. Return the exit status."""
    files = generate(HEADER.read_text())
    stale = [p for p, t in files.items() if not p.exists() or p.read_text() != t]
    if "--check" in sys.argv[1:]:
        for p in stale:
            print(f"gen_php: out of date: {p.relative_to(ROOT)}")
        return 1 if stale else 0
    for p in stale:
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(files[p])
    print(f"gen_php: {len(files)} files, {len(stale)} written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
