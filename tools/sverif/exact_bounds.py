"""Check streamed SVERIF results against exact oracle fractions, without packages.

The Rust test supplies call arguments and observed values over stdin, never a file.
Only repository oracle definitions are executed; this route never calls the crate.
"""
import ast
import math
import struct
import sys
import types
from fractions import Fraction
from pathlib import Path
from typing import Any, NamedTuple

ROOT = Path(__file__).resolve().parents[2]


def definitions(name: str, env: dict[str, Any], *, prefix: bool = False) -> dict[str, Any]:
    """Load definitions without importing optional numerical packages."""
    text = (ROOT / "tools/oracle" / name).read_text()
    if prefix:
        marker = "# ---------------------------------------------------------------- Q9:"
        text = text.split(marker)[0]
    nodes = [n for n in ast.parse(text).body if isinstance(n, ast.FunctionDef)
             or (prefix and isinstance(n, ast.Assign))]
    for node in nodes:
        if isinstance(node, ast.FunctionDef):
            node.decorator_list = []
    future = ast.ImportFrom(module="__future__", names=[ast.alias(name="annotations")], level=0)
    tree = ast.fix_missing_locations(ast.Module(body=[future, *nodes], type_ignores=[]))
    types.FunctionType(compile(tree, name, "exec"), env)()
    return env


EXACT = definitions("oracle.py", {"math": math, "Fraction": Fraction}, prefix=True)
oracle = types.SimpleNamespace(**EXACT)
PERMUTED = definitions("gen_permuted_halton.py", {"oracle": oracle})
LMS = definitions("gen_lms_sobol.py", {"oracle": oracle, "MASK": (1 << 64) - 1})
INTERLACED = definitions("gen_interlaced.py", {"oracle": oracle})


class Call(NamedTuple):
    """Arguments of one point function; unused arguments remain inert."""

    n: int
    a: int
    b: int
    dim: int
    generator: list[int]
    shifts: list[float]


def radical(n: int, base: int) -> Fraction:
    """Return a radical inverse before any float conversion."""
    return Fraction(*EXACT["radical_inverse_exact"](n, base))


def fixed(value: int) -> Fraction:
    """Interpret a 64-bit fixed-point numerator as an exact fraction."""
    return Fraction(value, 1 << 64)


def permuted(n: int, base: int, seed: int) -> Fraction:
    """Accumulate exact permuted digits using the existing integer permutation oracle."""
    num = 0
    count = EXACT["scramble_digits"](base)
    for position in range(count):
        n, digit = divmod(n, base)
        num = num * base + PERMUTED["permutation"](base, seed, position)[digit]
    return Fraction(num, base ** count)


def radical_fractions(fn: str, call: Call) -> list[Fraction]:
    """Evaluate scalar and vector radical inverses using exact integer definitions."""
    n, a, b, dim, _g, _shifts = call
    scalars = {
        "unit_from_u64": lambda: fixed(n),
        "van_der_corput": lambda: radical(n, 2),
        "radical_inverse": lambda: radical(n, a),
        "scrambled_radical_inverse": lambda: Fraction(
            *EXACT["scrambled_radical_inverse_exact"](n, a, b)),
        "permuted_radical_inverse": lambda: permuted(n, a, b),
        "owen_van_der_corput": lambda: fixed(
            EXACT["owen_scramble_u64"](int(f"{n:064b}"[::-1], 2), a)),
    }
    if fn in scalars:
        return [scalars[fn]()]
    if fn == "hammersley_point":
        return [Fraction(n, a)] + [radical(n, p) for p in EXACT["PRIMES"][:dim - 1]]
    if fn in ("halton_point", "leaped_halton_point"):
        return [radical(n * a if fn.startswith("leaped") else n, p)
                for p in EXACT["PRIMES"][:dim]]
    assert fn in ("scrambled_halton_point", "permuted_halton_point"), fn
    return [(Fraction(*EXACT["scrambled_radical_inverse_exact"](
                n, p, EXACT["dimension_seed"](a, j))) if fn.startswith("scrambled")
             else permuted(n, p, EXACT["dimension_seed"](a, j)))
            for j, p in enumerate(EXACT["PRIMES"][:dim])]


def lattice_fractions(fn: str, call: Call) -> list[Fraction]:
    """Evaluate modular lattice coordinates with arbitrary-precision integers."""
    n, a, _b, _dim, generator, shifts = call
    if fn == "lattice_point":
        return [Fraction(*EXACT["lattice_exact"](n, a, v)) for v in generator]
    if fn == "shifted_lattice_point":
        return [Fraction(*EXACT["shifted_lattice_exact"](n, a, v, s))
                for v, s in zip(generator, shifts, strict=True)]
    assert fn == "embedded_lattice_point", fn
    k = int(f"{n % (1 << a):0{a}b}"[::-1], 2)
    return [Fraction((k * v) % (1 << a), 1 << a) for v in generator]


def sobol_fractions(fn: str, call: Call) -> list[Fraction]:
    """Build the exact fixed-point numerator from independent oracle directions."""
    result = []
    for j in range(call.dim):
        x = EXACT["sobol_u64"](call.n, j)
        seed = EXACT["dimension_seed"](call.a, j)
        if fn == "owen_sobol_point":
            x = EXACT["owen_scramble_u64"](x, seed)
        elif fn == "digital_shift_sobol_point":
            x ^= EXACT["mix64"](seed)
        elif fn == "lms_sobol_point":
            x = LMS["lms_value"](x, seed)
        elif fn == "interlaced_sobol_point":
            x = INTERLACED["exact_value"](call.n, call.a, j)
        else:
            assert fn in ("sobol_point", "sobol_point_with"), fn
        result.append(fixed(x))
    return result


def fractions(fn: str, call: Call) -> list[Fraction]:
    """Return the mathematical fractions before truncation for one public call."""
    if fn in ("halton_points", "sobol_points_with"):
        single = "halton_point" if fn == "halton_points" else "sobol_point"
        return [q for index in range(call.n, call.n + call.a)
                for q in fractions(single, call._replace(n=index, a=0))]
    if "sobol" in fn:
        return sobol_fractions(fn, call)
    if "lattice" in fn:
        return lattice_fractions(fn, call)
    return radical_fractions(fn, call)


def next_float(value: float, kind: str) -> float:
    """Return the next positive IEEE float using its encoding, including zero."""
    fmt, integer = (">f", ">I") if kind == "f32" else (">d", ">Q")
    bits = struct.unpack(integer, struct.pack(fmt, value))[0]
    return struct.unpack(fmt, struct.pack(integer, bits + 1))[0]


def prior_indices() -> set[str]:
    """Collect existing fixture indices so every streamed call must be fresh."""
    indices = set()
    for folder in ("fixtures", "data"):
        for path in (ROOT / "tests" / folder).glob("*.tsv"):
            rows = [line.split("\t") for line in path.read_text().splitlines()
                    if line and not line.startswith("#")]
            if rows:
                for column, name in enumerate(rows[0]):
                    if name in ("n", "i"):
                        indices.update(row[column] for row in rows[1:])
    return indices


def main() -> None:
    """Validate both inequalities and sample counts; fail on either wrong neighbor."""
    old_indices = prior_indices()
    counts: dict[tuple[str, str], int] = {}
    seen = set()
    for line in sys.stdin:
        fn, kind, n, a, b, dim, inp, weights, values = line.rstrip().split("\t")
        assert n not in old_indices, ("prior fixture index", fn, n)
        key = (fn, kind, n)
        assert key not in seen, ("duplicate sample", key)
        seen.add(key)
        g = [] if inp == "-" else [int(v) for v in inp.split(",")]
        shifts = [] if weights == "-" else [float(v) for v in weights.split(",")]
        exact = fractions(fn, Call(int(n), int(a), int(b), int(dim), g, shifts))
        observed = [float(v) for v in values.split(",")]
        assert len(observed) == len(exact), line
        for value, q in zip(observed, exact, strict=True):
            assert 0 <= value < 1, line
            assert Fraction(value) <= q < Fraction(next_float(value, kind)), (line, q)
        counts[fn, kind] = counts.get((fn, kind), 0) + 1
    assert len(counts) == 44, counts
    assert all(n == 1000 for n in counts.values()), counts
    print("exact bounds: 22 point functions x 2 types x 1000 fresh calls passed")


if __name__ == "__main__":
    main()
