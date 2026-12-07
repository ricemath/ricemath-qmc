"""Generate fresh SVERIF references without calling the crate or changing its oracles.

Pure definitions are loaded by AST so exact integer/Fraction routes remain usable
without mpmath. Optional package routes are actually evaluated, never inferred.
"""
import ast
import datetime
import importlib
import math
import platform
import random
import struct
import types
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests/sverif/generated/fresh_points.tsv"
MASK = (1 << 64) - 1


def package(name):
    try:
        return importlib.import_module(name)
    except ImportError:
        return None


np, mp, scipy = (package(name) for name in ("numpy", "mpmath", "scipy"))


def definitions(name, env, *, prefix=False):
    """Load repository definitions only; no package source or generated values read."""
    text = (ROOT / "tools/oracle" / name).read_text()
    if prefix:
        text = text.split("# ---------------------------------------------------------------- Q9:")[0]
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
all_defs = definitions("oracle.py", dict(EXACT, mpmath=mp, mpf=mp.mpf if mp is not None else None))
if mp is not None:
    mp.mp.dps = 50
EXACT.update({k: v for k, v in all_defs.items() if k.startswith("_fraction") or k == "discrepancy_exact"})
oracle = types.SimpleNamespace(**EXACT)
extras = {"math": math, "Fraction": Fraction, "Q": Fraction, "oracle": oracle,
          "np": np, "MASK": MASK, "bisect": importlib.import_module("bisect")}
weighted = definitions("gen_weighted_discrepancy.py", dict(extras))
symmetric = definitions("gen_symmetric_unanchored.py", dict(extras))
star = definitions("gen_star.py", dict(extras))
criterion = definitions("gen_lattice_criterion.py", dict(extras))
cbc = definitions("gen_cbc.py", dict(extras))
lms = definitions("gen_lms_sobol.py", dict(extras))
interlace = definitions("gen_interlaced.py", dict(extras))
# The existing permutation oracle uses @cache and np_mix64.
extras["cache"] = importlib.import_module("functools").cache
mixenv = definitions("gen_fixtures.py", dict(extras))
extras["np_mix64"] = mixenv["np_mix64"]
permuted = definitions("gen_permuted_halton.py", dict(extras))
if np is None:
    def permutation_exact(n, base, seed):
        num = 0
        for i in range(EXACT["scramble_digits"](base)):
            n, digit = divmod(n, base)
            num = num * base + permuted["permutation"](base, seed, i)[digit]
        return num, base ** EXACT["scramble_digits"](base)
    permuted["exact"] = permutation_exact



def rounded(x, kind):
    return struct.unpack("<f", struct.pack("<f", x))[0] if kind == "f32" else float(x)


def tables():
    for folder in ("fixtures", "data"):
        for path in sorted((ROOT / "tests" / folder).glob("*.tsv")):
            lines = [line.split("\t") for line in path.read_text().splitlines()
                     if line and not line.startswith("#")]
            if lines:
                yield from (dict(zip(lines[0], row, strict=True), _kind="f32" if "_f32" in path.stem else "f64") for row in lines[1:])


OLD = list(tables())
# Conservative indexed input witnesses: reject even unrelated functions' indices.
OLD_INDICES = {r[key] for r in OLD for key in ("n", "i") if key in r}
OLD_FLOATS = {rounded(float(v), kind).hex() for r in OLD for key in ("point", "points", "weights", "shift", "x", "g")
              for v in r.get(key, "").split(",") if v and v != "-"
              for kind in ("f32", "f64") if v not in ("nan", "inf", "-inf")}


def encode(values):
    return ",".join(str(v) for v in values) if values else "-"


def trunc(value, kind):
    return EXACT["truncate"](value.numerator, value.denominator, kind)


def sobol_values(fn, args):
    n, seed, dim, sample, kind = args
    a, b, x = seed, 0, None
    ints = [EXACT["sobol_u64"](n, j) for j in range(dim)]
    if fn.startswith("digital"):
        ints = [v ^ EXACT["mix64"](EXACT["dimension_seed"](seed, j)) for j, v in enumerate(ints)]
    elif fn.startswith("lms"):
        ints = [lms["lms_value"](v, EXACT["dimension_seed"](seed, j)) for j, v in enumerate(ints)]
        if np is not None:
            x = [lms["matrix_value"](EXACT["sobol_u64"](n, j), EXACT["dimension_seed"](seed, j)) for j in range(dim)]
    elif fn.startswith("interlaced"):
        a = sample + 2
        ints = [interlace["exact_value"](n, a, j) for j in range(dim)]
        if np is not None:
            x = interlace["numpy_values"](n, a, dim)
    values = ints if "u64" in fn else [EXACT["unit_from_u64"](v, kind) for v in ints]
    if x is not None and "u64" not in fn:
        x = [EXACT["unit_from_u64"](v, kind) for v in x]
    return values, a, b, x


def sequence(fn, args):
    n, seed, dim, _sample, kind = args
    a, b, x = seed, 0, None
    if fn == "halton_point":
        values = EXACT[fn](n, dim, kind)
    elif fn in ("scrambled_halton_point", "owen_sobol_point"):
        values = EXACT[fn](n, dim, seed, kind)
    elif fn == "leaped_halton_point":
        a = 3
        values = EXACT["halton_point"](n * a, dim, kind)
    elif fn == "hammersley_point":
        a = n + 137
        values = EXACT[fn](n, a, dim, kind)
    elif fn in ("halton_points", "sobol_points_with"):
        a = 2
        point = EXACT["halton_point" if fn == "halton_points" else "sobol_point"]
        values = [v for i in range(a) for v in point(n + i, dim, kind)]
    elif fn.startswith("permuted"):
        values = [EXACT["truncate"](*permuted["exact"](n, EXACT["PRIMES"][j], EXACT["dimension_seed"](seed, j)), kind) for j in range(dim)]
    else:
        return sobol_values(fn, args)
    return values, a, b, x


def validate_optional_discrepancy(method, pts, value):
    if mp is not None:
        measured, _scale = all_defs["discrepancy"](method, pts)
        assert abs(measured - mp.mpf(value.numerator) / value.denominator) < mp.mpf("1e-45")
    if scipy is not None:
        qmc = importlib.import_module("scipy.stats.qmc")
        methods = {"l2_star": "L2-star", "centered": "CD", "wrap_around": "WD", "mixture": "MD"}
        measured = qmc.discrepancy(pts, method=methods[method])
        measured = measured ** 2 if method == "l2_star" else measured
        assert abs(measured - float(value)) <= 1024 * 2 ** -52 * 4


def numpy_discrepancy(method, pts):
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
         "mixture": 15 / 8 - np.abs(a - 0.5) / 4 - np.abs(b - 0.5) / 4 - 3 * delta / 4 + delta * delta / 2}[method]
    return (-1 if method == "wrap_around" else 1) * constant ** dim - coefficient * np.prod(f, axis=1).mean() + np.prod(g, axis=2).sum() / (n * n)


def float_radical(n, base):
    digits = []
    while n:
        n, digit = divmod(n, base)
        digits.append(digit)
    value = 0.0
    for digit in reversed(digits):
        value = (digit + value) / base
    return value


def point_route(fn, args):
    n, a, dim, _inp, _weights = args
    direct = {"unit_from_u64": lambda: [n / (1 << 64)],
              "radical_inverse": lambda: [float_radical(n, a)],
              "van_der_corput": lambda: [float_radical(n, 2)],
              "halton_point": lambda: [float_radical(n, b) for b in EXACT["PRIMES"][:dim]],
              "leaped_halton_point": lambda: [float_radical(n * a, b) for b in EXACT["PRIMES"][:dim]],
              "hammersley_point": lambda: [n / a] + [float_radical(n, b) for b in EXACT["PRIMES"][:dim - 1]],
              "korobov_generator": lambda: [math.prod([n] * j) % a for j in range(dim)]}
    if fn == "halton_points":
        return [float_radical(n + i, b) for i in range(a) for b in EXACT["PRIMES"][:dim]]
    return direct[fn]() if fn in direct else None


def permutation_route(fn, args, seed):
    n, a, dim, _inp, _weights = args
    if fn == "radical_inverse_exact":
        q = mixenv["recursive_radical_inverse"](n, a)
        den = a ** len(np.base_repr(n, a))
        return [int(q * den), den]
    if fn not in ("scrambled_radical_inverse", "scrambled_halton_point", "permuted_radical_inverse", "permuted_halton_point"):
        return None
    result = []
    for j in range(1 if "inverse" in fn else dim):
        base = a if "inverse" in fn else EXACT["PRIMES"][j]
        key = seed if "inverse" in fn else EXACT["dimension_seed"](a, j)
        if fn.startswith("scrambled"):
            result.append(float(mixenv["table_scrambled"](n, base, key)))
        else:
            index, num, den = n, 0, 1
            for position in range(EXACT["scramble_digits"](base)):
                index, digit = divmod(index, base)
                num += permuted["numpy_permutation"](base, key, position)[digit] / base ** (position + 1)
                den *= base
            result.append(num)
    return result


def lattice_route(fn, args, _seed):
    n, a, _dim, inp, weights = args
    if fn not in ("lattice_point", "shifted_lattice_point", "embedded_lattice_point", "embedded_lattice_point_u64"):
        return None
    generators = np.array(inp, dtype=object)
    if fn.startswith("embedded"):
        bits = np.unpackbits(np.array([n], dtype=">u8").view(np.uint8))[-a:][::-1]
        k = sum(int(bit) * 2 ** (a - 1 - i) for i, bit in enumerate(bits))
        values = (k * generators) % (1 << a)
        return [int(v) for v in values] if fn.endswith("u64") else [int(v) / (1 << a) for v in values]
    values = ((n % a) * (generators % a)) % a
    if fn == "shifted_lattice_point":
        shifts = np.array([int(np.floor(np.ldexp(v, 64))) for v in weights], dtype=object)
        return [int(v) / (a << 64) for v in ((values * (1 << 64) + shifts * a) % (a << 64))]
    return [int(v) / a for v in values]


def sequence_route(fn, args, _seed):
    n, a, dim, _inp, _weights = args
    if fn == "owen_van_der_corput":
        reverse = int(f"{n:064b}"[::-1], 2)
        return [mixenv["np_owen"]([reverse], a)[0] / (1 << 64)]
    if fn not in ("sobol_point", "sobol_point_u64", "sobol_point_with", "sobol_point_u64_with", "sobol_points_with", "owen_sobol_point", "digital_shift_sobol_point"):
        return None
    directions = np.array([EXACT["sobol_v"](j) for j in range(dim)], dtype=np.uint64)
    result = []
    for index in range(n, n + (a if fn == "sobol_points_with" else 1)):
        mask = np.array([(index >> k) & 1 for k in range(64)], dtype=bool)
        values = np.bitwise_xor.reduce(directions[:, mask], axis=1)
        if fn == "owen_sobol_point":
            values = [mixenv["np_owen"]([int(v)], EXACT["dimension_seed"](a, j))[0] for j, v in enumerate(values)]
        elif fn == "digital_shift_sobol_point":
            values ^= np.array([int(mixenv["np_mix64"](np.uint64(EXACT["dimension_seed"](a, j)))) for j in range(dim)], dtype=np.uint64)
        result.extend(int(v) if "u64" in fn else int(v) / (1 << 64) for v in values)
    return result


def upstream_point(fn, args):
    if scipy is None or fn not in ("radical_inverse", "van_der_corput", "halton_point"):
        return None
    n, a, dim, _inp, _weights = args
    qmc = importlib.import_module("scipy.stats.qmc")
    if fn == "radical_inverse" and a != 2:
        return None
    if fn in ("radical_inverse", "van_der_corput"):
        engine, index = qmc.Sobol(d=1, scramble=False), n
        shift = n >> 1
        while shift:
            index ^= shift
            shift >>= 1
    else:
        engine, index = qmc.Halton(d=dim, scramble=False), n
    engine.fast_forward(index)
    return list(map(float, engine.random(1)[0]))


def package_value(fn, args, seed=0):
    upstream = upstream_point(fn, args)
    if upstream is not None:
        return upstream
    point = point_route(fn, args)
    if point is not None:
        return point
    if np is None:
        return None
    n, a, dim, inp, weights = args
    mix = mixenv["np_mix64"]
    integer = {"mix64": lambda: int(mix(np.uint64(n))),
               "dimension_seed": lambda: int(mix(np.uint64(n) ^ mix(np.uint64(dim + 1)))),
               "owen_scramble_u64": lambda: mixenv["np_owen"]([n], a)[0]}
    if fn in integer:
        return [integer[fn]()]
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
    return next((value for route in (permutation_route, lattice_route, sequence_route)
                 if (value := route(fn, args, seed)) is not None), None)


def route_bound(fn, kind):
    return max(int(r["k"]) for r in OLD if r.get("function") == fn and r.get("_kind") == kind and r.get("k", "").isdigit())


def sample_rows(kind, sample, rng):
    output = []
    n = rng.randrange(1024, 4096) if scipy is not None else rng.randrange(1 << 40, 1 << 50)
    while str(n) in OLD_INDICES:
        n += 1
    seed, dim, base = rng.randrange(1 << 64), 3, (3, 7, 251)[sample]
    g = [rng.randrange(1 << 63, 1 << 64) for _ in range(dim)]
    weights = [rounded(rng.random(), kind) for _ in range(dim)]
    shifts = [rounded(rng.random(), kind) for _ in range(dim)]

    def add(fn, values, **args: object) -> None:
        defaults = {"a": 0, "b": 0, "d": dim, "inp": (), "w": (),
                    "k": 0, "scale": 1, "x": None, "index": n}
        assert not args.keys() - defaults.keys()
        defaults.update(args)
        a, b, d, inp, w, k, scale, x, index = defaults.values()
        k = route_bound(fn, kind) if k else 0
        # Every call carries a freshness witness checked against protected data.
        if fn == "nth_prime":
            assert not any(r.get("function") == fn and r.get("n") == str(index) for r in OLD)
        elif (inp and isinstance(inp[0], float)) or fn in ("cbc_generator", "lattice_criterion"):
            assert all(float(v).hex() not in OLD_FLOATS for v in (*inp, *w) if 0 < v < 1)
        else:
            assert str(index) not in OLD_INDICES
        x = package_value(fn, (index, a, d, inp, w), seed=b) if x is None else x
        assert np is None or x is not None, fn
        output.append((fn, kind, index, a, b, d, encode(inp), encode(w),
                       encode(values), k, scale, encode(x) if x is not None else "-"))

    for fn in ("mix64", "unit_from_u64", "van_der_corput"):
        value = EXACT[fn](n) if fn == "mix64" else EXACT[fn](n, kind)
        add(fn, [value], d=1)
    add("dimension_seed", [EXACT["dimension_seed"](n, dim)], d=dim)
    prime_index = (127, 389, 733)[sample]
    add("nth_prime", [EXACT["PRIMES"][prime_index]], d=1, index=prime_index)
    add("radical_inverse_exact", list(EXACT["radical_inverse_exact"](n, base)), a=base, d=1)
    for fn in ("radical_inverse", "scrambled_radical_inverse", "permuted_radical_inverse"):
        if fn == "radical_inverse":
            value = EXACT[fn](n, base, kind)
        elif fn == "scrambled_radical_inverse":
            value = EXACT[fn](n, base, seed, kind)
        else:
            value = EXACT["truncate"](*permuted["exact"](n, base, seed), kind)
        add(fn, [value], a=base, b=seed, d=1)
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
    modulus = (97, (1 << 32) + 15, MASK - 58)[sample]
    add("lattice_point", EXACT["lattice_point"](n, modulus, g, kind), a=modulus, inp=g)
    add("korobov_generator", EXACT["korobov"](n, modulus, dim), a=modulus)
    add("shifted_lattice_point", EXACT["shifted_lattice_point"](n, modulus, g, shifts, kind), a=modulus, inp=g, w=shifts)
    m = (1, 32, 63)[sample]
    nums = [(int(f"{n % (1 << m):0{m}b}"[::-1], 2) * v) % (1 << m) for v in g]
    add("embedded_lattice_point_u64", nums, a=m, inp=g)
    add("embedded_lattice_point", [EXACT["truncate"](v, 1 << m, kind) for v in nums], a=m, inp=g)
    criterion_rows(sample, g, weights, kind, add)
    discrepancy_rows(kind, sample, rng, weights, add)
    return output


def criterion_rows(sample, g, weights, kind, add):
    small_n = (17, 19, 23)[sample]
    exact, _products = criterion["evaluate"](small_n, g, list(map(Fraction, weights)))
    add("lattice_criterion", [float(exact)], a=small_n, inp=g, w=weights, k=256, scale=math.prod(1 + v for v in weights))
    vector, errors, near = cbc["exact_cbc"](small_n, list(map(Fraction, weights)))
    assert not near
    xvector, xerrors = cbc["mirror"](small_n, list(map(Fraction, weights)), 32 if kind == "f32" else 64) if np is not None else (vector, [None])
    assert vector == xvector
    add("cbc_generator", [*vector, float(errors[-1])], a=small_n, w=weights, k=256, scale=math.prod(1 + v for v in weights), x=[*xvector, xerrors[-1]] if np is not None else None)


def discrepancy_rows(kind, sample, rng, weights, add):
    pts = [[rounded(rng.random(), kind) for _ in range(2)] for _ in range(sample + 1)]
    flat = [v for row in pts for v in row]
    for method in ("l2_star", "centered", "wrap_around", "mixture"):
        value = all_defs["discrepancy_exact"](method, pts)
        validate_optional_discrepancy(method, pts, value)
        add(method + "_discrepancy_squared", [float(value)], d=2, inp=flat, k=1024, scale=4,
            x=[float(numpy_discrepancy(method, pts))] if np is not None else None)
    for j, fn in enumerate(("symmetric_discrepancy_squared", "unanchored_discrepancy_squared")):
        value = symmetric["exact"](pts)[j]
        x = [symmetric["mirror"](pts, kind)[j]] if np is not None else None
        add(fn, [float(value)], d=2, inp=flat, k=256, scale=4, x=x)
    for centered, fn in enumerate(("weighted_l2_star_discrepancy_squared", "weighted_centered_discrepancy_squared")):
        value = weighted["exact"](pts, weights[:2], centered)
        x = [weighted["projections"](pts, weights[:2], centered)] if np is not None else None
        add(fn, [float(value)], d=2, inp=flat, w=weights[:2], k=256, scale=math.prod(1 + v for v in weights[:2]), x=x)
    for d in (1, 2):
        p = [row[:d] for row in pts]
        add(f"star_discrepancy_{d}d", [float(star["exact"](p))], d=d, inp=[v for row in p for v in row], k=16,
            x=[star["mirror"](p, kind)] if np is not None else None)


def main():
    rng = random.Random(20261206)
    output = [row for kind in ("f32", "f64") for sample in range(2)
              for row in sample_rows(kind, sample, rng)]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    versions = "; ".join(f'{name}: {p.__version__ if p is not None else "UNAVAILABLE"}' for name, p in [("mpmath", mp), ("numpy", np), ("scipy", scipy)])
    header = (f"# generator: tools/sverif/fresh_points.py; version: 2; date: {datetime.date.today()}\n"
              f"# Python: {platform.python_version()}; {versions}\n"
              "# EXACT: exact integers/Fraction of represented inputs; no crate calls.\n"
              "# X: available NumPy permutation, matrix, interlace, CBC, projection and kernel routes.\n"
              "# UNAVAILABLE: mpmath 50-digit and scipy package routes when named above.\n"
              "# Bounds: O k=0 bit equality; X points <=2*epsilon; otherwise k*epsilon*scale (shared route rule).\n"
              "# Freshness: unused integer input witness or rounded floating inputs absent from prior tables.\n"
              "function\ttype\tn\ta\tb\tdim\tinput\tweights\toracle\tk\tscale\tx\n")
    OUT.write_text(header + "\n".join("\t".join(map(str, row)) for row in output) + "\n")
    print(len(output), "fresh call rows ->", OUT)


if __name__ == "__main__":
    main()
