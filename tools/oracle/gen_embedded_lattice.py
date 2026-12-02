"""Generate embedded lattice references from exact fractions and a NumPy mirror."""

import argparse
import math
import platform
from fractions import Fraction
from importlib.metadata import version
from pathlib import Path

import numpy as np


def references(i: int, m: int, g: int, bits: int) -> tuple[int, float, float]:
    """Compare string reversal and integer fractions with NumPy bit arithmetic."""
    modulus = 1 << m
    k = int(f"{i % modulus:0{m}b}"[::-1], 2)
    numerator = k * (g % modulus) % modulus
    fraction = Fraction(numerator, modulus)
    drop = max(0, numerator.bit_length() - (53 if bits == 64 else 24))
    exact = math.ldexp(float((numerator >> drop) << drop), -m)
    assert Fraction(exact) <= fraction
    reverse, index = np.uint64(0), np.uint64(i)
    for _ in range(m):
        reverse = (reverse << np.uint64(1)) | (index & np.uint64(1))
        index >>= np.uint64(1)
    with np.errstate(over="ignore"):
        other = (reverse * np.uint64(g)) & np.uint64(modulus - 1)
    dtype = np.float64 if bits == 64 else np.float32
    value = dtype(other) / dtype(modulus)
    if Fraction(float(value)) > Fraction(int(other), modulus):
        value = np.nextafter(value, dtype(0))
    mirror = float(value)
    assert int(other) == numerator
    assert exact.hex() == mirror.hex()
    return numerator, exact, mirror


def dataset(bits: int) -> list[str]:
    """Cover all requested exponents, indices, dimensions, and validation errors."""
    data = []
    generators = [1, 3, 0, 2, (1 << 64) - 1, 1 << 63, 123456789, (1 << 63) + 7]
    for m in (1, 2, 5, 10, 20, 32, 63):
        for i in (*range(34), (1 << 40) + 7, (1 << 64) - 1):
            for dim in range(1, 9):
                vector = ",".join(map(str, generators[:dim]))
                for j, g in enumerate(generators[:dim]):
                    num, exact, mirror = references(i, m, g, bits)
                    data.append(f"embedded_lattice_point\t{i}\t{m}\t{vector}\t{dim}"
                                f"\tpoint\t{j}\t{exact:.17g}\t{mirror:.17g}\t{num}\t0")
    errors = [(0, "1", 1, "m_max"), (64, "1", 1, "m_max"),
              (4294967295, "-", 0, "m_max"), (0, "1,3", 0, "m_max"),
              (1, "1", 0, "out"), (63, "-", 0, "out"),
              (5, "-", 1, "generator"), (63, "1,3", 1, "generator")]
    data.extend(f"embedded_lattice_point\t0\t{m}\t{g}\t{dim}\terror\t0\t{name}\t-\t-\t0"
                for m, g, dim, name in errors)
    return data


def main() -> None:
    """Write typed data with provenance and an exact, zero-ULP comparison rule."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    for bits in (64, 32):
        data = dataset(bits)
        header = (f"# generator tools/oracle/gen_embedded_lattice.py version 1; date {args.date}\n"
                  f"# Python {platform.python_version()}; numpy {np.__version__}; "
                  f"mpmath {version('mpmath')}; scipy {version('scipy')}\n"
                  f"# bits {bits}; rows {len(data)}\n"
                  "# bound: ulps 0; o (exact fraction truncated) and x (NumPy) equal bits\n"
                  "# numerator is the exact integer API output; error o names the invalid input\n"
                  "function\ti\tm_max\tgenerator\tdim\tvariant\tj\to\tx\tnumerator\tulps\n")
        name = "embedded_lattice.tsv" if bits == 64 else "embedded_lattice_f32.tsv"
        (root / name).write_text(header + "\n".join(data) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
