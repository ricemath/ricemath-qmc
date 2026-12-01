"""Make tests/data/interlaced.tsv and interlaced_f32.tsv (digit-interlaced Sobol points).

Run from the repository root with the oracle Python:
python -I tools/oracle/gen_interlaced.py --date YYYY-MM-DD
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
ALPHAS = (1, 2, 3, 4)
DIMS = (1, 2, 5)
LARGE_DIM = 250
POWERS = (2, 3, 4, 8, 16, 31, 32, 33, 52, 53, 62, 63)
LARGE_INDICES = (1, 1 << 32, U64_MAX)
NEAR_POWERS = {(1 << k) + d for k in POWERS for d in (-1, 0, 1)}
INDICES = sorted({0, 1, 2, U64_MAX - 1, U64_MAX} | NEAR_POWERS)
ERRORS = ((0, 1, "alpha"), (5, 1, "alpha"), (0, 0, "alpha"), (1, 0, "out"), (4, 0, "out"),
          (1, 1001, "out"), (2, 501, "out"), (3, 334, "out"), (4, 251, "out"))
COLUMNS = ("function", "case", "n", "dim", "a", "b", "j", "o", "exact", "ulps", "x", "error")
RULES = (
    "one row per output coordinate j; error rows have j '-' and the error 'invalid:<name>'",
    "arguments: n (index), dim (the length of out), a (alpha); case and b: not used",
    "output coordinate j interlaces the Sobol coordinates j*alpha .. j*alpha+alpha-1 of point n",
    "bit b (0 = most significant) of component i goes to bit alpha*b+i; the top 64 bits are kept",
    "o: u64 rows: the integer; float rows: the largest value of the type not above o_u64 / 2^64",
    "exact: num/den of a float row (route O, Python integers); '-' for u64 and error rows",
    "ulps 0: route O check y == o bit for bit; route P check: 0 <= y < 1",
    "x (route X, numpy uint64 bit operations): u64 rows: equal to o",
    "x of float rows: the numpy integer over 2^64 as f64; |y - x| <= 2 eps of the type",
)


def exact_value(n: int, alpha: int, j: int) -> int:
    """Route O: interlace the binary digit strings of the components (Python integers)."""
    digits = [format(oracle.sobol_u64(n, j * alpha + i), "064b") for i in range(alpha)]
    merged = "".join("".join(column) for column in zip(*digits, strict=True))
    return int(merged[:64], 2)


def numpy_values(n: int, alpha: int, dim: int) -> list[int]:
    """Route X: the same values with numpy uint64 bit operations."""
    count = dim * alpha
    directions = np.array([oracle.sobol_v(c) for c in range(count)], dtype=np.uint64)
    chosen = np.array([(n >> k) & 1 for k in range(64)], dtype=bool)
    points = np.bitwise_xor.reduce(directions[:, chosen], axis=1).reshape(dim, alpha)
    result = np.zeros(dim, dtype=np.uint64)
    for position in range(64):
        bit, component = divmod(position, alpha)
        digit = (points[:, component] >> np.uint64(63 - bit)) & np.uint64(1)
        result |= digit << np.uint64(63 - position)
    return [int(v) for v in result]


def point(n: int, alpha: int, dim: int) -> list[int]:
    """Compute the values of one point and check both routes."""
    values = [exact_value(n, alpha, j) for j in range(dim)]
    if values != numpy_values(n, alpha, dim):
        message = f"routes O and X differ: n={n} alpha={alpha} dim={dim}"
        raise RuntimeError(message)
    return values


def row(function: str, key: tuple, tail: tuple) -> tuple:
    """One row; key is (n, dim, alpha), tail is (j, o, exact, x, error)."""
    n, dim, alpha = key
    j, value, exact, x, error = tail
    return (function, "-", n, dim, alpha, "-", j, value, exact, 0, x, error)


def rows() -> tuple[list, list]:
    """Build the rows of the f64 file and of the f32 file."""
    f64_rows, f32_rows = [], []
    cases = [(n, dim, alpha) for alpha in ALPHAS for dim in DIMS for n in INDICES]
    cases += [(n, LARGE_DIM, alpha) for alpha in ALPHAS for n in LARGE_INDICES]
    for key in cases:
        n, dim, alpha = key
        values = point(n, alpha, dim)
        f64_rows += [row("interlaced_sobol_point_u64", key, (j, v, "-", v, "-"))
                     for j, v in enumerate(values)]
        for j, v in enumerate(values):
            x = repr(float(np.uint64(v)) / 2.0**64)
            for target, kind in ((f64_rows, "f64"), (f32_rows, "f32")):
                y = repr(oracle.unit_from_u64(v, kind))
                target.append(row("interlaced_sobol_point", key, (j, y, f"{v}/{1 << 64}", x, "-")))
    for alpha, dim, name in ERRORS:
        tail = ("-", "-", "-", "-", f"invalid:{name}")
        f64_rows.append(row("interlaced_sobol_point_u64", (5, dim, alpha), tail))
        f64_rows.append(row("interlaced_sobol_point", (5, dim, alpha), tail))
        f32_rows.append(row("interlaced_sobol_point", (5, dim, alpha), tail))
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
    generator = (f"generator: tools/oracle/gen_interlaced.py {VERSION}; "
                 f"python {sys.version.split()[0]}; "
                 f"mpmath {mpmath.__version__}; numpy {np.__version__}; "
                 f"scipy {scipy.__version__}; date {args.date}")
    f64_rows, f32_rows = rows()
    for name, title, table in (("interlaced.tsv", "u64 and f64", f64_rows),
                               ("interlaced_f32.tsv", "f32", f32_rows)):
        described = f"file: {title} interlaced Sobol points; {len(table)} rows"
        write(out / name, (generator, described), table)
        sys.stdout.write(f"{name}: {len(table)} rows\n")


if __name__ == "__main__":
    main()
