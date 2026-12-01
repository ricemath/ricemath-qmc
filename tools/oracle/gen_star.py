"""Generate star discrepancy references without calling the Rust crate."""

import argparse
import bisect
import platform
import runpy
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath
import numpy as np
import scipy

if TYPE_CHECKING:
    from numpy.typing import NDArray

ORACLE = runpy.run_path(str(Path(__file__).with_name("oracle.py")))
SETS = ("vdc", "halton", "sobol", "hammersley", "lattice", "equal", "zero")
VERSION = "1"


def points(name: str, n: int, dim: int, kind: str) -> list[list[float]]:
    """Rebuild the point sets from the independent point oracle."""
    result = []
    for i in range(n):
        if name == "vdc":
            row = [ORACLE["van_der_corput"](i, kind)] * dim
        elif name in {"halton", "sobol"}:
            row = ORACLE[f"{name}_point"](i, dim, kind)
        elif name == "hammersley":
            row = ORACLE["hammersley_point"](i, n, dim, kind)
        elif name == "lattice":
            row = ORACLE["lattice_point"](i, n, [1, 3][:dim], kind)
        else:
            row = [0.5 if name == "equal" else 0.0] * dim
        result.append(row)
    return result


def exact(pts: list[list[float]]) -> Fraction:
    """Evaluate all grid boxes with exact integer counts and rational volumes."""
    n, dim = len(pts), len(pts[0])
    ratios = [[Fraction(x) for x in p] for p in pts]
    if dim == 1:
        coordinates = sorted(p[0] for p in ratios)
        return max(max(Fraction(bisect.bisect_right(coordinates, a), n) - a,
                       a - Fraction(bisect.bisect_left(coordinates, a), n))
                   for a in {*coordinates, Fraction(1)})
    den = max(x.denominator for p in ratios for x in p)
    ints = [(int(p[0] * den), int(p[1] * den)) for p in ratios]
    xs, ys = (sorted({den} | {p[j] for p in ints}) for j in range(2))
    best = 0
    for a in xs:
        opened = sorted(y for x, y in ints if x < a)
        closed = sorted(y for x, y in ints if x <= a)
        for b in ys:
            volume = a * b * n
            best = max(best, bisect.bisect_right(closed, b) * den * den - volume,
                       volume - bisect.bisect_left(opened, b) * den * den)
    return Fraction(best, n * den * den)


def mirror(pts: list[list[float]], kind: str) -> float:
    """Brute-force NumPy counts and the specified float operation order."""
    dt = np.float32 if kind == "f32" else np.float64
    p = np.array(pts, dtype=dt)
    n, dim = p.shape
    count = dt(n)
    if dim == 1:
        ranks = np.arange(1, n + 1, dtype=dt)
        twice = count + count
        return float(dt(dt(1) / twice + np.max(np.abs(
            np.sort(p[:, 0]) - (ranks + ranks - dt(1)) / twice))))
    grids = [np.append(np.sort(p[:, j]), dt(1)) for j in range(2)]
    b = grids[1]
    best = dt(0)
    for a in grids[0]:
        opened = np.sum((p[:, 0, None] < a) & (p[:, 1, None] < b), axis=0)
        closed = np.sum((p[:, 0, None] <= a) & (p[:, 1, None] <= b), axis=0)
        volume = a * b
        gaps: NDArray[np.float64] = np.maximum(
            closed.astype(dt) / count - volume, volume - opened.astype(dt) / count)
        best = max(best, dt(np.max(gaps)))
    return float(best)


def rows(kind: str) -> list[str]:
    """Produce references and bounds measured from both NumPy mirrors."""
    result = ["function\tset\tn\to\tk\tscale"]
    eps = float(np.finfo(np.float32 if kind == "f32" else np.float64).eps)
    for dim in (1, 2):
        function = f"star_discrepancy_{dim}d"
        for name in SETS:
            for n in range(1, 129):
                pts = points(name, n, dim, kind)
                o = exact(pts)
                x, y = mirror(pts, "f64"), mirror(pts, kind)
                if dim == 1:
                    v = np.array(pts, dtype=np.float64)
                    cuts = np.append(v, 1.0)
                    x = float(np.max(np.maximum(np.sum(v <= cuts, axis=0) / n - cuts,
                                                cuts - np.sum(v < cuts, axis=0) / n)))
                assert abs(Fraction(x) - o) <= Fraction(16) * Fraction(np.finfo(float).eps)
                k = max(16, int(4 * float(abs(Fraction(y) - o)) / eps) + 1)
                result.append(f"{function}\t{name}\t{n}\t{float(o):.17g}\t{k}\t1")
        errors = ["empty", "nan", "low", "high", "infinity", "work"]
        if dim == 2:
            errors.append("odd")
        result.extend(f"{function}\terror_{error}\t0\t0\t0\t1" for error in errors)
    return result


def main() -> None:
    """Write reproducible data files for the requested generation date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (
        f"# generator tools/oracle/gen_star.py version {VERSION}; date {args.date}\n"
        f"# Python {platform.python_version()}; mpmath {mpmath.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}\n"
        "# Bound: abs(actual-o) <= k * epsilon(type) * scale; k >= 16.\n"
        "# O: exact rational grid; X: NumPy brute force, checked against O.\n"
        "# 2-D: max(closed/n-a*b, a*b-open/n); grid includes 1.\n"
    )
    directory = Path(__file__).resolve().parents[2] / "tests" / "data"
    directory.mkdir(exist_ok=True)
    for kind, filename in (("f64", "star.tsv"), ("f32", "star_f32.tsv")):
        (directory / filename).write_text(header + "\n".join(rows(kind)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
