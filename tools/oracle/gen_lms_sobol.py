"""Make tests/data/lms_sobol.tsv and lms_sobol_f32.tsv (digital shift and LMS Sobol points).

Run from the repository root with the oracle Python:
python -I tools/oracle/gen_lms_sobol.py --date YYYY-MM-DD
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import mpmath
import numpy as np
import oracle
import scipy

VERSION = "1.0"
U64_MAX = (1 << 64) - 1
MASK = U64_MAX
DIMS = (1, 2, 5)
LARGE_DIM = 250
SEEDS = (0, 12345, U64_MAX)
POWERS = (2, 3, 4, 8, 16, 31, 32, 33, 52, 53, 62, 63)
LARGE_INDICES = (1, 1 << 32, U64_MAX)
NEAR_POWERS = {(1 << k) + d for k in POWERS for d in (-1, 0, 1)}
INDICES = sorted({0, 1, 2, U64_MAX - 1, U64_MAX} | NEAR_POWERS)
ERRORS = (0, 1001, 2000)
FUNCTIONS = ("digital_shift_sobol_point", "lms_sobol_point_u64", "lms_sobol_point")
COLUMNS = ("function", "case", "n", "dim", "a", "b", "j", "o", "exact", "ulps", "x", "error")
RULES = (
    "one row per output coordinate j; error rows have j '-' and the error 'invalid:<name>'",
    "arguments: n (index), dim (the length of out), a (seed); case and b: not used",
    "x_j = Sobol coordinate j of point n; s = dimension_seed(seed, j); shift = mix64(s)",
    ("digital shift: y = x_j ^ shift; LMS: bit r (from the top) of y is bit r of x_j XOR "
     "parity(x_j & w_r), w_r = mix64(s ^ mix64(r + 1)) & (the r leading bits), then y ^= shift"),
    "o: u64 rows: the integer; float rows: the largest value of the type not above y / 2^64",
    "exact: num/den of a float row (route O, Python integers); '-' for u64 and error rows",
    "ulps 0: route O check y == o bit for bit; route P check: 0 <= y < 1",
    "x (route X, 64 x 64 GF(2) matrix in numpy, product mod 2): u64 rows: equal to o",
    "x of float rows: the numpy integer over 2^64 as f64; |y - x| <= 2 eps of the type",
)


def top(r: int) -> int:
    """Return the r leading bits of a 64-bit word; 0 for r = 0."""
    return (MASK << (64 - r)) & MASK if r else 0


def shift_value(x: int, s: int) -> int:
    """Route O: the digital shift (Python integers)."""
    return x ^ oracle.mix64(s)


def lms_value(x: int, s: int) -> int:
    """Route O: linear matrix scrambling and shift (Python integers)."""
    y = 0
    for r in range(64):
        w = oracle.mix64(s ^ oracle.mix64(r + 1)) & top(r)
        bit = ((x >> (63 - r)) & 1) ^ ((x & w).bit_count() & 1)
        y |= bit << (63 - r)
    return y ^ oracle.mix64(s)


def matrix_value(x: int, s: int) -> int:
    """Route X: an explicit 64 x 64 GF(2) matrix times the bit vector, mod 2."""
    matrix = np.zeros((64, 64), dtype=np.uint8)
    for r in range(64):
        w = oracle.mix64(s ^ oracle.mix64(r + 1)) & top(r)
        matrix[r, r] = 1
        for c in range(r):
            matrix[r, c] ^= (w >> (63 - c)) & 1
    vector = np.array([(x >> (63 - c)) & 1 for c in range(64)], dtype=np.uint8)
    product = (matrix.astype(np.int64) @ vector.astype(np.int64)) % 2
    y = 0
    for r in range(64):
        y |= int(product[r]) << (63 - r)
    return y ^ oracle.mix64(s)


def values(function: str, n: int, dim: int, seed: int) -> list[int]:
    """Return the values of one point; routes O and X must agree for the LMS."""
    out = []
    for j in range(dim):
        x = oracle.sobol_u64(n, j)
        s = oracle.dimension_seed(seed, j)
        if function == "digital_shift_sobol_point":
            out.append(shift_value(x, s))
            continue
        v = lms_value(x, s)
        if v != matrix_value(x, s):
            message = f"routes O and X differ: n={n} dim={dim} seed={seed} j={j}"
            raise RuntimeError(message)
        out.append(v)
    return out


def row(function: str, key: tuple, tail: tuple) -> tuple:
    """One row; key is (n, dim, seed), tail is (j, o, exact, x, error)."""
    n, dim, seed = key
    j, value, exact, x, error = tail
    return (function, "-", n, dim, seed, "-", j, value, exact, 0, x, error)


def rows() -> tuple[list, list]:
    """Build the rows of the f64 file and of the f32 file."""
    f64_rows, f32_rows = [], []
    cases = [(n, dim, seed) for seed in SEEDS for dim in DIMS for n in INDICES]
    cases += [(n, LARGE_DIM, seed) for seed in SEEDS for n in LARGE_INDICES]
    for key in cases:
        n, dim, seed = key
        for function in FUNCTIONS:
            vals = values(function, n, dim, seed)
            for j, v in enumerate(vals):
                if function == "lms_sobol_point_u64":
                    f64_rows.append(row(function, key, (j, v, "-", v, "-")))
                    continue
                x = repr(float(np.uint64(v)) / 2.0**64)
                for target, kind in ((f64_rows, "f64"), (f32_rows, "f32")):
                    y = repr(oracle.unit_from_u64(v, kind))
                    target.append(row(function, key, (j, y, f"{v}/{1 << 64}", x, "-")))
    for dim in ERRORS:
        tail = ("-", "-", "-", "-", "invalid:out")
        key = (5, dim, 1)
        for function in FUNCTIONS:
            f64_rows.append(row(function, key, tail))
            if function != "lms_sobol_point_u64":
                f32_rows.append(row(function, key, tail))
    return f64_rows, f32_rows


def write(path: Path, header: tuple, table: list) -> None:
    """Write the '#' lines, the column header and the rows."""
    lines = [f"# {text}" for text in (*header, *RULES)]
    lines.append("\t".join(COLUMNS))
    lines += ["\t".join(str(v) for v in r) for r in table]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Write both files under tests/data."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    out = Path(__file__).resolve().parents[2] / "tests" / "data"
    out.mkdir(parents=True, exist_ok=True)
    generator = (f"generator: tools/oracle/gen_lms_sobol.py {VERSION}; "
                 f"python {sys.version.split()[0]}; "
                 f"mpmath {mpmath.__version__}; numpy {np.__version__}; "
                 f"scipy {scipy.__version__}; date {args.date}")
    f64_rows, f32_rows = rows()
    for name, title, table in (("lms_sobol.tsv", "u64 and f64", f64_rows),
                               ("lms_sobol_f32.tsv", "f32", f32_rows)):
        described = f"file: {title} digital shift and LMS Sobol points; {len(table)} rows"
        write(out / name, (generator, described), table)
        sys.stdout.write(f"{name}: {len(table)} rows\n")


if __name__ == "__main__":
    main()
