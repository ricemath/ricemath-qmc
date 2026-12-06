#!/usr/bin/env python3
"""Fresh oracle points for SVERIF-2 (route O; route X only with --upstream-src).

Imports the oracle modules of tools/oracle (read only), draws inputs that are not in
tests/fixtures/, and writes tests/sverif/generated/fresh_points.tsv. No reference value is typed.
"""
import argparse
import datetime
import importlib
import random
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
mpmath = importlib.import_module("mpmath")
oracle = importlib.import_module("oracle")
oracle.setup()
FIX = ROOT / "tests" / "fixtures"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
U64 = (1 << 64) - 1


def f32(v):
    return struct.unpack("<f", struct.pack("<f", v))[0]


def rows(name):
    lines = [ln.split("\t") for ln in (FIX / name).read_text().splitlines()
             if ln and not ln.startswith("#")]
    return lines[1:]


def kmax(function, t):
    name = "discrepancy.tsv" if t == "f64" else "discrepancy_f32.tsv"
    return max(int(r[7]) for r in rows(name) if r[0] == function)


def upstream_version(path):
    if not path:
        return "none"
    sys.path.insert(0, path)
    try:
        return importlib.import_module("scipy").__version__
    except ImportError as e:  # reported as SKIPPED in the report
        print("SKIPPED upstream:", e, file=sys.stderr)
        return "none"


def gen_radical(rng, t, keys, out):
    # main range, range ends, regime change (n < b, n = b - 1, n = b^2 + 1)
    for b in (2, 3, 7, 7919, 65521, 4294967291):
        ns = [rng.randrange(1, 1 << 20), (1 << 32) + rng.randrange(1, 99),
              (1 << 53) - rng.randrange(1, 99), U64 - rng.randrange(1, 99), b - 1, b ** 2 + 1]
        for n in (min(n, U64) for n in ns):
            if ("radical_inverse", str(n), "1", str(b)) not in keys:
                out.append(("radical_inverse", t, n, b, 1, "-", 0,
                            oracle.radical_inverse(n, b, t), 0))
    for n in (rng.randrange(1 << 20, 1 << 40), (1 << 32) + 7, U64 - 5, (1 << 53) + 3):
        out.append(("van_der_corput", t, n, 2, 1, "-", 0, oracle.van_der_corput(n, t), 0))
    for dim in (1, 7, 100, 1000):
        n = rng.randrange(1, 1 << 30)
        for j, y in enumerate(oracle.halton_point(n, dim, t)):
            if j in (0, 1, dim - 1) or dim == 7:
                out.append(("halton_point", t, n, 0, dim, "-", j, y, 0))


def gen_lattice(rng, t, out):
    # dimension 1: N = 1, small, 2^32, 2^64 - 59, 2^64 - 1
    for big_n in (1, 97, 1 << 32, (1 << 64) - 59, U64):
        for _ in range(3):
            g = rng.randrange(1, big_n) if big_n > 1 else 1
            n = rng.choice([rng.randrange(0, 1 << 40), U64 - rng.randrange(0, 50), big_n + 1])
            out.append(("lattice_point", t, n, big_n, 1, str(g), 0,
                        oracle.lattice_point(n, big_n, [g], t)[0], 0))


def gen_discrepancy(rng, t, sets, out):
    # 5 sets each; set 0 is a single point, set 1 has the corners 0 and 1
    conv = f32 if t == "f32" else float
    for fn, method in (("l2_star_discrepancy_squared", "l2_star"),
                       ("centered_discrepancy_squared", "centered")):
        k = kmax(fn, t)
        for i in range(5):
            n, dim = (1, 2) if i == 0 else (rng.randrange(2, 21), rng.randrange(1, 5))
            pts = [[conv(rng.randrange(0, 1 << 20) / (1 << 20)) for _ in range(dim)]
                   for _ in range(n)]
            if i == 1:
                pts[0] = [conv(0.0)] * dim
                pts[-1] = [conv(1.0)] * dim
            if any(",".join(repr(v) for v in p) in sets for p in pts):
                continue
            val, _scale = oracle.discrepancy(method, pts)
            text = ",".join(repr(v) for p in pts for v in p)
            out.append((fn, t, n, 0, dim, text, 0, val, k))


def write(out, upstream):
    date = datetime.date.today().isoformat()
    with OUT.open("w") as f:
        f.write(f"# generator: tools/sverif/fresh_points.py {date} mpmath "
                f"{mpmath.__version__} upstream {upstream}\n")
        f.write("# input: generator g (lattice_point) or the points (discrepancy), '-' none; "
                "k: tolerance factor of the fixture file of the function (0: bit for bit); "
                "upstream: '-' (none)\n")
        f.write("function\ttype\tn\ta\tdim\tinput\tj\toracle\tk\tupstream\n")
        for fn, t, n, a, dim, inp, j, y, k in out:
            ys = repr(y) if isinstance(y, float) else mpmath.nstr(y, 17, min_fixed=-30, max_fixed=30)
            f.write("\t".join(map(str, (fn, t, n, a, dim, inp, j, ys, k, "-"))) + "\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    upstream = upstream_version(ap.parse_args().upstream_src)
    rng = random.Random(20261206)
    keys = {(r[0], r[2], r[3], r[4]) for name in ("points.tsv", "points_f32.tsv")
            for r in rows(name)}
    sets = {r[2] for r in rows("sets.tsv")}
    out = []
    for t in ("f64", "f32"):
        gen_radical(rng, t, keys, out)
        gen_lattice(rng, t, out)
        gen_discrepancy(rng, t, sets, out)
    write(out, upstream)
    print(len(out), "rows ->", OUT)


if __name__ == "__main__":
    main()
