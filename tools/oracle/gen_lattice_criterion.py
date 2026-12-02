"""Generate exact and NumPy-mirror rows for the rank-1 lattice criterion."""
import argparse
import math
import platform
from fractions import Fraction
from pathlib import Path

import mpmath
import numpy as np
import scipy


def evaluate(n: int, vector: list[int], weights: list[Fraction]) -> tuple[Fraction, list[float]]:
    """Return the exact criterion and products for an integer lattice vector."""
    q = [Fraction(n*n - 6*r*(n-r), n*n) for r in range(n)]
    products = []
    total = Fraction(0)
    for k in range(n):
        p = Fraction(1)
        for g, w in zip(vector, weights, strict=True):
            p *= 1 + w*q[(k*(g % n)) % n]
        products.append(float(p))
        total += p
    return total / n - 1, products


def main() -> None:
    """Write f32 and f64 oracle rows with independent float bounds."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    vectors = [(n, [pow(a, j, n) for j in range(d)]) for n in (2, 31, 64, 1021, 4096)
               for d in (1, 2, 5, 20) for a in (1, 3)]
    rows = {32: [], 64: []}
    for n, original_vector in vectors:
        for d in (1, 2, 5, 20):
            if d > len(original_vector):
                continue
            vector = original_vector[:d]
            for ws in ([Fraction(1)]*d, [Fraction(1, j*j) for j in range(1, d+1)],
                       [Fraction(9, 10)**j for j in range(1, d+1)]):
                exact, exact_products = evaluate(n, vector, ws)
                r = np.arange(n, dtype=np.int64)
                q = (n*n - 6*r*(n-r)).astype(np.float64)/(n*n)
                prod = np.ones(n, dtype=np.float64)
                for g, w in zip(vector, ws, strict=True):
                    prod *= 1.0 + float(w)*q[(r*(g % n)) % n]
                mirror = float(np.sum(prod, dtype=np.float64)/n - 1.0)
                scale = max(1.0, float(np.sum(np.abs(exact_products), dtype=np.float64)/n))
                for bits in (32, 64):
                    eps = np.finfo(np.float32 if bits == 32 else np.float64).eps
                    k = max(256, math.ceil(abs(mirror-float(exact))/(eps*scale))+8)
                    vals = ",".join(str(g) for g in vector)
                    weight_text = ",".join(str(float(w)) for w in ws)
                    row = (f"lattice_criterion\t{n}\t{vals}\t{weight_text}\te2\t"
                           f"{float(exact):.17g}\t{k}\t{scale:.17g}")
                    rows[bits].append(row)
    for bits in (32, 64):
        for n, v, w, name in ((1, "1", "1", "n_points"), (1048577, "1", "1", "n_points"),
                               (2, "", "", "generator"),
                               (2, "1,2", "1", "weights"),
                               (2, "1", "-1", "weights"), (2, "1", "nan", "weights")):
            rows[bits].append(f"lattice_criterion\t{n}\t{v}\t{w}\terror\t{name}\t0\t1")
        out = root / ("lattice_criterion.tsv" if bits == 64 else "lattice_criterion_f32.tsv")
        header = (
            f"# generator tools/oracle/gen_lattice_criterion.py version 1; date {args.date}\n"
            f"# Python {platform.python_version()}; numpy {np.__version__}; "
            f"mpmath {mpmath.__version__}; scipy {scipy.__version__}\n"
            f"# bits {bits}; rows {len(rows[bits])}\n"
            "# bound: abs(actual-o) <= k * epsilon * scale; "
            "k >= 256 from NumPy mirror and ordered sum allowance\n"
            "function\tn_points\tgenerator\tweights\tvariant\to\tk\tscale\n"
        )
        out.write_text(header + "\n".join(rows[bits]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
