"""Generate product-weighted discrepancies from exact represented-input fractions."""

import argparse
import math
import platform
import runpy
from fractions import Fraction as Q
from importlib.metadata import version
from pathlib import Path

import numpy as np

ORACLE = runpy.run_path(str(Path(__file__).with_name("oracle.py")))
FUNCTIONS = ("weighted_l2_star_discrepancy_squared", "weighted_centered_discrepancy_squared")

def points(name, n, dim, kind):
    """Generate independently of Rust, including exact binary uniform coordinates."""
    result, seed = [], 42
    for i in range(n):
        if name in {"halton", "sobol"}:
            row = ORACLE[f"{name}_point"](i, dim, kind)
        elif name == "corners":
            row = [float(i % 2)] * dim
        else:
            row = []
            for _ in range(dim):
                seed = (seed * 1664525 + 1013904223) % (1 << 32)
                row.append((seed >> 16) / 65536)
        result.append(row)
    return result

def exact(p, w, centered):
    """Route O: integer products of rational factors, with unordered pair summation."""
    p, w = [[Q(x) for x in row] for row in p], [Q(g) for g in w]
    n = len(p)
    def product(factors):
        factors = list(factors)
        return Q(math.prod(x.numerator for x in factors), math.prod(x.denominator for x in factors))
    t = product(1 + g / (12 if centered else 3) for g in w)
    s1 = sum(product(1 + g * ((abs(x - Q(1, 2)) - abs(x - Q(1, 2)) ** 2) / 2
                             if centered else (1 - x * x) / 2)
                     for x, g in zip(row, w, strict=True)) for row in p)
    s2 = sum((1 if i == j else 2) * product(
        1 + g * ((abs(a - Q(1, 2)) + abs(b - Q(1, 2)) - abs(a - b)) / 2
                 if centered else 1 - max(a, b))
        for a, b, g in zip(p[i], p[j], w, strict=True))
        for i in range(n) for j in range(i, n))
    return t - 2 * s1 / n + s2 / (n * n)

def mirror(p, w, centered, dt):
    """Ordered expanded scalar formula, rounded after each operation in dt."""
    p, w = np.array(p, dtype=dt), np.array(w, dtype=dt)
    n, dim = p.shape
    u, a, b = np.abs(p - dt(0.5)), p[:, None, :], p[None, :, :]
    f = dt(1) + w * (u / dt(2) - u * u / dt(2) if centered else (dt(1) - p * p) / dt(2))
    h = dt(1) + w * ((np.abs(a - dt(0.5)) / dt(2) + np.abs(b - dt(0.5)) / dt(2)
                      - np.abs(a - b) / dt(2)) if centered else dt(1) - np.maximum(a, b))
    t = dt(1)
    for g in w:
        t = t * (dt(1) + g / dt(12 if centered else 3))
    s1 = np.cumsum(np.cumprod(f, axis=1, dtype=dt)[:, -1], dtype=dt)[-1]
    s2 = np.cumsum(np.cumprod(h, axis=2, dtype=dt).ravel()[dim - 1::dim], dtype=dt)[-1]
    return float((t - (dt(2) / dt(n)) * s1) + s2 / (dt(n) * dt(n)))

def projections(p, w, centered):
    """Route X: sum weighted projection discrepancies, never expanded products."""
    p = np.array(p, dtype=np.float64)
    n, dim = p.shape
    total = 0.0
    for mask in range(1, 1 << dim):
        cols = [j for j in range(dim) if mask & (1 << j)]
        q = p[:, cols]
        a, b = q[:, None, :], q[None, :, :]
        if centered:
            u = np.abs(q - 0.5)
            f, h = (u - u ** 2) / 2, (np.abs(a - 0.5) + np.abs(b - 0.5) - np.abs(a - b)) / 2
            d = 12.0 ** -len(cols) - 2 * np.prod(f, axis=1).sum() / n
        else:
            f, h = 1 - q ** 2, 1 - np.maximum(a, b)
            d = 3.0 ** -len(cols) - 2.0 ** (1 - len(cols)) * np.prod(f, axis=1).sum() / n
        d += np.prod(h, axis=2).sum() / (n * n)
        total += math.prod(w[j] for j in cols) * float(d)
    return total

def rows(kind):
    """Emit exact values, independent X values and measured error bounds."""
    dt = np.float32 if kind == "f32" else np.float64
    eps = float(np.finfo(dt).eps)
    result = ["function\tset\tn\tdim\tweights\to\tx\tk\tscale"]
    sets = [(s, n, d) for s in ("halton", "sobol", "uniform")
            for n in (1, 2, 7, 64) for d in (1, 2, 3, 5, 10)]
    sets += [("corners", n, d) for n in (1, 2, 7) for d in (1, 3)]
    for name, n, dim in sets:
        p = points(name, n, dim, kind)
        for label in ("one", "decay", "zero", "large"):
            w = [float(dt(1 / j ** 2 if label == "decay" else
                          {"one": 1, "zero": 0, "large": 16}[label])) for j in range(1, dim + 1)]
            for centered, function in enumerate(FUNCTIONS):
                o = exact(p, w, centered)
                y = mirror(p, w, centered, dt)
                scale = max(1.0, math.prod(1 + g for g in w))
                x = projections(p, w, centered) if dim <= 5 else mirror(p, w, centered, np.float64)
                assert abs(Q(x) - o) <= Q(256 * np.finfo(np.float64).eps * scale)
                k = max(16, math.ceil(4 * float(abs(Q(y) - o)) / (eps * scale)))
                result.append(f"{function}\t{name}\t{n}\t{dim}\t{label}\t{float(o):.17g}\t{x:.17g}\t{k}\t{scale:.17g}")
    errors = (("dim", "nan", 0, "nan", 1, 0, "dim"),
              ("empty", "0", 1, "0", 0, 0, "points"),
              ("odd", "0.5", 2, "0", 3, 0, "points"),
              ("point_nan", "nan", 1, "0", 1, 0, "points"),
              ("point_low", "-1", 1, "0", 1, 0, "points"),
              ("point_high", "inf", 1, "0", 1, 0, "points"),
              ("length", "0.5", 1, "nan", 1, 2, "weights"),
              ("negative", "0.5", 1, "-1", 1, 1, "weights"),
              ("nan", "0.5", 1, "nan", 1, 1, "weights"),
              ("infinity", "0.5", 1, "inf", 1, 1, "weights"))
    for f in FUNCTIONS:
        for e, x, d, g, np_, nw, name in errors:
            result.append(f"{f}\terror_{e}\t{x}\t{d}\t{g}\t{np_}\t{nw}\t{name}\t{'length' if e == 'length' else 'invalid'}")
    return result

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (f"# generator tools/oracle/gen_weighted_discrepancy.py version 1; date {args.date}\n"
              f"# Python {platform.python_version()}; mpmath {version('mpmath')}; "
              f"numpy {np.__version__}; scipy {version('scipy')}\n"
              "# O: exact fractions of represented inputs; X: projection sum for dim <= 5.\n"
              "# Higher dimensions: X column is float64 expanded mirror, not independent.\n"
              "# Error rows: function case coordinate dim weight point_length weight_length name variant.\n"
              "# Bound abs(y-o) <= k*epsilon(type)*scale; scale=max(1,prod(1+g)).\n"
              "# k=max(16,ceil(4*mirror_error/(epsilon*scale))); uniform LCG seed 42 high 16 bits.\n")
    for kind, suffix in (("f64", ""), ("f32", "_f32")):
        dest = Path(__file__).resolve().parents[2] / "tests" / "data" / f"weighted_discrepancy{suffix}.tsv"
        dest.write_text(header + "\n".join(rows(kind)) + "\n", encoding="utf-8")
