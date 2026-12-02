"""Generate exact uniform digit permutation references, independently checked with numpy."""

import argparse
import sys
from functools import cache
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import mpmath
import numpy as np
import oracle
import scipy

INDICES = (*range(21), (1 << 32) + 1, (1 << 64) - 1)
SEEDS = (0, 1, 1 << 63)
COLUMNS = "function\tcase\tn\tdim\ta\tb\tj\to\texact\tulps\tx\terror"


@cache
def permutation(base: int, seed: int, position: int) -> tuple[int, ...]:
    """Route O: Fisher-Yates using exact Python integers."""
    table = list(range(base))
    s = oracle.mix64(seed ^ oracle.mix64(position))
    for t in range(base - 1, 0, -1):
        r = (oracle.mix64(s ^ t) * (t + 1)) >> 64
        table[t], table[r] = table[r], table[t]
    assert sorted(table) == list(range(base))
    return tuple(table)


def numpy_mix(x: np.uint64) -> np.uint64:
    """Route X hash, with numpy uint64 wraparound arithmetic."""
    with np.errstate(over="ignore"):
        z = x + np.uint64(0x9E3779B97F4A7C15)
        z = (z ^ (z >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
        z = (z ^ (z >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
    return z ^ (z >> np.uint64(31))


@cache
def numpy_permutation(base: int, seed: int, position: int) -> tuple[int, ...]:
    """Route X: uint64 shuffle, computing the high product from 32-bit halves."""
    table = np.arange(base, dtype=np.uint64)
    s = numpy_mix(np.uint64(seed) ^ numpy_mix(np.uint64(position)))
    for t in range(base - 1, 0, -1):
        h, k = numpy_mix(s ^ np.uint64(t)), np.uint64(t + 1)
        low = ((h & np.uint64(0xFFFFFFFF)) * k) >> np.uint64(32)
        r = int(((h >> np.uint64(32)) * k + low) >> np.uint64(32))
        table[t], table[r] = table[r], table[t]
    return tuple(int(v) for v in table)


def exact(n: int, base: int, seed: int) -> tuple[int, int]:
    """Build route O's numerator, and independently sum route X's weighted digits."""
    count = oracle.scramble_digits(base)
    num, index, x_num = 0, np.uint64(n), 0
    for i in range(count):
        n, digit = divmod(n, base)
        num = num * base + permutation(base, seed, i)[digit]
        x_digit = numpy_permutation(base, seed, i)[int(index % np.uint64(base))]
        x_num += x_digit * base ** (count - 1 - i)
        index //= np.uint64(base)
    assert num == x_num
    return num, base**count


def numpy_truncate(num: int, den: int, kind: str) -> float:
    """Round with numpy, then step down if the result exceeds the exact fraction."""
    value = np.float64(num / den) if kind == "f64" else np.float32(num / den)
    p, q = float(value).as_integer_ratio()
    if p * den > num * q:
        value = np.nextafter(value, type(value)(0))
    return float(value)


def main() -> None:
    """Write both float widths with versioned headers and eight invalid-input rows."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    cases = [("permuted_radical_inverse", n, 1, b, seed)
             for b in (2, 3, 5, 7, 13, 251) for seed in SEEDS for n in INDICES]
    cases += [("permuted_halton_point", n, dim, 0, seed)
              for dim in (1, 2, 10, 54) for seed in SEEDS for n in INDICES]
    tables: dict[str, list[str]] = {"f64": [], "f32": []}
    for function, n, dim, base, seed in cases:
        for j in range(dim):
            b = base or oracle.PRIMES[j]
            key = seed if base else oracle.dimension_seed(seed, j)
            if not base:
                x_key = int(numpy_mix(np.uint64(seed) ^ numpy_mix(np.uint64(j + 1))))
                assert key == x_key
            num, den = exact(n, b, key)
            for kind, table in tables.items():
                o, x = oracle.truncate(num, den, kind), numpy_truncate(num, den, kind)
                assert o == x
                fields = (function, "-", n, dim, base, seed, j, repr(o),
                          f"{num}/{den}", 0, repr(x), "-")
                table.append("\t".join(map(str, fields)))
    for base, dim in ((0, 1), (1, 1), (4, 1), (253, 1), (257, 1), ((1 << 32) - 1, 1),
                      (2, 0), (2, 55)):
        function = "permuted_radical_inverse" if dim == 1 else "permuted_halton_point"
        error = "invalid:base" if dim == 1 else "invalid:out"
        fields = (function, "-", 5, dim, base, 1, "-", "-", "-", 0, "-", error)
        for table in tables.values():
            table.append("\t".join(map(str, fields)))
    header = (
        (f"generator: tools/oracle/gen_permuted_halton.py 1.0; python {sys.version.split()[0]}; "
        f"mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; date {args.date}"),
        "a: base (coordinate function); b: seed; dim: output length; j: coordinate",
        "o: exact integer route O truncated to target; exact: num/den; ulps 0: bit for bit",
        "x: independent numpy uint64 route X, truncated to target; must equal o bit for bit",
        "P: every position is a bijection; every value is in [0, 1); errors: invalid:<name>",
    )
    out = Path(__file__).resolve().parents[2] / "tests" / "data"
    for kind, table in tables.items():
        suffix = "" if kind == "f64" else "_f32"
        lines = [*(f"# {line}" for line in header), COLUMNS, *table]
        (out / f"permuted_halton{suffix}.tsv").write_text("\n".join(lines) + "\n")
        sys.stdout.write(f"{kind}: {len(table)} rows\n")


if __name__ == "__main__":
    main()
