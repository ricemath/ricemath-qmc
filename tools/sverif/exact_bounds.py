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

ROOT = Path(__file__).resolve().parents[2]


def definitions(name, env, prefix=False):
    """Load definitions without importing optional numerical packages."""
    text = (ROOT / "tools/oracle" / name).read_text()
    if prefix:
        text = text.split("# ---------------------------------------------------------------- Q9:")[0]
    nodes = ast.parse(text).body
    nodes = [n for n in nodes if isinstance(n, ast.FunctionDef)
             or (prefix and isinstance(n, ast.Assign))]
    for node in nodes:
        if isinstance(node, ast.FunctionDef):
            node.decorator_list = []
    future = ast.ImportFrom(module="__future__", names=[ast.alias(name="annotations")], level=0)
    tree = ast.fix_missing_locations(ast.Module(body=[future, *nodes], type_ignores=[]))
    types.FunctionType(compile(tree, name, "exec"), env)()
    return env


O = definitions("oracle.py", {"math": math, "Fraction": Fraction}, True)
oracle = types.SimpleNamespace(**O)
P = definitions("gen_permuted_halton.py", {"oracle": oracle})
L = definitions("gen_lms_sobol.py", {"oracle": oracle, "MASK": (1 << 64) - 1})
I = definitions("gen_interlaced.py", {"oracle": oracle})


def permuted(n, base, seed):
    """Accumulate exact permuted digits using the existing integer permutation oracle."""
    num = 0
    count = O["scramble_digits"](base)
    for position in range(count):
        n, digit = divmod(n, base)
        num = num * base + P["permutation"](base, seed, position)[digit]
    return Fraction(num, base ** count)


def fractions(fn, n, a, b, dim, g, shifts):
    """Return the mathematical fractions before truncation for one public call."""
    radical = lambda index, base: Fraction(*O["radical_inverse_exact"](index, base))
    fixed = lambda value: Fraction(value, 1 << 64)
    if fn == "unit_from_u64":
        return [fixed(n)]
    if fn == "van_der_corput":
        return [radical(n, 2)]
    if fn == "radical_inverse":
        return [radical(n, a)]
    if fn == "scrambled_radical_inverse":
        return [Fraction(*O["scrambled_radical_inverse_exact"](n, a, b))]
    if fn == "permuted_radical_inverse":
        return [permuted(n, a, b)]
    if fn == "owen_van_der_corput":
        return [fixed(O["owen_scramble_u64"](int(f"{n:064b}"[::-1], 2), a))]
    if fn == "hammersley_point":
        return [Fraction(n, a)] + [radical(n, p) for p in O["PRIMES"][:dim - 1]]
    if fn in ("halton_points", "sobol_points_with"):
        single = "halton_point" if fn == "halton_points" else "sobol_point"
        return [q for index in range(n, n + a)
                for q in fractions(single, index, 0, 0, dim, [], [])]
    if fn in ("halton_point", "leaped_halton_point"):
        return [radical(n * a if fn.startswith("leaped") else n, p)
                for p in O["PRIMES"][:dim]]
    if fn in ("scrambled_halton_point", "permuted_halton_point"):
        return [(Fraction(*O["scrambled_radical_inverse_exact"](n, p, O["dimension_seed"](a, j)))
                 if fn.startswith("scrambled") else permuted(n, p, O["dimension_seed"](a, j)))
                for j, p in enumerate(O["PRIMES"][:dim])]
    if fn == "lattice_point":
        return [Fraction(*O["lattice_exact"](n, a, v)) for v in g]
    if fn == "shifted_lattice_point":
        return [Fraction(*O["shifted_lattice_exact"](n, a, v, s))
                for v, s in zip(g, shifts, strict=True)]
    if fn == "embedded_lattice_point":
        k = int(f"{n % (1 << a):0{a}b}"[::-1], 2)
        return [Fraction((k * v) % (1 << a), 1 << a) for v in g]
    result = []
    for j in range(dim):
        x = O["sobol_u64"](n, j)
        seed = O["dimension_seed"](a, j)
        if fn == "owen_sobol_point":
            x = O["owen_scramble_u64"](x, seed)
        elif fn == "digital_shift_sobol_point":
            x ^= O["mix64"](seed)
        elif fn == "lms_sobol_point":
            x = L["lms_value"](x, seed)
        elif fn == "interlaced_sobol_point":
            x = I["exact_value"](n, a, j)
        else:
            assert fn in ("sobol_point", "sobol_point_with"), fn
        result.append(fixed(x))
    return result


def next_float(value, kind):
    """Return the next positive IEEE float using its encoding, including zero."""
    fmt, integer = (">f", ">I") if kind == "f32" else (">d", ">Q")
    bits = struct.unpack(integer, struct.pack(fmt, value))[0]
    return struct.unpack(fmt, struct.pack(integer, bits + 1))[0]


def main():
    """Validate both inequalities and sample counts; fail on either wrong neighbor."""
    old_indices = set()
    for folder in ("fixtures", "data"):
        for path in (ROOT / "tests" / folder).glob("*.tsv"):
            rows = [line.split("\t") for line in path.read_text().splitlines()
                    if line and not line.startswith("#")]
            if rows:
                for column, name in enumerate(rows[0]):
                    if name in ("n", "i"):
                        old_indices.update(row[column] for row in rows[1:])
    counts = {}
    seen = set()
    for line in sys.stdin:
        fn, kind, n, a, b, dim, inp, weights, values = line.rstrip().split("\t")
        assert n not in old_indices, ("prior fixture index", fn, n)
        key = (fn, kind, n)
        assert key not in seen, ("duplicate sample", key)
        seen.add(key)
        parse = lambda s, convert: [] if s == "-" else list(map(convert, s.split(",")))
        exact = fractions(fn, int(n), int(a), int(b), int(dim), parse(inp, int), parse(weights, float))
        observed = parse(values, float)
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
