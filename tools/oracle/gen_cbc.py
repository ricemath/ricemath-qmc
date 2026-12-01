"""Generate CBC references from exact integer products and an independent numpy mirror."""

import argparse
import math
import platform
from fractions import Fraction
from pathlib import Path

import mpmath
import numpy as np
import scipy


def exact_cbc(n: int, weights: list[Fraction]) -> tuple[list[int], list[Fraction], bool]:
    """Keep rational products as integer numerators over a common denominator."""
    q = [n * n - 6 * r * (n - r) for r in range(n)]
    products, denominator, vector, errors = [1] * n, 1, [], []
    near = False
    for weight in weights:
        scores = {z: sum(p * q[k * z % n] for k, p in enumerate(products))
                  for z in range(1, n) if math.gcd(z, n) == 1}
        best = min(scores, key=lambda z: (scores[z], z)) if vector and weight else 1
        distinct = sorted(set(scores.values()))
        if len(distinct) > 1:
            near |= (distinct[1] - distinct[0]) <= Fraction(1, 10**9) * max(
                abs(distinct[0]), denominator * n * n)
        vector.append(best)
        products = [p * (weight.denominator * n * n + weight.numerator * q[k * best % n])
                    for k, p in enumerate(products)]
        denominator *= weight.denominator * n * n
        errors.append(Fraction(sum(products), denominator * n) - 1)
    return vector, errors, near


def mirror(n: int, weights: list[Fraction], bits: int) -> tuple[list[int], list[float]]:
    """Evaluate floating CBC with numpy arrays, independently of integer products."""
    dtype = np.float64 if bits == 64 else np.float32
    r = np.arange(n, dtype=np.int64)
    q = (n * n - 6 * r * (n - r)).astype(dtype) / dtype(n * n)
    products, vector, errors = np.ones(n, dtype=dtype), [], []
    ranking = np.ones(n, dtype=np.float64)
    q64 = (n * n - 6 * r * (n - r)).astype(np.float64) / (n * n)
    for weight in weights:
        best, minimum = 1, math.inf
        if vector and weight:
            for z in range(1, n // 2 + 1):
                if math.gcd(z, n) != 1:
                    continue
                terms = ranking * q64[(r * z) % n]
                score = float(np.sum(terms))
                if score < minimum - 32 * np.finfo(np.float64).eps * float(np.sum(np.abs(terms))):
                    best, minimum = z, score
        vector.append(best)
        ranking *= 1 + float(dtype(float(weight))) * q64[(r * best) % n]
        products *= dtype(1) + dtype(float(weight)) * q[(r * best) % n]
        errors.append(float(np.cumsum(products, dtype=dtype)[-1] / dtype(n) - dtype(1)))
    return vector, errors


def rows(n: int, weights: list[Fraction], bits: int) -> list[str]:
    """Cross-check vectors and derive criterion bounds solely from the mirrors."""
    vector, exact, near = exact_cbc(n, weights)
    if near:
        return []
    other, errors = mirror(n, weights, bits)
    if vector != other:
        msg = f"CBC vector mismatch: n={n}, bits={bits}, exact={vector}, numpy={other}"
        raise ValueError(msg)
    result = []
    for dim, value in enumerate(exact, 1):
        text = ",".join(str(float(w)) for w in weights[:dim])
        prefix = f"cbc_generator\t{n}\t{text}"
        result.extend(f"{prefix}\tz\t{j}\t{z}\t0\t1" for j, z in enumerate(vector[:dim]))
        scale = max(1.0, abs(float(value)))
        k = max(16, math.ceil(abs(errors[dim - 1] - float(value)) /
                             (float(np.finfo(np.float64 if bits == 64 else np.float32).eps)
                              * scale)) + 8)
        result.append(f"{prefix}\te2\t0\t{float(value):.17g}\t{k}\t{scale:.17g}")
    return result


def main() -> None:
    """Write both typed datasets with provenance, counts, errors and bound rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    for bits in (64, 32):
        data, dropped = [], 0
        for n in (2, 3, 31, 64, 127, 251, 1024, 1021):
            for weights in ([Fraction(1)] * 12, [Fraction(1, j * j) for j in range(1, 13)],
                            [Fraction(9, 10) ** j for j in range(1, 13)]):
                case = rows(n, weights, bits)
                dropped += not case
                data.extend(case)
        data.extend(f"cbc_generator\t{n}\t{w}\terror\t0\t{name}\t0\t1"
                    for n, w, name in ((0, "1", "n_points"), (1, "1", "n_points"),
                                       (1048577, "1", "n_points"), (2, "-1", "weights"),
                                       (2, "nan", "weights"), (2, "inf", "weights")))
        header = (f"# generator tools/oracle/gen_cbc.py version 1; date {args.date}\n"
                  f"# Python {platform.python_version()}; numpy {np.__version__}; "
                  f"mpmath {mpmath.__version__}; scipy {scipy.__version__}\n"
                  f"# bits {bits}; dropped near-tie cases {dropped}; rows {len(data)}\n"
                  "# bound: abs(actual-o) <= k * epsilon * scale; k >= 16 from numpy mirror\n"
                  "# near tie: distinct best scores within 1e-9 relative; exact ties keep smallest z\n"
                  "function\tn_points\tweights\tvariant\tj\to\tk\tscale\n")
        (root / ("cbc.tsv" if bits == 64 else "cbc_f32.tsv")).write_text(
            header + "\n".join(data) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
