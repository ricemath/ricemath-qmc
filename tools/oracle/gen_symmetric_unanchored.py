"""Generate symmetric and unanchored squared L2 references from represented inputs."""

import argparse
import math
import platform
import runpy
from fractions import Fraction
from pathlib import Path

import mpmath
import numpy as np
import scipy

ORACLE = runpy.run_path(str(Path(__file__).with_name("oracle.py")))
FUNCTIONS = ("symmetric_discrepancy_squared", "unanchored_discrepancy_squared")


def points(name: str, n: int, dim: int, kind: str) -> list[list[float]]:
    """Build points independently of the crate, with a fixed integer uniform seed."""
    result, seed = [], 42
    for i in range(n):
        if name in {"halton", "sobol"}:
            row = ORACLE[f"{name}_point"](i, dim, kind)
        elif name == "lattice":
            row = ORACLE["lattice_point"](i, n, list(range(1, 2 * dim, 2)), kind)
        elif name == "uniform":
            row = []
            for _ in range(dim):
                seed = (seed * 1664525 + 1013904223) % (1 << 32)
                row.append((seed >> 16) / 65536)
        else:
            row = [float(name == "one" or (name == "corners" and i % 2 == 1))] * dim
        result.append(row)
    return result


def exact(pts: list[list[float]]) -> tuple[Fraction, Fraction]:
    """Use common binary denominators and integer products, summing unordered pairs."""
    ratios = [[Fraction(x) for x in row] for row in pts]
    den = max(x.denominator for row in ratios for x in row)
    p = [[int(x * den) for x in row] for row in ratios]
    n, dim = len(p), len(p[0])
    s1 = sum(math.prod(den * den + 2 * x * den - 2 * x * x for x in row) for row in p)
    u1 = sum(math.prod(x * (den - x) for x in row) for row in p)
    s2 = u2 = 0
    for i, a in enumerate(p):
        for j in range(i, n):
            weight = 1 if i == j else 2
            s2 += weight * math.prod(den - abs(x - y) for x, y in zip(a, p[j], strict=True))
            u2 += weight * math.prod(min(x, y) * den - x * y
                                     for x, y in zip(a, p[j], strict=True))
    symmetric = Fraction(4, 3) ** dim - Fraction(2 * s1, n * den ** (2 * dim))
    unanchored = Fraction(1, 12) ** dim - Fraction(2 * u1, n * (2 * den * den) ** dim)
    return (symmetric + Fraction(2 ** dim * s2, n * n * den ** dim),
            unanchored + Fraction(u2, n * n * den ** (2 * dim)))


def cross(pts: list[list[float]]) -> tuple[float, float]:
    """Route X uses vectorized float64 kernels and NumPy reductions."""
    p = np.array(pts, dtype=np.float64)
    _n, dim = p.shape
    a, b = p[:, None, :], p[None, :, :]
    symmetric = ((4 / 3) ** dim - 2 * np.prod(1 + 2 * p * (1 - p), axis=1).mean()
                 + 2 ** dim * np.prod(1 - np.abs(a - b), axis=2).mean())
    unanchored = ((1 / 12) ** dim - np.prod(p * (1 - p), axis=1).mean() / 2 ** (dim - 1)
                  + np.prod(np.minimum(a, b) * (1 - np.maximum(a, b)), axis=2).mean())
    return float(symmetric), float(unanchored)


def mirror(pts: list[list[float]], kind: str) -> tuple[float, float]:
    """Measure the specified scalar order with cumulative products and sums in type."""
    dt = np.float32 if kind == "f32" else np.float64
    p = np.array(pts, dtype=dt)
    n, dim = p.shape
    a, b = p[:, None, :], p[None, :, :]
    kernels = ((dt(1) + dt(2) * p - dt(2) * p * p, dt(1) - np.abs(a - b)),
               (p * (dt(1) - p) / dt(2), np.minimum(a, b) - a * b))
    values = []
    for index, (f, g) in enumerate(kernels):
        t1, c2 = dt(1), dt(1)
        for _ in range(dim):
            t1 = t1 * dt(4 / 3 if index == 0 else 1 / 12)
            c2 = c2 * dt(2 if index == 0 else 1)
        s1 = np.cumsum(np.cumprod(f, axis=1, dtype=dt)[:, -1], dtype=dt)[-1]
        s2 = np.cumsum(np.cumprod(g, axis=2, dtype=dt)[:, :, -1].ravel(), dtype=dt)[-1]
        pair_term = ((c2 / (dt(n) * dt(n))) * s2 if index == 0
                     else s2 / (dt(n) * dt(n)))
        values.append(float((t1 - (dt(2) / dt(n)) * s1) + pair_term))
    return values[0], values[1]


def rows(kind: str) -> list[str]:
    """Generate all references, validate X against O, and measure Q9 bounds."""
    result = ["function\tset\tn\to\tk\tscale"]
    eps = float(np.finfo(np.float32 if kind == "f32" else np.float64).eps)
    sets = [(name, n, dim) for name in ("halton", "sobol", "lattice", "uniform")
            for n in (1, 2, 7, 64, 256) for dim in (1, 2, 3, 5, 10)]
    sets += [(name, n, dim) for name in ("zero", "one", "corners")
             for n in (1, 2, 7) for dim in (1, 2, 3, 5, 10)]
    for name, n, dim in sets:
        pts = points(name, n, dim, kind)
        references, checks, measured = exact(pts), cross(pts), mirror(pts, kind)
        for function, o, x, y in zip(FUNCTIONS, references, checks, measured, strict=True):
            scale = max(1.0, (4 / 3) ** dim) if function == FUNCTIONS[0] else 1.0
            assert abs(Fraction(x) - o) <= Fraction(64 * np.finfo(float).eps * scale)
            k = max(16, math.ceil(4 * float(abs(Fraction(y) - o)) / (eps * scale)))
            result.append(f"{function}\t{name}:{dim}\t{n}\t{float(o):.17g}\t{k}\t{scale:.17g}")
    errors = ("dim", "empty", "short", "odd", "nan", "low", "high", "infinity",
              "negative_infinity")
    result.extend(f"{function}\terror_{error}\t0\t0\t0\t1"
                  for function in FUNCTIONS for error in errors)
    return result


def main() -> None:
    """Write deterministic references with generator and dependency versions."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (
        f"# generator tools/oracle/gen_symmetric_unanchored.py version 1; date {args.date}\n"
        f"# Python {platform.python_version()}; mpmath {mpmath.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}\n"
        "# Bound: abs(actual-o) <= k * epsilon(type) * scale; k >= 16.\n"
        "# O: exact fractions on represented inputs; X: independent NumPy float64 kernels.\n"
        "# k: four times measured scalar-mirror error, at least 16; scale=max(1,(4/3)^dim)\n"
        "# for symmetric, 1 for unanchored. set=name:dim; uniform LCG seed=42, high 16 bits.\n"
    )
    directory = Path(__file__).resolve().parents[2] / "tests" / "data"
    for kind, suffix in (("f64", ""), ("f32", "_f32")):
        (directory / f"symmetric_unanchored{suffix}.tsv").write_text(
            header + "\n".join(rows(kind)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
