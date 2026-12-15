"""Generate fresh SVERIF references without calling the crate or changing its oracles.

Pure definitions are loaded by AST so exact integer/Fraction routes remain usable
without mpmath. Optional package routes are actually evaluated, never inferred.
"""
import ast
import ctypes
import datetime as dt
import importlib
import math
import platform
import random
import sys
import types
from collections.abc import Callable, Sequence
from fractions import Fraction
from itertools import chain
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests/sverif/generated/fresh_points.tsv"
MASK = (1 << 64) - 1
# Fresh inputs per function and type: D2.1 prescribes 50; D2.3/4/7/13/16 20; D2.18 to D2.21 10.
SAMPLES = 50
# D2.1 bases and the indices near which radical_inverse is sampled.
D21_BASES = (2, 3, 7, 7919, 65521, 4294967291)
D21_NEAR = (1 << 32, 1 << 53, MASK)

# One call: (n, a, dim, input, weights).
Call = tuple[int, int, int, Sequence[Any], Sequence[Any]]
# The row callback of sample_rows: add(fn, values, **columns).
Add = Callable[..., None]


packages = {}
REASONS = {}
for name in ("numpy", "mpmath", "scipy"):
    try:
        packages[name] = importlib.import_module(name)
    except ImportError as error:
        packages[name] = None
        REASONS[name] = f"{type(error).__name__}: {error}"
np, mp, scipy = (packages[name] for name in ("numpy", "mpmath", "scipy"))


def definitions(name: str, env: dict[str, Any], *, prefix: bool = False) -> dict[str, Any]:
    """Load repository definitions only; no package source or generated values read."""
    text = (ROOT / "tools/oracle" / name).read_text()
    if prefix:
        marker = "# ---------------------------------------------------------------- Q9:"
        text = text.split(marker)[0]
    env.setdefault("__builtins__", __builtins__)
    tree = ast.parse(text)
    nodes = [node for node in tree.body if isinstance(node, ast.FunctionDef)]
    if prefix:
        nodes = [node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.Assign))]
    future = ast.ImportFrom(module="__future__", names=[ast.alias(name="annotations")], level=0)
    code = ast.fix_missing_locations(ast.Module(body=[future, *nodes], type_ignores=[]))
    types.FunctionType(compile(code, name, "exec"), env)()
    return env


EXACT = definitions("oracle.py", {"math": math, "Fraction": Fraction}, prefix=True)
# Fraction kernels are independent of the optional 50-digit package route.
all_defs = definitions(
    "oracle.py", EXACT | {"mpmath": mp, "mpf": mp.mpf if mp is not None else None},
)
EXACT.update({k: v for k, v in all_defs.items()
              if k.startswith("_fraction") or k == "discrepancy_exact"})
oracle = types.SimpleNamespace(**EXACT)
extras = {"math": math, "Fraction": Fraction, "Q": Fraction, "oracle": oracle,
          "np": np, "MASK": MASK, "bisect": importlib.import_module("bisect")}
weighted = definitions("gen_weighted_discrepancy.py", extras.copy())
symmetric = definitions("gen_symmetric_unanchored.py", extras.copy())
star = definitions("gen_star.py", extras.copy())
criterion = definitions("gen_lattice_criterion.py", extras.copy())
cbc = definitions("gen_cbc.py", extras.copy())
lms = definitions("gen_lms_sobol.py", extras.copy())
interlace = definitions("gen_interlaced.py", extras.copy())
# The existing permutation oracle uses @cache and np_mix64.
extras["cache"] = importlib.import_module("functools").cache
mixenv = definitions("gen_fixtures.py", extras.copy())
extras["np_mix64"] = mixenv["np_mix64"]
permuted = definitions("gen_permuted_halton.py", extras.copy())
if np is None:
    def permutation_exact(n: int, base: int, seed: int) -> tuple[int, int]:
        """Return the exact permuted radical inverse of n as (numerator, denominator)."""
        num = 0
        for i in range(EXACT["scramble_digits"](base)):
            n, digit = divmod(n, base)
            num = num * base + permuted["permutation"](base, seed, i)[digit]
        return num, base ** EXACT["scramble_digits"](base)
    permuted["exact"] = permutation_exact

# (type, n) already drawn: each fresh row key appears once.
USED_N = set()
FLOATS = {"f32": ctypes.c_float, "f64": ctypes.c_double}


OLD = []
for folder in ("fixtures", "data"):
    for path in sorted((ROOT / "tests" / folder).glob("*.tsv")):
        lines = [line.split("\t") for line in path.read_text().splitlines()
                 if line and not line.startswith("#")]
        if lines:
            kind_cell = {"_kind": "f32" if "_f32" in path.stem else "f64"}
            OLD.extend(dict(zip(lines[0], row, strict=True)) | kind_cell for row in lines[1:])
# Conservative indexed input witnesses: reject even unrelated functions' indices.
OLD_INDICES = {r[key] for r in OLD for key in ("n", "i") if key in r}
# `--prior DIR` (repeatable) adds the inputs of denser oracle tables, for example the output of
# `gen_fixtures.py --density 10 --out DIR`, so a fresh input is also absent from those tables.
PRIOR = []
for position, word in enumerate(sys.argv[1:-1], start=1):
    if word == "--prior":
        for path in sorted(Path(sys.argv[position + 1]).glob("*.tsv")):
            lines = [line.split("\t") for line in path.read_text().splitlines()
                     if line and not line.startswith("#")]
            PRIOR.extend(dict(zip(lines[0], row, strict=True)) for row in lines[1:] if lines)
OLD_INDICES |= {r[key] for r in PRIOR for key in ("n", "i") if key in r}
OLD_FLOATS = {FLOATS[kind](float(v)).value.hex() for r in (*OLD, *PRIOR)
              for key in ("point", "points", "weights", "shift", "x", "g")
              for v in r.get(key, "").split(",") if v and v != "-"
              for kind in ("f32", "f64") if v not in ("nan", "inf", "-inf")}


class SeededRandom(random.Random):
    """The seeded Mersenne generator that makes the test points; it is not for secrets."""


def fresh_float(kind: str, rng: random.Random) -> float:
    """Draw a float of the type that no prior table holds (freshness witness for float inputs)."""
    while True:
        value = FLOATS[kind](rng.random()).value
        if float(value).hex() not in OLD_FLOATS:
            return value


def sequence(
    fn: str, args: tuple[int, int, int, int, str],
) -> tuple[list[Any], int, int, list[Any] | None]:
    """Return the exact point of one sequence function, its a and b columns and route X."""
    n, seed, dim, sample, kind = args
    a, b, x = seed, 0, None
    direct = {"halton_point": (EXACT["halton_point"], (n, dim, kind)),
              "scrambled_halton_point": (EXACT["scrambled_halton_point"], (n, dim, seed, kind)),
              "owen_sobol_point": (EXACT["owen_sobol_point"], (n, dim, seed, kind)),
              "leaped_halton_point": (EXACT["halton_point"], (n * 3, dim, kind)),
              "hammersley_point": (EXACT["hammersley_point"], (n, n + 137, dim, kind))}
    if fn in direct:
        function, arguments = direct[fn]
        values = function(*arguments)
        a = {"leaped_halton_point": 3, "hammersley_point": n + 137}.get(fn, seed)
    elif fn in ("halton_points", "sobol_points_with"):
        a = 2
        point = EXACT["halton_point" if fn == "halton_points" else "sobol_point"]
        values = [v for i in range(a) for v in point(n + i, dim, kind)]
    elif fn.startswith("permuted"):
        values = [EXACT["truncate"](*permuted["exact"](n, EXACT["PRIMES"][j],
                                                       EXACT["dimension_seed"](seed, j)), kind)
                  for j in range(dim)]
    else:
        ints = [EXACT["sobol_u64"](n, j) for j in range(dim)]
        if fn.startswith("digital"):
            ints = [v ^ EXACT["mix64"](EXACT["dimension_seed"](seed, j))
                    for j, v in enumerate(ints)]
        elif fn.startswith("lms"):
            ints = [lms["lms_value"](v, EXACT["dimension_seed"](seed, j))
                    for j, v in enumerate(ints)]
            if np is not None:
                x = [lms["matrix_value"](EXACT["sobol_u64"](n, j), EXACT["dimension_seed"](seed, j))
                     for j in range(dim)]
        elif fn.startswith("interlaced"):
            a = 2 + sample % 3
            ints = [interlace["exact_value"](n, a, j) for j in range(dim)]
            if np is not None:
                x = interlace["numpy_values"](n, a, dim)
        values = ints if "u64" in fn else [EXACT["unit_from_u64"](v, kind) for v in ints]
        if x is not None and "u64" not in fn:
            x = [EXACT["unit_from_u64"](v, kind) for v in x]
    return values, a, b, x


def numpy_discrepancy(method: str, pts: list[list[float]]) -> float:
    """Return the squared kernel discrepancy of pts in NumPy float64 (route X)."""
    assert np is not None
    p = np.array(pts, dtype=np.float64)
    n, dim = p.shape
    a, b = p[:, None, :], p[None, :, :]
    delta, u = np.abs(a - b), np.abs(p - 0.5)
    constants = {"l2_star": (1 / 3, 2 ** (1 - dim)), "centered": (13 / 12, 2),
                 "wrap_around": (4 / 3, 0), "mixture": (19 / 12, 2)}
    constant, coefficient = constants[method]
    f = {"l2_star": 1 - p * p, "centered": 1 + u / 2 - u * u / 2,
         "wrap_around": np.ones_like(p), "mixture": 5 / 3 - u / 4 - u * u / 4}[method]
    g = {"l2_star": 1 - np.maximum(a, b),
         "centered": 1 + np.abs(a - 0.5) / 2 + np.abs(b - 0.5) / 2 - delta / 2,
         "wrap_around": 1.5 - delta * (1 - delta),
         "mixture": 15 / 8 - np.abs(a - 0.5) / 4 - np.abs(b - 0.5) / 4 - 3 * delta / 4
         + delta * delta / 2}[method]
    return ((-1 if method == "wrap_around" else 1) * constant ** dim
            - coefficient * np.prod(f, axis=1).mean() + np.prod(g, axis=2).sum() / (n * n))


def float_radical(n: int, base: int) -> float:
    """Return the radical inverse of n in base by the float digit recursion."""
    digits = []
    while n:
        n, digit = divmod(n, base)
        digits.append(digit)
    value = 0.0
    for digit in reversed(digits):
        value = (digit + value) / base
    return value


def permutation_route(fn: str, args: Call, seed: int) -> list[Any] | None:
    """Return route X of the scrambled and permuted radical inverse functions, else None."""
    n, a, dim, _inp, _weights = args
    if fn == "radical_inverse_exact":
        q = mixenv["recursive_radical_inverse"](n, a)
        den = 1
        while den <= n:
            den *= a
        return [int(q * den), den]
    if fn not in ("scrambled_radical_inverse", "scrambled_halton_point",
                  "permuted_radical_inverse", "permuted_halton_point"):
        return None
    result = []
    for j in range(1 if "inverse" in fn else dim):
        base = a if "inverse" in fn else EXACT["PRIMES"][j]
        key = seed if "inverse" in fn else EXACT["dimension_seed"](a, j)
        if fn.startswith("scrambled"):
            result.append(float(mixenv["table_scrambled"](n, base, key)))
        else:
            index, num = n, 0.0
            for position in range(EXACT["scramble_digits"](base)):
                index, digit = divmod(index, base)
                num += (permuted["numpy_permutation"](base, key, position)[digit]
                        / base ** (position + 1))
            result.append(num)
    return result


def vector_route(fn: str, args: Call, _seed: int) -> list[Any] | None:
    """Return route X of nth_prime, the lattice criterion and the lattice points, else None."""
    assert np is not None
    n, a, _dim, inp, weights = args
    if fn == "nth_prime":
        flags = np.ones(7920, dtype=bool)
        flags[:2] = False
        for p in range(2, 90):
            if flags[p]:
                flags[p * p::p] = False
        return [int(np.flatnonzero(flags)[n])]
    if fn == "lattice_criterion":
        r = np.arange(a, dtype=np.int64)
        q = (a * a - 6 * r * (a - r)).astype(np.float64) / (a * a)
        products = np.ones(a)
        for g, weight in zip(inp, weights, strict=True):
            products *= 1 + weight * q[(r * (g % a)) % a]
        return [float(products.mean() - 1)]
    if fn not in ("lattice_point", "shifted_lattice_point",
                  "embedded_lattice_point", "embedded_lattice_point_u64"):
        return None
    generators = np.array(inp, dtype=object)
    if fn.startswith("embedded"):
        bits = np.unpackbits(np.array([n], dtype=">u8").view(np.uint8))[-a:][::-1]
        k = sum(int(bit) * 2 ** (a - 1 - i) for i, bit in enumerate(bits))
        values = (k * generators) % (1 << a)
        return ([int(v) for v in values] if fn.endswith("u64")
                else [int(v) / (1 << a) for v in values])
    values = ((n % a) * (generators % a)) % a
    if fn == "shifted_lattice_point":
        shifts = np.array([int(np.floor(np.ldexp(v, 64))) for v in weights], dtype=object)
        return [int(v) / (a << 64) for v in ((values * (1 << 64) + shifts * a) % (a << 64))]
    return [int(v) / a for v in values]


def sequence_route(fn: str, args: Call, _seed: int) -> list[Any] | None:
    """Return route X of the Owen and Sobol sequence functions, else None."""
    assert np is not None
    n, a, dim, _inp, _weights = args
    if fn == "owen_van_der_corput":
        reverse = int(f"{n:064b}"[::-1], 2)
        return [mixenv["np_owen"]([reverse], a)[0] / (1 << 64)]
    if fn not in ("sobol_point", "sobol_point_u64", "sobol_point_with", "sobol_point_u64_with",
                  "sobol_points_with", "owen_sobol_point", "digital_shift_sobol_point"):
        return None
    directions = np.array([EXACT["sobol_v"](j) for j in range(dim)], dtype=np.uint64)
    result = []
    for index in range(n, n + (a if fn == "sobol_points_with" else 1)):
        mask = np.array([(index >> k) & 1 for k in range(64)], dtype=bool)
        values = np.bitwise_xor.reduce(directions[:, mask], axis=1)
        if fn == "owen_sobol_point":
            values = [mixenv["np_owen"]([int(v)], EXACT["dimension_seed"](a, j))[0]
                      for j, v in enumerate(values)]
        elif fn == "digital_shift_sobol_point":
            values ^= np.array([int(mixenv["np_mix64"](np.uint64(EXACT["dimension_seed"](a, j))))
                                for j in range(dim)], dtype=np.uint64)
        result.extend(int(v) if "u64" in fn else int(v) / (1 << 64) for v in values)
    return result


def package_value(fn: str, args: Call, seed: int = 0) -> list[Any] | None:
    """Return route X of one call: float digit recursion first, then the NumPy routes."""
    n, a, dim, _inp, _weights = args
    primes = EXACT["PRIMES"]
    direct = {"unit_from_u64": lambda: [n / (1 << 64)],
              "radical_inverse": lambda: [float_radical(n, a)],
              "van_der_corput": lambda: [float_radical(n, 2)],
              "halton_point": lambda: [float_radical(n, b) for b in primes[:dim]],
              "leaped_halton_point": lambda: [float_radical(n * a, b) for b in primes[:dim]],
              "hammersley_point": lambda: [n / a] + [float_radical(n, b)
                                                     for b in primes[:dim - 1]],
              "korobov_generator": lambda: [math.prod([n] * j) % a for j in range(dim)]}
    if fn in direct:
        point = direct[fn]()
    elif fn == "halton_points":
        point = [float_radical(n + i, b) for i in range(a) for b in primes[:dim]]
    else:
        point = None
    if point is not None:
        return point
    if np is None:
        return None
    mix = mixenv["np_mix64"]
    integer = {"mix64": int(mix(np.uint64(n))),
               "dimension_seed": int(mix(np.uint64(n) ^ mix(np.uint64(dim + 1)))),
               "owen_scramble_u64": mixenv["np_owen"]([n], a)[0]}
    if fn in integer:
        return [integer[fn]]
    return next((value for route in (permutation_route, vector_route, sequence_route)
                 if (value := route(fn, args, seed)) is not None), None)

# Package routes M (mpmath, 50 digits) and S (scipy.stats.qmc public API). They are evaluated from
# the call inputs, not copied from the EXACT or X columns. "-" in a cell: the package has no route
# for that function.
MP_FUNCTIONS = ("unit_from_u64", "van_der_corput", "radical_inverse", "halton_point",
                "leaped_halton_point", "hammersley_point", "halton_points", "lattice_point",
                "shifted_lattice_point", "embedded_lattice_point", "lattice_criterion",
                "l2_star_discrepancy_squared", "centered_discrepancy_squared",
                "wrap_around_discrepancy_squared", "mixture_discrepancy_squared")
SP_FUNCTIONS = ("van_der_corput", "halton_point", "leaped_halton_point", "hammersley_point",
                "halton_points", "l2_star_discrepancy_squared", "centered_discrepancy_squared",
                "wrap_around_discrepancy_squared", "mixture_discrepancy_squared")
DISCREPANCY = {"l2_star": "L2-star", "centered": "CD", "wrap_around": "WD", "mixture": "MD"}


def mp_radical(n: int, base: int) -> object:
    """Return the radical inverse of n in base as an mpmath number at the working precision."""
    value, scale = mp.mpf(0), mp.mpf(1)
    while n:
        n, digit = divmod(n, base)
        scale /= base
        value += digit * scale
    return value


def mp_lattice_criterion(a: int, inp: Sequence[int], weights: Sequence[float]) -> list[Any]:
    """Return the lattice criterion of generator inp with weights as one mpmath number."""
    total = mp.mpf(0)
    for r in range(a):
        product = mp.mpf(1)
        for g, w in zip(inp, weights, strict=True):
            x = mp.frac(mp.mpf(r * (g % a)) / a)
            product *= 1 + mp.mpf(w) * (1 - 6 * x * (1 - x))
        total += product
    return [total / a - 1]


def embedded_mp(n: int, a: int, inp: Sequence[int]) -> list[Any]:
    """Return the embedded lattice point of n in 2^a points as mpmath numbers."""
    return [mp.frac(mp.mpf(int(f"{n % (1 << a):0{a}b}"[::-1], 2)) * g / mp.mpf(2) ** a)
            for g in inp]


def mp_route(fn: str, args: Call) -> list[float] | None:
    """Evaluate mpmath at 50 digits; return floats rounded to nearest from the 50-digit value."""
    if mp is None or fn not in MP_FUNCTIONS:
        return None
    n, a, dim, inp, weights = args
    primes = EXACT["PRIMES"]
    radical = {
        "unit_from_u64": lambda: [mp.mpf(n) / mp.mpf(2) ** 64],
        "van_der_corput": lambda: [mp_radical(n, 2)],
        "radical_inverse": lambda: [mp_radical(n, a)],
        "halton_point": lambda: [mp_radical(n, b) for b in primes[:dim]],
        "leaped_halton_point": lambda: [mp_radical(n * a, b) for b in primes[:dim]],
        "hammersley_point": lambda: [mp.mpf(n) / a, *(mp_radical(n, b) for b in primes[:dim - 1])],
        "halton_points": lambda: [mp_radical(n + i, b) for i in range(a) for b in primes[:dim]],
        "lattice_point": lambda: [mp.frac(mp.mpf(n % a) * (g % a) / a) for g in inp],
        "shifted_lattice_point": lambda: [mp.frac(mp.mpf(n % a) * (g % a) / a + mp.mpf(w))
                                          for g, w in zip(inp, weights, strict=True)],
        "embedded_lattice_point": lambda: embedded_mp(n, a, inp),
        "lattice_criterion": lambda: mp_lattice_criterion(a, inp, weights),
    }
    with mp.workdps(50):
        if fn in radical:
            values = radical[fn]()
        else:
            pts = [inp[i:i + dim] for i in range(0, len(inp), dim)]
            values = [all_defs["discrepancy"](fn.removesuffix("_discrepancy_squared"), pts)[0]]
        return [float(v) for v in values]


SP_INDEX_LIMIT = 1 << 31


def sp_index(fn: str, n: int, a: int) -> int:
    """Return the largest scipy engine index that one call needs."""
    return n * a if fn == "leaped_halton_point" else n + a if fn == "halton_points" else n


def sp_halton(index: int, d: int, count: int = 1) -> list[float]:
    """Return count unscrambled scipy Halton points of dimension d from index, flattened."""
    qmc = importlib.import_module("scipy.stats.qmc")
    return [float(v) for row in qmc.Halton(d=d, scramble=False).fast_forward(index).random(count)
            for v in row]


def sp_van_der_corput(n: int) -> list[float]:
    """Return the van der Corput point of n from the one-dimensional scipy Sobol engine."""
    # scipy's Sobol runs in Gray-code order; natural index n is at Gray position g with
    # g ^ (g >> 1) == n.
    qmc = importlib.import_module("scipy.stats.qmc")
    index, shift = n, n >> 1
    while shift:
        index ^= shift
        shift >>= 1
    engine = qmc.Sobol(d=1, scramble=False)
    # scipy's fast_forward(0) raises OverflowError (D3.5 index 0): the first point needs no skip.
    return [float((engine.fast_forward(index) if index else engine).random(1)[0][0])]


def sp_route(fn: str, args: Call) -> list[float] | None:
    """Evaluate scipy.stats.qmc public engines and discrepancy.

    Sobol is used in one dimension only.
    """
    if scipy is None or fn not in SP_FUNCTIONS:
        return None
    n, a, dim, inp, _weights = args
    points = {"van_der_corput": lambda: sp_van_der_corput(n),
              "halton_point": lambda: sp_halton(n, dim),
              "leaped_halton_point": lambda: sp_halton(n * a, dim),
              "hammersley_point": lambda: [n / a, *sp_halton(n, dim - 1)],
              "halton_points": lambda: sp_halton(n, dim, a)}
    if fn in points:
        # scipy's fast_forward does not end at the D3.5 indices 2^32 and above: no sp cell there.
        return points[fn]() if sp_index(fn, n, a) < SP_INDEX_LIMIT else None
    qmc = importlib.import_module("scipy.stats.qmc")
    pts = [inp[i:i + dim] for i in range(0, len(inp), dim)]
    method = fn.removesuffix("_discrepancy_squared")
    value = float(qmc.discrepancy(pts, method=DISCREPANCY[method]))
    return [value * value if method == "l2_star" else value]


def package_routes(fn: str, call: Call) -> tuple[list[float] | None, list[float] | None]:
    """Return the mp and sp cells of one call; each is present exactly for its listed functions."""
    mpv, spv = mp_route(fn, call), sp_route(fn, call)
    assert mp is None or (mpv is not None) == (fn in MP_FUNCTIONS), fn
    sp_listed = fn in SP_FUNCTIONS and sp_index(fn, call[0], call[1]) < SP_INDEX_LIMIT
    assert scipy is None or (spv is not None) == sp_listed, fn
    return mpv, spv


def fresh_n(kind: str, rng: random.Random) -> int:
    """Draw a fresh index for the type: absent from the prior tables and not drawn before."""
    n = rng.randrange(1024, 4096) if scipy is not None else rng.randrange(1 << 40, 1 << 50)
    while str(n) in OLD_INDICES or (kind, n) in USED_N:
        n += 1
    USED_N.add((kind, n))
    return n


def cells(values: Sequence[Any] | None) -> str:
    """Join values with commas, or return "-" for an empty or absent cell."""
    return ",".join(map(str, values)) if values else "-"


def sample_rows(
    kind: str, sample: int, rng: random.Random, grid: str | None = None,
) -> list[tuple[Any, ...]]:
    """Return the rows of one sample of the type, or of one grid row when grid is given."""
    output = []
    n = fresh_n(kind, rng)
    seed, dim, base = rng.randrange(1 << 64), 3, (3, 7, 251)[sample % 3]
    g = [rng.randrange(1 << 63, 1 << 64) for _ in range(dim)]
    weights = [fresh_float(kind, rng) for _ in range(dim)]
    shifts = [fresh_float(kind, rng) for _ in range(dim)]

    def add(fn: str, values: Sequence[Any], **args: object) -> None:
        """Append one row for fn with the given column overrides."""
        defaults = {"a": 0, "b": 0, "d": dim, "inp": (), "w": (),
                    "k": 0, "scale": 1, "x": None, "index": n}
        assert not args.keys() - defaults.keys()
        defaults.update(args)
        a, b, d, inp, w, k, scale, x, index = defaults.values()
        if k:
            k = max(int(r["k"]) for r in OLD if r.get("function") == fn
                    and r.get("_kind") == kind and r.get("k", "").isdigit())
        else:
            k = 0
        # Every call carries a freshness witness checked against protected data.
        # D3.5 prescribes the extreme indices and D3.11 the corners 0 and 1: those are not fresh
        # by design.
        if grid == "D3.5":
            assert index in D35_INDICES
        elif fn == "nth_prime":
            assert not any(r.get("function") == fn and r.get("n") == str(index) for r in OLD)
        elif (inp and isinstance(inp[0], float)) or fn in ("cbc_generator", "lattice_criterion"):
            assert all(float(v).hex() not in OLD_FLOATS for v in (*inp, *w) if 0 < v < 1)
        else:
            assert str(index) not in OLD_INDICES
        x = package_value(fn, (index, a, d, inp, w), seed=b) if x is None else x
        assert np is None or x is not None, fn
        mpv, spv = package_routes(fn, (index, a, d, inp, w))
        output.append((fn, kind, index, a, b, d, *(cells(v) for v in (inp, w, values)),
                       k, scale, *(",".join(map(str, v)) if v is not None else "-"
                                   for v in (x, mpv, spv))))

    if grid is not None:
        grid_rows(kind, sample, rng, grid, add)
        return output
    for fn in ("mix64", "unit_from_u64", "van_der_corput"):
        value = EXACT[fn](n) if fn == "mix64" else EXACT[fn](n, kind)
        add(fn, [value], d=1)
    add("dimension_seed", [EXACT["dimension_seed"](n, dim)], d=dim)
    prescribed_rows(kind, sample, rng, (seed, dim), add)
    radical_rows(kind, (n, base, seed), add)
    add("owen_scramble_u64", [EXACT["owen_scramble_u64"](n, seed)], a=seed, d=1)
    add("owen_van_der_corput", [EXACT["owen_van_der_corput"](n, seed, kind)], a=seed, d=1)
    for fn in ("halton_point", "scrambled_halton_point", "leaped_halton_point",
               "hammersley_point", "halton_points", "sobol_point", "sobol_point_u64",
               "sobol_point_with", "sobol_point_u64_with", "sobol_points_with",
               "owen_sobol_point", "permuted_halton_point", "digital_shift_sobol_point",
               "lms_sobol_point", "lms_sobol_point_u64",
               "interlaced_sobol_point", "interlaced_sobol_point_u64"):
        values, a, b, x = sequence(fn, (n, seed, dim, sample, kind))
        add(fn, values, a=a, b=b, x=x)
    lattice_rows(kind, sample, (n, dim, g, shifts), add)
    quality_rows(kind, sample, rng, (g, weights), add)
    return output


def radical_rows(kind: str, parameters: tuple[int, int, int], add: Add) -> None:
    """Add the exact and float radical inverse rows for one fresh index."""
    n, base, seed = parameters
    add("radical_inverse_exact", list(EXACT["radical_inverse_exact"](n, base)), a=base, d=1)
    for fn in ("radical_inverse", "scrambled_radical_inverse", "permuted_radical_inverse"):
        if fn == "radical_inverse":
            value = EXACT[fn](n, base, kind)
        elif fn == "scrambled_radical_inverse":
            value = EXACT[fn](n, base, seed, kind)
        else:
            value = EXACT["truncate"](*permuted["exact"](n, base, seed), kind)
        add(fn, [value], a=base, b=seed, d=1)


def lattice_rows(
    kind: str, sample: int, parameters: tuple[int, int, list[int], list[float]], add: Add,
) -> None:
    """Add the rank-1, shifted and embedded lattice rows for one fresh index."""
    n, dim, g, shifts = parameters
    modulus = (97, (1 << 32) + 15, MASK - 58)[sample % 3]
    add("lattice_point", EXACT["lattice_point"](n, modulus, g, kind), a=modulus, inp=g)
    add("korobov_generator", EXACT["korobov"](n, modulus, dim), a=modulus)
    add("shifted_lattice_point", EXACT["shifted_lattice_point"](n, modulus, g, shifts, kind),
        a=modulus, inp=g, w=shifts)
    m = (1, 32, 63)[sample % 3]
    nums = [(int(f"{n % (1 << m):0{m}b}"[::-1], 2) * v) % (1 << m) for v in g]
    add("embedded_lattice_point_u64", nums, a=m, inp=g)
    add("embedded_lattice_point", [EXACT["truncate"](v, 1 << m, kind) for v in nums], a=m, inp=g)


def prescribed_rows(
    kind: str, sample: int, rng: random.Random, parameters: tuple[int, int], add: Add,
) -> None:
    """Add the rows that bring D2.1, D2.11 and D2.12 to the sizes of docs/sverif/dod.md."""
    seed, dim = parameters
    # D2.11 and D2.12 prescribe 100 inputs per type: a second fresh index per sample.
    m2 = rng.randrange(1 << 50, 1 << 62)
    while str(m2) in OLD_INDICES:
        m2 += 1
    add("mix64", [EXACT["mix64"](m2)], d=1, index=m2)
    add("dimension_seed", [EXACT["dimension_seed"](m2, dim)], d=dim, index=m2)
    add("owen_scramble_u64", [EXACT["owen_scramble_u64"](m2, seed)], a=seed, d=1, index=m2)
    add("owen_van_der_corput", [EXACT["owen_van_der_corput"](m2, seed, kind)],
        a=seed, d=1, index=m2)
    # D2.1: the prescribed bases at indices just below 2^32, 2^53 and 2^64 - 1.
    near = D21_NEAR[sample % 3] - rng.randrange(1, 1 << 20)
    while str(near) in OLD_INDICES:
        near -= 1
    d21_base = D21_BASES[sample % 6]
    # scipy Sobol stops at 2^30 points, so route X is the float digit recursion here.
    add("radical_inverse", [EXACT["radical_inverse"](near, d21_base, kind)], a=d21_base, d=1,
        index=near, x=[float_radical(near, d21_base)])
    prime_index = PRIME_INDICES[sample]
    add("nth_prime", [EXACT["PRIMES"][prime_index]], d=1, index=prime_index)


# D3.5: the extreme indices; every point function that accepts every u64 is called there.
D35_INDICES = (0, 1, 1 << 32, 1 << 53, MASK)
D35_FUNCTIONS = ("halton_point", "scrambled_halton_point", "sobol_point", "sobol_point_u64",
                 "owen_sobol_point", "permuted_halton_point", "digital_shift_sobol_point",
                 "lms_sobol_point", "lms_sobol_point_u64")
# D2.3 and D2.13: coordinates 0..999 of 20 fresh n per type.
GRID_DIM = 1000
# D3.8: lattice moduli at the ends of the range.
D38_MODULI = (1, MASK, MASK - 58)


def grid_rows(kind: str, sample: int, rng: random.Random, grid: str, add: Add) -> None:
    """Add one row of a D2.x or D3.x grid of docs/sverif/dod.md."""
    if grid == "D3.5":
        n = D35_INDICES[sample % len(D35_INDICES)]
        seed = rng.randrange(1 << 64)
        for fn in ("unit_from_u64", "van_der_corput"):
            add(fn, [EXACT[fn](n, kind)], d=1, index=n)
        add("radical_inverse", [EXACT["radical_inverse"](n, 2, kind)], a=2, d=1, index=n,
            x=[float_radical(n, 2)])
        for fn in D35_FUNCTIONS:
            values, a, b, x = sequence(fn, (n, seed, 3, sample, kind))
            add(fn, values, a=a, b=b, x=x, index=n)
        g = [1, 3, 5]
        add("lattice_point", EXACT["lattice_point"](n, MASK - 58, g, kind), a=MASK - 58, inp=g,
            index=n)
        return
    n = fresh_n(kind, rng)
    if grid in ("D2.3", "D2.13"):
        fn = "halton_point" if grid == "D2.3" else "sobol_point_u64"
        values, a, b, x = sequence(fn, (n, 0, GRID_DIM, sample, kind))
        add(fn, values, a=a, b=b, x=x, d=GRID_DIM, index=n)
    elif grid == "D2.10":
        modulus = (97, (1 << 32) + 15, MASK - 58)[sample % 3]
        g = [rng.randrange(1 << 63, 1 << 64) for _ in range(3)]
        below = 2.0 ** -(65 + sample % 40)
        top = 1.0 - (2.0 ** -24 if kind == "f32" else 2.0 ** -53)
        shifts = ([top, below * (1 + rng.random()), 0.0][sample % 3:]
                  + [top, below * (1 + rng.random()), 0.0][:sample % 3])
        shifts = [float(FLOATS[kind](v).value) for v in shifts]
        add("shifted_lattice_point", EXACT["shifted_lattice_point"](n, modulus, g, shifts, kind),
            a=modulus, inp=g, w=shifts, index=n)
    elif grid == "D3.8":
        modulus = D38_MODULI[sample % 3] if sample < 3 else 97
        g = [rng.randrange(1, 1 << 64) for _ in range(3)]
        index = n if sample < 3 else n + 97 * (sample + 1)
        while sample >= 3 and (str(index) in OLD_INDICES or (kind, index) in USED_N):
            index += 97
        add("lattice_point", EXACT["lattice_point"](index, modulus, g, kind),
            a=modulus, inp=g, index=index)
    elif grid == "D3.11":
        set_dim = 1 + sample % 3
        corner = [[float(v) for v in f"{i:0{set_dim}b}"] for i in range(1 << set_dim)]
        single = [[fresh_float(kind, rng) for _ in range(set_dim)]]
        equal = single * (2 + sample % 5)
        pts = (corner, single, equal)[sample // 3 % 3]
        flat = list(chain.from_iterable(pts))
        for method in ("l2_star", "centered", "wrap_around", "mixture"):
            value = all_defs["discrepancy_exact"](method, pts)
            add(method + "_discrepancy_squared", [float(value)], d=set_dim, inp=flat, k=1024,
                scale=4 ** set_dim,
                x=[float(numpy_discrepancy(method, pts))] if np is not None else None, index=n)


# Grid name and rows per type of each D2.x or D3.x grid that the generator writes.
GRIDS = (("D2.3", 20), ("D2.13", 20), ("D2.10", 12), ("D3.5", 5), ("D3.8", 6), ("D3.11", 9))


def quality_rows(
    kind: str, sample: int, rng: random.Random, parameters: tuple[list[int], list[float]],
    add: Add,
) -> None:
    """Add the lattice criterion, CBC and discrepancy rows of one sample."""
    g, weights = parameters
    small_n = (17, 19, 23)[sample % 3]
    exact, _products = criterion["evaluate"](small_n, g, list(map(Fraction, weights)))
    add("lattice_criterion", [float(exact)], a=small_n, inp=g, w=weights, k=256,
        scale=math.prod(1 + v for v in weights))
    vector, errors, near = cbc["exact_cbc"](small_n, list(map(Fraction, weights)))
    assert not near
    if np is not None:
        bits = 32 if kind == "f32" else 64
        xvector, xerrors = cbc["mirror"](small_n, list(map(Fraction, weights)), bits)
    else:
        xvector, xerrors = (vector, [None])
    assert vector == xvector
    add("cbc_generator", [*vector, float(errors[-1])], a=small_n, w=weights, k=256,
        scale=math.prod(1 + v for v in weights),
        x=[*xvector, xerrors[-1]] if np is not None else None)

    # D2.16: sets with n in 1..60 and dim in 1..8 for the four kernel discrepancies.
    set_n, set_dim = 1 + (sample * 37) % 60, 1 + sample % 8
    kernel_pts = [[fresh_float(kind, rng) for _ in range(set_dim)] for _ in range(set_n)]
    kernel_flat = list(chain.from_iterable(kernel_pts))
    for method in ("l2_star", "centered", "wrap_around", "mixture"):
        value = all_defs["discrepancy_exact"](method, kernel_pts)
        add(method + "_discrepancy_squared", [float(value)], d=set_dim, inp=kernel_flat, k=1024,
            scale=4 ** set_dim,
            x=[float(numpy_discrepancy(method, kernel_pts))] if np is not None else None)
    pts = [[fresh_float(kind, rng) for _ in range(2)] for _ in range(sample % 12 + 1)]
    flat = list(chain.from_iterable(pts))
    for j, fn in enumerate(("symmetric_discrepancy_squared", "unanchored_discrepancy_squared")):
        value = symmetric["exact"](pts)[j]
        x = [symmetric["mirror"](pts, kind)[j]] if np is not None else None
        add(fn, [float(value)], d=2, inp=flat, k=256, scale=4, x=x)
    for centered, fn in enumerate(("weighted_l2_star_discrepancy_squared",
                                   "weighted_centered_discrepancy_squared")):
        value = weighted["exact"](pts, weights[:2], centered)
        x = [weighted["projections"](pts, weights[:2], centered)] if np is not None else None
        add(fn, [float(value)], d=2, inp=flat, w=weights[:2], k=256,
            scale=math.prod(1 + v for v in weights[:2]), x=x)
    for d in (1, 2):
        p = [row[:d] for row in pts]
        add(f"star_discrepancy_{d}d", [float(star["exact"](p))], d=d,
            inp=list(chain.from_iterable(p)), k=16,
            x=[star["mirror"](p, kind)] if np is not None else None)


def header_text() -> str:
    """Return the comment header and the column line of the generated table."""
    versions = "; ".join(
        f'{name}: {p.__version__ if p is not None else "UNAVAILABLE (" + REASONS[name] + ")"}'
        for name, p in (("mpmath", mp), ("numpy", np), ("scipy", scipy)))
    # The local calendar date, as date.today() gives it.
    today = dt.datetime.now(dt.UTC).astimezone().date()
    grids = ", ".join(f"{g} x{c}" for g, c in GRIDS)
    return (f"# generator: tools/sverif/fresh_points.py; version: 4; date: {today}\n"
            f"# Python: {platform.python_version()}; {versions}\n"
            "# EXACT: exact integers/Fraction of represented inputs; no crate calls.\n"
            "# X: available NumPy permutation, matrix, interlace, CBC, projection and kernel"
            " routes.\n"
            "# mp: mpmath 50-digit route, rounded to nearest float, for"
            f" {','.join(MP_FUNCTIONS)}.\n"
            "# sp: scipy.stats.qmc unscrambled Halton, one-dimensional Sobol (Gray position) and"
            f" discrepancy, for {','.join(SP_FUNCTIONS)}.\n"
            "# '-' in x, mp or sp: that package has no route for the function; a missing package"
            " is marked in the version line with its reason.\n"
            "# Bounds: O k=0 bit equality; X, mp and sp points <=2*epsilon; otherwise"
            " k*epsilon*scale (shared route rule).\n"
            "# Freshness: unused integer input witness or rounded floating inputs absent from"
            " prior tables"
            f"{' and from the denser tables given with --prior' if PRIOR else ''}.\n"
            f"# Grids (after the sampled rows): {grids} per type; D3.5 indices and D3.11 corners"
            " 0 and 1 are prescribed, not fresh.\n"
            "function\ttype\tn\ta\tb\tdim\tinput\tweights\toracle\tk\tscale\tx\tmp\tsp\n")


if __name__ == "__main__":
    rng = SeededRandom(20261206)
    used_primes = {int(r["n"]) for r in (*OLD, *PRIOR) if r.get("function") == "nth_prime"}
    PRIME_INDICES = rng.sample([i for i in range(1000) if i not in used_primes], SAMPLES)
    output = [row for kind in ("f32", "f64") for sample in range(SAMPLES)
              for row in sample_rows(kind, sample, rng)]
    # The grids use their own stream, so the sampled rows above stay the same.
    grid_rng = SeededRandom(20261207)
    output += [row for kind in ("f32", "f64") for grid, count in GRIDS for sample in range(count)
               for row in sample_rows(kind, sample, grid_rng, grid)]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(header_text() + "\n".join("\t".join(map(str, row)) for row in output) + "\n")
    print(len(output), "fresh call rows ->", OUT)
