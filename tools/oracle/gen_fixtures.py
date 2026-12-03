"""Write the fixtures of tests/fixtures/, their MANIFEST and the tables of src/generated/.

Run from the repository root (needs mpmath, numpy and scipy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: the definitions of oracle.py in exact integer arithmetic, then the truncation rule
(design point Q2); the discrepancies in mpmath at 50 digits.
Route S: a second calculation of each value that does not use the route O code: the radical
inverse by digit strings and by the recursion phi(n) = (n mod b + phi(n div b)) / b; the digit
scrambling by a full permutation table; the nested scrambling and the Sobol points in numpy
uint64 (Sobol also in Gray-code order); the lattice points by Fraction; the discrepancies in
exact rational arithmetic with the symmetric double sum, and the L2-star discrepancy as the
integral of the local discrepancy (dimension 1 and 2). The run stops when O and S differ.
Route X: scipy.stats.qmc (Halton, Sobol, discrepancy) and Python float formulas: a coarse check.
Route P: the stratification and net properties, checked here on the route O values.
Nothing here calls the crate.
"""

from __future__ import annotations

import argparse
import hashlib
import heapq
import os
import sys
import warnings
from fractions import Fraction
from functools import partial
from importlib import import_module
from itertools import pairwise
from pathlib import Path
from typing import TYPE_CHECKING, Protocol, SupportsFloat

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator


def refresh_source_hashes() -> None:
    """Refresh only source hashes after nonnumeric generator maintenance.

    This standard-library mode preserves fixture data and generated tables. Full
    fixture generation still requires all scientific Python dependencies.
    """
    manifest = Path("tests") / "fixtures" / "MANIFEST"
    with Path(manifest).open(encoding="utf-8") as handle:
        lines = handle.readlines()
    for index, line in enumerate(lines):
        if line.startswith("#") or not line.strip():
            continue
        digest, rows, path = line.split()
        if path in {"tools/oracle/oracle.py", "tools/oracle/gen_fixtures.py"}:
            with Path(path).open("rb") as handle:
                digest = hashlib.sha256(handle.read()).hexdigest()
            lines[index] = f"{digest}  {rows}  {path}\n"
    with Path(manifest).open("w", encoding="utf-8", newline="\n") as handle:
        handle.writelines(lines)


if sys.argv[1:] == ["--refresh-source-hashes"]:
    refresh_source_hashes()
    sys.exit(0)


sys.path.insert(0, str(Path(__file__).absolute().parent))

np = import_module("numpy")
oracle = import_module("oracle")

mpmath = import_module("mpmath")
scipy = import_module("scipy")
qmc = import_module("scipy.stats.qmc")


Identity = tuple[str, str, int | str, int, int | str, int | str]
Rows = list[list[str | int]]
LatticeCase = tuple[str, int, list[int]]


class Grid(Protocol):
    """Describe an integer grid with an optional finite upper bound."""

    def __call__(self, values: list[int], maximum: int | None = None) -> list[int]:
        """Sample the values within the given bound."""
        ...


GENERATOR_VERSION = "1.0"
U64 = (1 << 64) - 1
TYPES = ["f64", "f32"]
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
DT = {"f64": np.float64, "f32": np.float32}
K_FLOOR = 16
X_DROP = {"f64": 2.0**-51, "f32": 2.0**-51}

INDICES = [
    0,
    1,
    2,
    3,
    4,
    5,
    7,
    8,
    9,
    10,
    15,
    16,
    17,
    100,
    255,
    256,
    1000,
    12345,
    65535,
    65536,
    2**31 - 1,
    2**32 - 1,
    2**32,
    2**53 - 1,
    2**53,
    2**53 + 1,
    2**63 - 1,
    2**63,
    U64 - 1,
    U64,
]
FEW = [0, 1, 2, 7, 100, 12345, 2**32 - 1, 2**53 + 1, 2**63, U64]
SEEDS = [0, 1, 0x0123456789ABCDEF]


def density_grid(values: list[int], maximum: int | None = None, density: int = 1) -> list[int]:
    """Keep the original integer grid and bisect gaps up to K times its size.

    A bounded finite domain saturates instead of repeating inputs. Singleton grids
    extend toward the domain boundaries; all arithmetic stays exact, even at u64::MAX.
    """
    if density == 1:
        return values
    if maximum is None:
        maximum = U64
    points = set(values)
    target = min(len(points) * density, maximum + 1)
    gaps = []
    edges = sorted(points | {-1, maximum + 1})
    for left, right in pairwise(edges):
        if right - left > 1:
            heapq.heappush(gaps, (left - right, left, right))
    while len(points) < target:
        if gaps:
            _, left, right = heapq.heappop(gaps)
            middle = (left + right) // 2
            points.add(middle)
            for a, b in [(left, middle), (middle, right)]:
                if b - a > 1:
                    heapq.heappush(gaps, (a - b, a, b))
    return sorted(points)


def output_directory(path: str | None, density: int) -> str:
    """Reject dense output that could overwrite repository inputs or fixtures."""
    if density < 1:
        message = "--density must be a positive integer"
        raise ValueError(message)
    if density > 1:
        if path is None:
            message = "--out is required with --density > 1"
            raise ValueError(message)
        out = Path(path).resolve()
        for protected_name in ["tests/fixtures", "src", "tools", "spec", "docs"]:
            protected = Path(protected_name).resolve()
            common = os.path.commonpath([out, protected])
            if Path(common) in {out, protected}:
                message = "--out must be separate from repository source and fixtures"
                raise ValueError(message)
    return path if path is not None else "tests/fixtures"


class ValidationError(Exception):
    """Signal a disagreement between independent validation routes."""


def need(cond: object, msg: str) -> None:
    """Require agreement between validation routes."""
    if not cond:
        raise ValidationError(msg)


def fmt(v: SupportsFloat | None) -> str:
    """Format a reference value or its missing-value marker."""
    return "-" if v is None else repr(float(v))


# ---------------------------------------------------------------- route S helpers
def digits_string_radical_inverse(n: int, b: int) -> Fraction | None:
    """Compute the radical inverse by reversing a digit string."""
    if b > 36 or n == 0:
        return None
    s = np.base_repr(n, b)
    return Fraction(int(s[::-1], b), b ** len(s))


def recursive_radical_inverse(n: int, b: int) -> Fraction:
    """Compute the radical inverse by its exact recursion."""
    r = Fraction(0)
    ds = []
    while n:
        n, d = divmod(n, b)
        ds.append(d)
    for d in reversed(ds):
        r = (d + r) / b
    return r


def table_scrambled(n: int, b: int, seed: int) -> Fraction:
    """Check affine permutations and compute the scrambled fraction."""
    J = oracle.scramble_digits(b)
    num = 0
    for i in range(J):
        n, d = divmod(n, b)
        a, c = oracle.affine(b, seed, i)
        perm = [(a * e + c) % b for e in range(b)]
        need(sorted(perm) == list(range(b)), f"digit permutation not a bijection b={b}")
        num = num * b + perm[d]
    return Fraction(num, b**J)


def np_mix64(x: np.ndarray | np.uint64) -> np.ndarray:
    """Apply the hash with NumPy unsigned arithmetic."""
    with np.errstate(over="ignore"):
        z = x + np.uint64(oracle.GOLDEN)
        z = (z ^ (z >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
        z = (z ^ (z >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
        return z ^ (z >> np.uint64(31))


def np_owen(xs: list[int], seed: int) -> list[int]:
    """Scramble fixed-point values with NumPy unsigned arithmetic."""
    x = np.array(xs, dtype=np.uint64)
    y = x.copy()
    for j in range(64):
        prefix = (x >> np.uint64(64 - j)) if j > 0 else np.zeros_like(x)
        key = prefix | np.uint64(1 << j)
        flip = np_mix64(np.uint64(seed) ^ np_mix64(key)) >> np.uint64(63)
        y ^= flip << np.uint64(63 - j)
    return [int(v) for v in y]


def gray_sobol(count: int, dim: int) -> dict[int, int]:
    """Compute the first count points in Gray-code order.

    Point i is the Sobol point of index i ^ (i >> 1), made by one XOR per step.
    """
    v = np.array(oracle.sobol_v(dim), dtype=np.uint64)
    x = np.uint64(0)
    out = {0: 0}
    for i in range(1, count):
        c = (i & -i).bit_length() - 1
        x ^= v[c]
        out[i ^ (i >> 1)] = int(x)
    return out


# ---------------------------------------------------------------- the table writers
class Points:
    """Rows of points.tsv (f64) and points_f32.tsv, and of integers.tsv."""

    def __init__(self) -> None:
        """Initialize empty point rows and reference counters."""
        self.rows = {t: [] for t in TYPES}
        self.ints = []
        self.x_dropped = 0
        self.x_rows = 0

    def add(
        self,
        identity: Identity,
        values_by_type: dict[str, list[float]] | None,
        *,
        exact: list[tuple[int, int]] | None = None,
        x: list[float | None] | None = None,
        error: str | None = None,
    ) -> None:
        """Append floating-point coordinates and validate their references."""
        function, case, n, dim, a, b = identity
        for t in TYPES:
            if error:
                self.rows[t].append([function, case, n, dim, a, b, "-", "-", "-", "0", "-", error])
                continue
            vals = values_by_type[t]
            for j, v in enumerate(vals):
                need(0.0 <= v < 1.0, f"{function}: value {v} outside [0, 1)")
                if t == "f32":
                    need(float(np.float32(v)) == v, f"{function}: not an f32 value")
                ex = "-" if exact is None else f"{exact[j][0]}/{exact[j][1]}"
                xv = None
                if x is not None and x[j] is not None:
                    if abs(x[j] - v) <= 2 * EPS[t] and (
                        exact is None or abs(Fraction(x[j]) - Fraction(*exact[j])) <= X_DROP[t]
                    ):
                        xv = x[j]
                        self.x_rows += 1
                    else:
                        self.x_dropped += 1
                self.rows[t].append(
                    [function, case, n, dim, a, b, j, fmt(v), ex, "0", fmt(xv), "-"]
                )

    def add_int(
        self, identity: Identity, values: list[int] | None, *, error: str | None = None
    ) -> None:
        """Append exact integer coordinates or an input error."""
        function, case, n, dim, a, b = identity
        if error:
            self.ints.append([function, case, n, dim, a, b, "-", "-", error])
            return
        for j, v in enumerate(values):
            self.ints.append([function, case, n, dim, a, b, j, str(v), "-"])


def both(f: Callable[[str], list[float]]) -> dict[str, list[float]]:
    """Evaluate a point function for both float types."""
    return {t: f(t) for t in TYPES}


def gen_radical_points(P: Points, grid: Grid) -> None:
    """Generate radical points and validate references."""
    # ---- radical inverse, van der Corput, unit_from_u64
    for b in [2, 3, 5, 7, 10, 16, 36, 7919, 65521, 4294967291]:
        for n in grid(INDICES):
            ex = oracle.radical_inverse_exact(n, b)
            fr = Fraction(*ex)
            need(fr == recursive_radical_inverse(n, b), f"radical inverse S1 n={n} b={b}")
            ds = digits_string_radical_inverse(n, b)
            need(ds is None or ds == fr, f"radical inverse S2 n={n} b={b}")
            x, f, m = 0.0, 1.0 / b, n
            while m:
                m, d = divmod(m, b)
                x += d * f
                f /= b
            P.add(
                ("radical_inverse", "-", n, 1, b, "-"),
                both(lambda t, ex=ex: [oracle.truncate(ex[0], ex[1], t)]),
                exact=[ex],
                x=[x],
            )
            P.add_int(("radical_inverse_exact", "-", n, 1, b, "-"), list(ex))
    for b in [0, 1]:
        P.add(("radical_inverse", "-", 5, 1, b, "-"), None, error="invalid:base")
        P.add_int(("radical_inverse_exact", "-", 5, 1, b, "-"), None, error="invalid:base")


def gen_vdc_points(P: Points, grid: Grid) -> None:
    """Generate vdc points and validate references."""
    sob1 = qmc.Sobol(d=1, scramble=False)
    for n in grid(INDICES):
        rev = int(format(n, "064b")[::-1], 2)
        need(Fraction(rev, 1 << 64) == Fraction(*oracle.radical_inverse_exact(n, 2)), "vdc S")
        x = None
        if n < 2**20:
            i, g = 0, n  # the Gray-code position of index n
            while g:
                i ^= g
                g >>= 1
            sob1.reset()
            if i:
                sob1.fast_forward(i)
            x = float(sob1.random(1)[0, 0])
        P.add(
            ("van_der_corput", "-", n, 1, "-", "-"),
            both(lambda t, n=n: [oracle.van_der_corput(n, t)]),
            exact=[(rev, 1 << 64)],
            x=[x],
        )
    for xin in grid(
        [
            0,
            1,
            2,
            3,
            2**11 - 1,
            2**11,
            2**40 + 1,
            2**63,
            0x0123456789ABCDEF,
            0xFFFFFF0000000000,
            0xFFFFFF8000000000,
            U64 - 1,
            U64,
        ]
    ):
        P.add(
            ("unit_from_u64", "-", xin, 1, "-", "-"),
            both(lambda t, xin=xin: [oracle.unit_from_u64(xin, t)]),
            exact=[(xin, 1 << 64)],
            x=[xin / 2.0**64],
        )


def gen_halton_points(P: Points, grid: Grid) -> None:
    """Generate halton points and validate references."""
    # ---- Halton
    for dim in [1, 2, 3, 5, 8, 13]:
        hal = qmc.Halton(d=dim, scramble=False)
        for n in grid(INDICES):
            ex = [oracle.radical_inverse_exact(n, oracle.PRIMES[j]) for j in range(dim)]
            x = None
            if n < 2**30:
                hal.reset()
                if n:
                    hal.fast_forward(n)
                x = [float(v) for v in hal.random(1)[0]]
            P.add(
                ("halton_point", "-", n, dim, "-", "-"),
                both(lambda t, dim=dim, n=n: oracle.halton_point(n, dim, t)),
                exact=ex,
                x=x,
            )
    for n in grid([0, 1, 12345, U64]):
        ex = [oracle.radical_inverse_exact(n, oracle.PRIMES[j]) for j in range(1000)]
        P.add(
            ("halton_point", "-", n, 1000, "-", "-"),
            both(lambda t, n=n: oracle.halton_point(n, 1000, t)),
            exact=ex,
        )
    P.add(("halton_point", "-", 5, 0, "-", "-"), None, error="invalid:out")
    P.add(("halton_point", "-", 5, 1001, "-", "-"), None, error="invalid:out")


def gen_scrambled_points(P: Points, grid: Grid) -> None:
    """Generate scrambled points and validate references."""
    # ---- scrambled Halton
    for b in [2, 3, 5, 7919]:
        for seed in SEEDS:
            for n in grid(INDICES):
                ex = oracle.scrambled_radical_inverse_exact(n, b, seed)
                need(Fraction(*ex) == table_scrambled(n, b, seed), "scrambled S")
                P.add(
                    ("scrambled_radical_inverse", "-", n, 1, b, seed),
                    both(lambda t, ex=ex: [oracle.truncate(ex[0], ex[1], t)]),
                    exact=[ex],
                )
    for b in [0, 1, 4, 7927]:
        P.add(("scrambled_radical_inverse", "-", 5, 1, b, 1), None, error="invalid:base")
    for dim in [1, 3, 10]:
        for seed in SEEDS[1:]:
            for n in grid(FEW):
                ex = [
                    oracle.scrambled_radical_inverse_exact(
                        n, oracle.PRIMES[j], oracle.dimension_seed(seed, j)
                    )
                    for j in range(dim)
                ]
                P.add(
                    ("scrambled_halton_point", "-", n, dim, "-", seed),
                    both(
                        lambda t, dim=dim, n=n, seed=seed: oracle.scrambled_halton_point(
                            n, dim, seed, t
                        )
                    ),
                    exact=ex,
                )
    for n in grid([3]):
        ex = [
            oracle.scrambled_radical_inverse_exact(n, oracle.PRIMES[j], oracle.dimension_seed(7, j))
            for j in range(1000)
        ]
        P.add(
            ("scrambled_halton_point", "-", n, 1000, "-", 7),
            both(lambda t, n=n: oracle.scrambled_halton_point(n, 1000, 7, t)),
            exact=ex,
        )
    P.add(("scrambled_halton_point", "-", 5, 0, "-", 1), None, error="invalid:out")
    P.add(("scrambled_halton_point", "-", 5, 1001, "-", 1), None, error="invalid:out")


def gen_leaped_points(P: Points, grid: Grid) -> None:
    """Generate leaped points and validate references."""
    for leap in [1, 409, 2**32 + 15]:
        for dim in [2, 5]:
            for n in grid(
                [0, 1, 2, 3, 100, 12345, 2**20, 2**31 - 1, 2**32 - 1], maximum=U64 // leap
            ):
                idx = n * leap
                ex = [oracle.radical_inverse_exact(idx, oracle.PRIMES[j]) for j in range(dim)]
                P.add(
                    ("leaped_halton_point", "-", n, dim, leap, "-"),
                    both(lambda t, dim=dim, idx=idx: oracle.halton_point(idx, dim, t)),
                    exact=ex,
                )
    P.add(("leaped_halton_point", "-", 2**63, 2, 409, "-"), None, error="invalid:n")
    P.add(("leaped_halton_point", "-", 5, 2, 0, "-"), None, error="invalid:leap")
    P.add(("leaped_halton_point", "-", 5, 0, 1, "-"), None, error="invalid:out")


def gen_lattice_points(P: Points, cases: Rows, grid: Grid, density: int) -> list[LatticeCase]:
    """Generate lattice points and validate references."""
    # ---- lattice rules
    big = 2**64 - 59
    lat_cases = [
        ("fib89", 89, [1, 55]),
        ("kor1021", 1021, oracle.korobov(76, 1021, 5)),
        ("p2_20", 2**20, [1, 433461, 315689]),
        ("big", big, [1, 2**63 + 12345, 3 * 2**61 + 7, U64]),
        ("one", 1, [1, 7]),
    ]
    originals = list(lat_cases)
    for k in range(1, density):
        for cid, N, gen in originals:
            lat_cases.append((f"{cid}_density{k}", N, [min(U64, g + k) for g in gen]))
    for cid, N, gen in lat_cases:
        cases.append([cid, ",".join(map(str, gen)), "-"])
        for n in grid(sorted({0, 1, 2, N - 1, N, N + 1, 12345, U64})):
            ex = [oracle.lattice_exact(n, N, g) for g in gen]
            for (num, den), g in zip(ex, gen, strict=False):
                fr = Fraction(n * g, N)
                need(Fraction(num, den) == fr - (fr.numerator // fr.denominator), "lattice S")
            x = [((n * g) % N) / N for g in gen]
            P.add(
                ("lattice_point", cid, n, len(gen), N, "-"),
                both(lambda t, N=N, gen=gen, n=n: oracle.lattice_point(n, N, gen, t)),
                exact=ex,
                x=x,
            )
    P.add(("lattice_point", "fib89", 3, 2, 0, "-"), None, error="invalid:n_points")
    P.add(("lattice_point", "fib89", 3, 3, 89, "-"), None, error="length:generator")
    return lat_cases


def gen_shifted_points(
    P: Points, cases: Rows, grid: Grid, density: int, lat_cases: list[LatticeCase]
) -> None:
    """Generate shifted points and validate references."""
    big = 2**64 - 59
    for a, N, dim in [(76, 1021, 5), (3, big, 6), (0, 7, 3), (5, 1, 4), (2**63 + 1, U64, 5)]:
        for multiplier in grid([a]):
            P.add_int(
                ("korobov_generator", "-", "-", dim, multiplier, N),
                oracle.korobov(multiplier, N, dim),
            )
    P.add_int(("korobov_generator", "-", "-", 3, 5, 0), None, error="invalid:n_points")
    shifts = [
        ("s_half", "fib89", [0.5, 0.25]),
        ("s_odd", "kor1021", [0.1234567, 0.75, 0.0, 0.999, 2.0**-70]),
        ("s_top", "big", [1 - 2.0**-24, 0.5, 2.0**-24, 0.375]),
        ("s_one", "one", [0.3, 0.6]),
    ]
    originals = list(shifts)
    for k in range(1, density):
        for sid, cid, sh in originals:
            shifts.append(
                (f"{sid}_density{k}", cid, [(int(v * 2**20) + k) % 2**20 / 2**20 for v in sh])
            )
    gens = {c: g for c, _, g in lat_cases}
    Ns = {c: N for c, N, _ in lat_cases}
    for sid, cid, original_shift in shifts:
        sh = [float(np.float32(v)) for v in original_shift]
        cases.append([sid, ",".join(map(str, gens[cid])), ",".join(repr(v) for v in sh)])
        N, gen = Ns[cid], gens[cid]
        for n in grid(sorted({0, 1, 2, N - 1, N, 12345, U64})):
            ex = [oracle.shifted_lattice_exact(n, N, g, d) for g, d in zip(gen, sh, strict=False)]
            for (num, den), g, d in zip(ex, gen, sh, strict=False):
                fr = Fraction(n * g, N) + Fraction(oracle.shift_fixed(d), 1 << 64)
                need(Fraction(num, den) == fr - (fr.numerator // fr.denominator), "shift S")
            P.add(
                ("shifted_lattice_point", sid, n, len(gen), N, "-"),
                both(
                    lambda t, N=N, gen=gen, n=n, sh=sh: oracle.shifted_lattice_point(
                        n, N, gen, sh, t
                    )
                ),
                exact=ex,
            )
    for sid, sh in [
        ("bad_one", [1.0, 0.5]),
        ("bad_neg", [-0.25, 0.5]),
        ("bad_nan", [0.5, float("nan")]),
    ]:
        cases.append([sid, "1,55", ",".join(repr(v) for v in sh)])
        P.add(("shifted_lattice_point", sid, 3, 2, 89, "-"), None, error="invalid:shift")


def gen_owen_points(P: Points, grid: Grid) -> None:
    """Generate owen points and validate references."""
    # ---- nested scrambling, base 2
    xs = [
        0,
        1,
        2,
        3,
        2**32,
        2**63,
        2**63 + 1,
        0x0123456789ABCDEF,
        0xFFFFFFFF00000000,
        U64 - 1,
        U64,
        12345,
    ]
    xs = grid(xs)
    for seed in SEEDS:
        ys = [oracle.owen_scramble_u64(v, seed) for v in xs]
        need(ys == np_owen(xs, seed), "owen S")
        for v, y in zip(xs, ys, strict=False):
            P.add_int(("owen_scramble_u64", "-", v, 1, "-", seed), [y])
        for n in grid(INDICES):
            P.add(
                ("owen_van_der_corput", "-", n, 1, "-", seed),
                both(lambda t, n=n, seed=seed: [oracle.owen_van_der_corput(n, seed, t)]),
            )
        # route P: the first 2^m points are stratified (one point in each interval of length 2^-m)
        for m in range(1, 11):
            cells = {
                int(Fraction(oracle.owen_van_der_corput(n, seed, "f64")) * (1 << m))
                for n in range(1 << m)
            }
            need(len(cells) == 1 << m, "owen stratification")


def gen_sobol_points(P: Points, grid: Grid) -> None:
    """Generate sobol points and validate references."""
    # ---- Sobol
    gray = {d: gray_sobol(1 << 10, d) for d in range(5)}
    for dim in [1, 2, 5]:
        for n in grid(INDICES):
            vals = [oracle.sobol_u64(n, j) for j in range(dim)]
            if n < 1 << 10:
                need(vals == [gray[j][n] for j in range(dim)], "sobol S (Gray-code order)")
            P.add_int(("sobol_point_u64", "-", n, dim, "-", "-"), vals)
            x = None
            if dim == 1 and n < 2**20:
                x = [oracle.van_der_corput(n, "f64")]
            P.add(
                ("sobol_point", "-", n, dim, "-", "-"),
                both(lambda t, dim=dim, n=n: oracle.sobol_point(n, dim, t)),
                exact=[(v, 1 << 64) for v in vals],
                x=x,
            )
    for n in grid([1, 2, U64]):
        vals = [oracle.sobol_u64(n, j) for j in range(1000)]
        P.add_int(("sobol_point_u64", "-", n, 1000, "-", "-"), vals)
        P.add(
            ("sobol_point", "-", n, 1000, "-", "-"),
            both(lambda t, n=n: oracle.sobol_point(n, 1000, t)),
            exact=[(v, 1 << 64) for v in vals],
        )
    for fn in ["sobol_point_u64", "sobol_point"]:
        for dim in [0, 1001]:
            if fn == "sobol_point_u64":
                P.add_int((fn, "-", 5, dim, "-", "-"), None, error="invalid:out")
            else:
                P.add((fn, "-", 5, dim, "-", "-"), None, error="invalid:out")
    sobol_net_check()


def gen_owen_sobol_points(P: Points, grid: Grid) -> None:
    """Generate owen sobol points and validate references."""
    # ---- nested scrambling of Sobol points
    for dim in [2, 5]:
        for seed in SEEDS[1:]:
            for n in grid(FEW):
                P.add(
                    ("owen_sobol_point", "-", n, dim, "-", seed),
                    both(
                        lambda t, dim=dim, n=n, seed=seed: oracle.owen_sobol_point(n, dim, seed, t)
                    ),
                )
    for n in grid([3]):
        P.add(
            ("owen_sobol_point", "-", n, 1000, "-", 1),
            both(lambda t, n=n: oracle.owen_sobol_point(n, 1000, 1, t)),
        )
    for dim in [0, 1001]:
        P.add(("owen_sobol_point", "-", 5, dim, "-", 1), None, error="invalid:out")


def gen_hammersley_points(P: Points, grid: Grid) -> None:
    """Generate hammersley points and validate references."""
    # ---- Hammersley
    for N in [1, 16, 1000, U64]:
        for dim in [1, 2, 4]:
            for i in grid(sorted(v for v in {0, 1, N // 2, N - 1} if v < N), maximum=N - 1):
                ex = [(i, N)] + [
                    oracle.radical_inverse_exact(i, oracle.PRIMES[j]) for j in range(dim - 1)
                ]
                P.add(
                    ("hammersley_point", "-", i, dim, N, "-"),
                    both(lambda t, N=N, dim=dim, i=i: oracle.hammersley_point(i, N, dim, t)),
                    exact=ex,
                    x=[i / N] + [None] * (dim - 1),
                )
    P.add(("hammersley_point", "-", 16, 2, 16, "-"), None, error="invalid:i")
    P.add(("hammersley_point", "-", 0, 2, 0, "-"), None, error="invalid:n_points")
    P.add(("hammersley_point", "-", 0, 0, 16, "-"), None, error="invalid:out")


def gen_batch_points(P: Points, grid: Grid) -> None:
    """Generate batch points and validate references."""
    for original_start, dim, rows in [(0, 2, 8), (U64 - 3, 3, 4), (1000, 5, 3), (7, 1, 5)]:
        for start in grid([original_start], maximum=U64 - rows + 1):
            vals = {
                t: [v for r in range(rows) for v in oracle.halton_point(start + r, dim, t)]
                for t in TYPES
            }
            ex = [
                oracle.radical_inverse_exact(start + r, oracle.PRIMES[j])
                for r in range(rows)
                for j in range(dim)
            ]
            P.add(("halton_points", "-", start, dim, rows * dim, "-"), vals, exact=ex)
    P.add(("halton_points", "-", U64 - 1, 2, 6, "-"), None, error="invalid:start")
    P.add(("halton_points", "-", 0, 2, 7, "-"), None, error="invalid:out")
    P.add(("halton_points", "-", 0, 0, 4, "-"), None, error="invalid:dim")
    P.add(("halton_points", "-", 0, 1001, 1001, "-"), None, error="invalid:dim")


def gen_integer_points(P: Points, grid: Grid) -> None:
    """Generate integer points and validate references."""
    # ---- integer helpers
    for v in grid([0, 1, 2, 0x0123456789ABCDEF, 2**63, U64]):
        P.add_int(("mix64", "-", v, 1, "-", "-"), [oracle.mix64(v)])
    for seed in [0, 1, U64]:
        for j in grid([0, 1, 999], maximum=999):
            P.add_int(("dimension_seed", "-", seed, 1, j, "-"), [oracle.dimension_seed(seed, j)])
    for j in grid([0, 1, 2, 9, 99, 999], maximum=999):
        P.add_int(("nth_prime", "-", j, 1, "-", "-"), [oracle.PRIMES[j]])
    P.add_int(("nth_prime", "-", 1000, 1, "-", "-"), None, error="invalid:j")


def gen_points(P: Points, cases: Rows, density: int = 1) -> None:
    """Generate each fixture family in the original row order."""
    grid = partial(density_grid, density=density)
    for generate in [
        gen_radical_points,
        gen_vdc_points,
        gen_halton_points,
        gen_scrambled_points,
        gen_leaped_points,
    ]:
        generate(P, grid)
    lat_cases = gen_lattice_points(P, cases, grid, density)
    gen_shifted_points(P, cases, grid, density, lat_cases)
    for generate in [
        gen_owen_points,
        gen_sobol_points,
        gen_owen_sobol_points,
        gen_hammersley_points,
        gen_batch_points,
        gen_integer_points,
    ]:
        generate(P, grid)


def comps(total: int, s: int) -> Iterator[tuple[int, ...]]:
    """Yield ordered compositions of total into s parts."""
    if s == 1:
        yield (total,)
        return
    for a in range(total + 1):
        for r in comps(total - a, s - 1):
            yield (a, *r)


def sobol_net_check() -> None:
    """Check the Sobol net property for route P.

    The first 2^m points of the first s coordinates form a (t, m, s)-net in base 2,
    with t = sum of (degree - 1), also after nested scrambling.
    """
    for scramble in [False, True]:
        for s in (2, 3, 4):
            t = sum(oracle.SOBOL_POLY[j - 1][0] - 1 for j in range(1, s))
            for m in range(t, 9):
                pts = [[oracle.sobol_u64(n, j) for j in range(s)] for n in range(1 << m)]
                if scramble:
                    pts = [
                        [
                            oracle.owen_scramble_u64(v, oracle.dimension_seed(5, j))
                            for j, v in enumerate(p)
                        ]
                        for p in pts
                    ]
                for c in comps(m - t, s):
                    cnt = {}
                    for p in pts:
                        key = tuple(p[j] >> (64 - c[j]) if c[j] else 0 for j in range(s))
                        cnt[key] = cnt.get(key, 0) + 1
                    need(
                        len(cnt) == 2 ** (m - t) and set(cnt.values()) == {2**t},
                        f"sobol net s={s} m={m} scramble={scramble}",
                    )


# ---------------------------------------------------------------- discrepancy sets
def lcg_points(n: int, s: int, seed: int) -> list[list[float]]:
    """Generate dyadic test points with the fixed integer recurrence."""
    st, out = seed, []
    for _ in range(n):
        p = []
        for _ in range(s):
            st = (st * 6364136223846793005 + 1442695040888963407) & U64
            p.append((st >> 44) / 2.0**20)
        out.append(p)
    return out


def trunc20(v: float) -> float:
    """Truncate a coordinate to twenty binary fractional digits."""
    return int(v * 2**20) / 2.0**20


def point_sets(density: int = 1) -> dict[str, list[list[float]]]:
    """Build the discrepancy input sets in their original order."""
    sets = {
        "h16_d2": [[trunc20(v) for v in oracle.halton_point(i, 2, "f64")] for i in range(16)],
        "h64_d5": [[trunc20(v) for v in oracle.halton_point(i, 5, "f64")] for i in range(1, 65)],
        "h64_d10": [[trunc20(v) for v in oracle.halton_point(i, 10, "f64")] for i in range(64)],
        "h256_d2": [[trunc20(v) for v in oracle.halton_point(i, 2, "f64")] for i in range(256)],
        "fib89_d2": [
            [trunc20(v) for v in oracle.lattice_point(i, 89, [1, 55], "f64")] for i in range(89)
        ],
        "lcg32_d20": lcg_points(32, 20, 12345),
        "lcg100_d3": lcg_points(100, 3, 777),
        "one_d3": [[0.5, 0.25, 0.75]],
        "corners_d2": [[0.0, 0.0], [1.0, 1.0], [0.0, 1.0], [1.0, 0.0]],
        "mid8_d1": [[(2 * i + 1) / 16] for i in range(8)],
        "same8_d4": [[0.5, 0.5, 0.5, 0.5] for _ in range(8)],
        "sobol128_d3": [[trunc20(v) for v in oracle.sobol_point(i, 3, "f64")] for i in range(128)],
    }
    originals = list(sets.items())
    for k in range(1, density):
        for name, pts in originals:
            # Dyadic interpolation toward the center remains exactly f32-representable.
            weight = k / (1 << density.bit_length())
            sets[f"{name}_density{k}"] = [
                [float(np.float32(v + (0.5 - v) * weight)) for v in p] for p in pts
            ]
    for name, pts in sets.items():
        for p in pts:
            for v in p:
                need(0.0 <= v <= 1.0 and float(np.float32(v)) == v, f"set {name}: bad value {v}")
    return sets


METHODS = ["l2_star", "centered", "wrap_around", "mixture"]
SCIPY = {"l2_star": "L2-star", "centered": "CD", "wrap_around": "WD", "mixture": "MD"}
CONST = {"l2_star": 1 / 3, "centered": 13 / 12, "wrap_around": 4 / 3, "mixture": 19 / 12}


def mirror_single_sum(method: str, x: np.ndarray, t: str) -> np.floating:
    """Accumulate the single sum in the original float operation order."""
    dt = DT[t]
    n, s = x.shape
    one, half = dt(1), dt(0.5)
    prod1 = np.ones(n, dtype=dt)
    for k in range(s):
        v = x[:, k]
        a = np.abs(v - half)
        if method == "l2_star":
            f = one - v * v
        elif method == "centered":
            f = one + a * half - a * a * half
        elif method == "mixture":
            f = dt(5.0 / 3.0) - a * dt(0.25) - a * a * dt(0.25)
        else:
            f = np.ones(n, dtype=dt)
        prod1 = (prod1 * f).astype(dt)
    return np.cumsum(prod1, dtype=dt)[-1]


def mirror(method: str, pts: list[list[float]], t: str) -> float:
    """Mirror the stated discrepancy method in float type t."""
    dt = DT[t]
    x = np.array(pts, dtype=dt)
    n, s = x.shape
    one, half = dt(1), dt(0.5)
    c = dt(1)
    for _ in range(s):
        c = dt(c * dt(CONST[method]))
    t1 = -c if method == "wrap_around" else c
    if method == "l2_star":
        c1 = dt(1)
        for _ in range(s - 1):
            c1 = dt(c1 * half)
    else:
        c1 = dt(2)
    s1 = mirror_single_sum(method, x, t)
    prod2 = np.ones((n, n), dtype=dt)
    for k in range(s):
        a_ = x[:, k][:, None]
        b_ = x[:, k][None, :]
        d = np.abs(a_ - b_)
        if method == "l2_star":
            g = one - np.maximum(a_, b_)
        elif method == "centered":
            g = one + np.abs(a_ - half) * half + np.abs(b_ - half) * half - d * half
        elif method == "wrap_around":
            g = dt(1.5) - d * (one - d)
        else:
            g = (
                dt(15.0 / 8.0)
                - np.abs(a_ - half) * dt(0.25)
                - np.abs(b_ - half) * dt(0.25)
                - d * dt(0.75)
                + d * d * half
            )
        prod2 = (prod2 * g).astype(dt)
    s2 = np.cumsum(prod2.reshape(-1), dtype=dt)[-1]
    nn = dt(n)
    second = dt(c1 * s1 / nn) if method != "wrap_around" else dt(0)
    return float(dt(dt(t1 - second) + dt(s2 / dt(nn * nn))))


def gen_discrepancy(
    sets: dict[str, list[list[float]]],
) -> tuple[dict[str, Rows], dict[tuple[str, str], float], float]:
    """Generate discrepancy rows and compare independent routes."""
    rows = {t: [] for t in TYPES}
    worst = {}
    os_max = 0.0
    for name, pts in sets.items():
        n, s = len(pts), len(pts[0])
        for method in METHODS:
            o, scale = oracle.discrepancy(method, pts)
            if n * n * s <= 40000:
                ex = oracle.discrepancy_exact(method, pts)
                d = abs(mpmath.mpf(ex.numerator) / ex.denominator - o) / scale
                need(d < mpmath.mpf(10) ** -40, f"discrepancy O/S {method} {name}")
                os_max = max(os_max, float(d))
            if method == "l2_star" and s <= 2 and n <= 16:
                need(
                    oracle.l2_star_by_integral(pts) == oracle.discrepancy_exact(method, pts),
                    f"l2 star integral {name}",
                )
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                xv = float(
                    qmc.discrepancy(
                        np.array(pts, dtype=np.float64), method=SCIPY[method], workers=1
                    )
                )
            if method == "l2_star":
                xv = xv * xv
            need(abs(xv - float(o)) <= 1e-9 * float(scale), f"scipy {method} {name}: {xv} vs {o}")
            for t in TYPES:
                y = mirror(method, pts, t)
                err = abs(mpmath.mpf(y) - o) / (scale * EPS[t])
                k = max(K_FLOOR, 1 << max(0, int(mpmath.ceil(mpmath.log(4 * err + 1e-300, 2)))))
                worst[(method, t)] = max(worst.get((method, t), 0.0), float(err))
                rows[t].append(
                    [
                        f"{method}_discrepancy_squared",
                        name,
                        n,
                        s,
                        fmt(o),
                        mpmath.nstr(o, 30),
                        fmt(scale),
                        str(k),
                        fmt(xv),
                    ]
                )
    return rows, worst, os_max


# ---------------------------------------------------------------- generated Rust tables
def write_primes(path: str | Path) -> None:
    """Write the generated prime table."""
    lines = [
        "//! The first 1000 primes (2 to 7919): the bases of the Halton coordinates.",
        "//!",
        "//! Written by `tools/oracle/gen_fixtures.py` (trial division). Do not edit this file:",
        "//! `tests/fixtures/MANIFEST` holds its sha256 and the gate checks it.",
        "",
        "/// The prime of each Halton coordinate: `PRIMES[j]` is the base of coordinate `j`.",
        "pub(crate) static PRIMES: [u32; 1000] = [",
    ]
    lines.extend(
        "    " + " ".join(f"{p}," for p in oracle.PRIMES[i : i + 12]) for i in range(0, 1000, 12)
    )
    lines.append("];")
    with Path(path).open("w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines) + "\n")


def write_sobol(path: str | Path) -> None:
    """Write the generated Sobol parameters."""
    lines = [
        "//! The parameters of the Sobol coordinates 1 to 999 (design point Q8 of `PLAN.md`).",
        "//!",
        (
            "//! Entry `i` belongs to coordinate `i + 1` (coordinate 0 is the "
            "van der Corput sequence and"
        ),
        (
            "//! has no entry). `degree` and `poly` give the primitive "
            "polynomial over GF(2) (bit `i` of"
        ),
        (
            "//! `poly` is the coefficient of `x^i`); the polynomials are all "
            "primitive polynomials in the"
        ),
        "//! order of their degree and then of `poly`. `init` holds `m_1 .. m_degree` (the other",
        "//! entries are 0): `m_k = 2 * (mix64((dimension << 8) | k) mod 2^(k-1)) + 1`. These are",
        "//! NOT the direction numbers of Joe and Kuo.",
        "//!",
        (
            "//! Written by `tools/oracle/gen_fixtures.py`. Do not edit this "
            "file: `tests/fixtures/MANIFEST`"
        ),
        "//! holds its sha256 and the gate checks it.",
        "",
        "/// `(degree, poly, init)` of the Sobol coordinates 1 to 999.",
        "pub(crate) static SOBOL: [(u8, u16, [u16; 13]); 999] = [",
    ]
    for dim in range(1, 1000):
        d, p = oracle.SOBOL_POLY[dim - 1]
        init = oracle.sobol_initial(dim) + [0] * (13 - d)
        lines.append(f"    ({d}, {p}, [{', '.join(map(str, init))}]),")
    lines.append("];")
    with Path(path).open("w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(lines) + "\n")


# ---------------------------------------------------------------- files
def write(
    path: str | Path, header: tuple[str, str], columns: list[str], rows: Rows, rules: list[str]
) -> int:
    """Write a fixture header and rows, returning the row count."""
    versions, title = header
    with Path(path).open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
        fh.write(f"# file: {title}; {len(rows)} rows\n")
        fh.writelines(f"# {r}\n" for r in rules)
        fh.write("\t".join(columns) + "\n")
        fh.writelines("\t".join(str(v) for v in r) + "\n" for r in rows)
    return len(rows)


def sha256(path: str | Path) -> str:
    """Compute the digest of a generated file or source."""
    with Path(path).open("rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


POINT_RULES = [
    (
        "one row per output coordinate j; error rows have j '-' and the "
        "error 'invalid:<name>' (Error::InvalidInput) or 'length:<name>' "
        "(Error::LengthMismatch)"
    ),
    (
        "arguments: n (index, x of unit_from_u64, i of hammersley_point, "
        "start of halton_points), dim (the length of out, the number of "
        "coordinates), a and b (see the function), case (cases.tsv: "
        "generator and shift vectors)"
    ),
    (
        "a: base (radical_inverse, scrambled_radical_inverse), leap "
        "(leaped_halton_point), n_points (lattice_point, "
        "shifted_lattice_point, hammersley_point), the length of out "
        "(halton_points); b: seed (scrambled_*, owen_*)"
    ),
    (
        "o: the value of the type, written as the shortest decimal text of "
        "the f64 value; it is the largest value of the type that is not "
        "above the exact value (design point Q2: truncation, never rounding "
        "up, so o < 1)"
    ),
    (
        "exact: the exact value num/den (route O, Python integers); '-' "
        "where the row has none (the hash-based scrambling rows)"
    ),
    "ulps 0: route O check y == o bit for bit; route P check: 0 <= y < 1",
    (
        "x (route X): scipy.stats.qmc (Halton, Sobol d=1 in Gray-code order) "
        "or a Python float formula; check |y - x| <= 2 eps of the type; '-': "
        "none or dropped (farther than 2^-51 from the exact value)"
    ),
]


def main() -> None:
    """Generate fixtures and their manifest from command-line options."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out")
    ap.add_argument("--density", type=int, default=1)
    args = ap.parse_args()
    try:
        args.out = output_directory(args.out, args.density)
    except ValueError as error:
        ap.error(str(error))
    oracle.setup()
    root = Path.cwd()
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; date {args.date}"
    )
    if args.density > 1:
        versions += f"; density {args.density}"
    Path(args.out).mkdir(parents=True, exist_ok=True)
    gen_dir = Path(root) / "src" / "generated"
    if args.density == 1:
        gen_dir.mkdir(parents=True, exist_ok=True)
        write_primes(Path(gen_dir) / "primes.rs")
        write_sobol(Path(gen_dir) / "sobol.rs")

    P = Points()
    cases = []
    try:
        gen_points(P, cases, args.density)
        sets = point_sets(args.density)
        drows, worst, os_max = gen_discrepancy(sets)
    except ValidationError as e:
        print(f"gen_fixtures: STOP: {e}", file=sys.stderr)
        sys.exit(1)

    pcols = ["function", "case", "n", "dim", "a", "b", "j", "o", "exact", "ulps", "x", "error"]
    counts = {}
    counts["points.tsv"] = write(
        (Path(args.out) / "points.tsv"),
        (versions, "f64 point coordinates"),
        pcols,
        P.rows["f64"],
        rules=[
            *POINT_RULES,
            f"x values kept: {P.x_rows} (sum of both files); dropped: {P.x_dropped}",
        ],
    )
    counts["points_f32.tsv"] = write(
        (Path(args.out) / "points_f32.tsv"),
        (versions, "f32 point coordinates (same arguments as points.tsv)"),
        pcols,
        P.rows["f32"],
        rules=POINT_RULES,
    )
    counts["integers.tsv"] = write(
        (Path(args.out) / "integers.tsv"),
        (versions, "integer results (u32, u64, u128)"),
        ["function", "case", "n", "dim", "a", "b", "j", "o", "error"],
        P.ints,
        rules=[
            (
                "arguments as in points.tsv; korobov_generator: a = multiplier, b = "
                "n_points; dimension_seed: n = seed, a = j; nth_prime: n = j; "
                "owen_scramble_u64: n = x, b = seed"
            ),
            "radical_inverse_exact: j 0 is the numerator, j 1 the denominator",
            (
                "check: y == o exactly; route O: Python integers; route S: numpy "
                "uint64 (nested scrambling), Gray-code order (Sobol)"
            ),
        ],
    )
    counts["cases.tsv"] = write(
        (Path(args.out) / "cases.tsv"),
        (versions, "generator and shift vectors"),
        ["case", "generator", "shift"],
        cases,
        rules=["generator: u64 values; shift: f64 values that are also f32 values ('-': none)"],
    )
    srows = [
        [name, i, ",".join(repr(v) for v in p)]
        for name, pts in sets.items()
        for i, p in enumerate(pts)
    ]
    counts["sets.tsv"] = write(
        (Path(args.out) / "sets.tsv"),
        (versions, "point sets of the discrepancy rows (each value is an f32 value in [0, 1])"),
        ["set", "i", "point"],
        srows,
        rules=["point: the coordinates, separated by commas"],
    )
    drules = [
        (
            "the value is the SQUARE of the discrepancy; o: mpmath at 50 digits "
            "of the closed form (design point Q9), o_dec: 30 digits"
        ),
        (
            "scale = |t1| + |c1 s1 / n| + |s2 / n^2| (the sizes of the three "
            "terms); route O check: |y - o| <= k * eps * scale (eps = 2^-52 or "
            "2^-23)"
        ),
        (
            "k: the smallest power of two >= 4 * (error of the float mirror of "
            "the stated method in this type, in units of eps * scale), at least "
            "16"
        ),
        "largest error of the mirror (units of eps * scale): "
        + ", ".join(f"{m} {t} {worst[(m, t)]:.1f}" for m in METHODS for t in TYPES),
        (
            "route S: exact rational arithmetic with the symmetric double sum "
            "(sets with n * n * dim <= 40000; largest difference to O "
            f"{os_max:.1e} of scale) and, for L2-star in dimension 1 and 2 "
            "with n <= 16, the integral of the local discrepancy"
        ),
        (
            "x (route X): scipy.stats.qmc.discrepancy (float64; L2-star squared, "
            "because scipy gives its root); check |y - x| <= k * eps * scale + "
            "|x - o|"
        ),
        "inputs: the points of sets.tsv, converted to the type (exact)",
    ]
    dcols = ["function", "set", "n", "dim", "o", "o_dec", "scale", "k", "x"]
    counts["discrepancy.tsv"] = write(
        (Path(args.out) / "discrepancy.tsv"),
        (versions, "f64 discrepancies"),
        dcols,
        drows["f64"],
        rules=drules,
    )
    counts["discrepancy_f32.tsv"] = write(
        (Path(args.out) / "discrepancy_f32.tsv"),
        (versions, "f32 discrepancies"),
        dcols,
        drows["f32"],
        rules=drules,
    )
    with Path(Path(args.out) / "MANIFEST").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# sha256 of each fixture file, of the generated tables and of the generator sources; "
            "rows = data rows (0 for a source file). Written by tools/oracle/gen_fixtures.py; "
            "checked by tools/check_fixtures.py.\n"
        )
        files = [((Path(args.out) / f), n) for f, n in counts.items()]
        files += [
            ((Path(gen_dir) / "primes.rs"), 0),
            ((Path(gen_dir) / "sobol.rs"), 0),
            ((Path(root) / "tools" / "oracle" / "oracle.py"), 0),
            ((Path(root) / "tools" / "oracle" / "gen_fixtures.py"), 0),
        ]
        fh.writelines(
            f"{sha256(path)}  {n}  {os.path.relpath(Path(path).absolute(), root)}\n"
            for path, n in files
        )
    for f, n in counts.items():
        print(f"gen_fixtures: {f}: {n} rows")
    print(
        f"gen_fixtures: x kept {P.x_rows}, dropped {P.x_dropped}; worst mirror "
        + ", ".join(f"{m}/{t} {worst[(m, t)]:.1f}" for m in METHODS for t in TYPES)
    )


if __name__ == "__main__":
    main()
