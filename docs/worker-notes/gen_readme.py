"""Make python/README.md. Run from the repository root. Every example output is run, not typed."""
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, 'tools')
import check_pages as cp

BASE = cp.BASE
stub = Path('python/pyrmathqmc/_native_pyo3.pyi').read_text()
sigs = {}
for m in re.finditer(r"^def (\w+)\((.*?)\) -> (.*?): \.\.\.$", stub, re.M | re.S):
    args = " ".join(m.group(2).split()).rstrip(',')
    sigs[m.group(1)] = f"{m.group(1)}({args}) -> {m.group(3)}"
ftext = Path('docs/pages/functions.md').read_text()
ref = {}
for t, b in cp.sections(ftext):
    p = cp.plain(b)
    if p:
        ref[cp.key(t)] = p
MISSING_PLAIN = {
    'weighted_l2_star_discrepancy_squared': "Gives the squared L2-star discrepancy of a point set when each coordinate has its own weight. Use it when some coordinates matter more than others.",
    'weighted_centered_discrepancy_squared': "Gives the squared centered discrepancy of a point set when each coordinate has its own weight. Use it when some coordinates matter more than others.",
    'symmetric_discrepancy_squared': "Gives the squared symmetric L2 discrepancy of a point set. Use it to compare how even two point sets are.",
    'unanchored_discrepancy_squared': "Gives the squared unanchored L2 discrepancy of a point set. Use it to compare how even two point sets are, with no fixed corner as the start of the boxes.",
    'star_discrepancy_1d': "Gives the star discrepancy of points on a line. The result is exact. Use it when the points have one coordinate.",
    'star_discrepancy_2d': "Gives the star discrepancy of points on a plane. The result is exact. Use it when each point has two coordinates.",
    'cbc_generator': "Builds a generating vector for a lattice rule, one number at a time, and gives its criterion. Use it when you need a good lattice rule for a fixed count of points.",
    'lattice_criterion': "Gives the weighted squared L2 criterion of a lattice rule that you supply. A smaller number means a better rule.",
    'embedded_lattice_point': "Gives one point of a lattice rule that you can extend: the count of points doubles each time. Use it when you do not know the final count of points.",
    'embedded_lattice_point_u64': "Gives the same point as `embedded_lattice_point`, as whole numbers. Use it when you need the exact numerators.",
    'permuted_radical_inverse': "Gives the mirrored-digit number of an index in a prime base, with the digits shuffled by a seed. Use it to break the patterns of a plain radical inverse.",
    'permuted_halton_point': "Gives one Halton point with the digits shuffled by a seed. Use it when plain Halton points show patterns.",
    'digital_shift_sobol_point': "Gives one Sobol point that you moved by a random digital shift from a seed. Use it to get many different but equally good Sobol sets.",
    'lms_sobol_point': "Gives one Sobol point with a linear matrix scramble and a digital shift, from a seed. Use it to get many different Sobol sets for error estimates.",
    'lms_sobol_point_u64': "Gives the same point as `lms_sobol_point`, as fixed-point whole numbers. Use it when you need all the bits.",
    'interlaced_sobol_point': "Gives one Sobol point with interlaced digits. Use it for smooth functions. The interlacing factor `alpha` sets the order.",
    'interlaced_sobol_point_u64': "Gives the same point as `interlaced_sobol_point`, as fixed-point whole numbers. Use it when you need all the bits.",
    'sobol_table_init': "Builds the table of direction numbers for a Sobol sequence of a given dimension. Make the table once, then use it for many points.",
}
for k, v in MISSING_PLAIN.items():
    ref[cp.key(k)] = v
U64 = "0 to 2^64 − 1"
P = {
    'n': ('index', "Position of the point in the sequence. The first point has index 0.", U64),
    'base': ('digit base', "The base in which the digits of the index are written.", "2 to 4294967295"),
    'out': ('count of numbers', "The dimension: how many numbers the point has.", "1 to 1000"),
    'seed': ('none', "Key of the scramble. The same seed gives the same result.", U64),
    'leap': ('index step', "The index is multiplied by this number before the point is made.", "1 or more"),
    'x': ('none', "A whole number.", U64),
    'j': ('place', "Place in the list of primes. Place 0 is the prime 2.", "0 to 999"),
    'alpha': ('none', "Interlacing factor.", "1 to 4"),
    'dim': ('count of numbers', "Dimension: how many numbers each point has.", "1 or more"),
    'points': ('unit interval', "Flat list of coordinates. The coordinates of one point are next to each other.", "Not empty. The length is a multiple of `dim`. Each value is from 0 to 1."),
    'weights': ('none', "One weight for each coordinate.", "One value for each dimension. Each value is finite and 0 or more."),
    'work': ('count of numbers', "Size of the work space.", "At least the length of `points`"),
    'n_points': ('count of points', "The count of points in the lattice rule.", "1 to 2^64 − 1"),
    'generator': ('none', "The generating vector: one whole number for each dimension.", "Its length is the same as `out`"),
    'shift': ('unit interval', "The shift for each dimension.", "Each value is from 0 up to, not including, 1. Its length is the same as `out`"),
    'a': ('none', "The whole number whose powers make the vector.", U64),
    'i': ('index', "Index of the point.", U64),
    'm_max': ('power of 2', "The point set has 2^m_max points.", "1 to 63"),
    'table': ('none', "A table from `sobol_table_init`.", "The dimension of the table is at least `out`"),
    'start': ('index', "Index of the first point.", U64),
    'count': ('count of points', "How many points to make.", "1 or more"),
}
LATT = ('lattice_point', 'shifted_lattice_point', 'korobov_generator', 'embedded_lattice_point',
        'embedded_lattice_point_u64', 'cbc_generator')


def inputs(name):
    args = re.match(r"\w+\((.*)\) ->", sigs[name]).group(1)
    rows = []
    for a in re.split(r",\s*(?=\w+:)", args):
        n, t = [s.strip() for s in a.split(':', 1)]
        u, m, lim = P[n]
        if n == 'base' and 'permuted' in name:
            lim = "One of the first 54 primes (2 to 251)"
        if n == 'n_points' and name in ('cbc_generator', 'lattice_criterion'):
            lim = "2 to 2^20"
        if n == 'out' and name in LATT:
            lim = "At least 1"
        if n == 'out' and name == 'sobol_points_with':
            lim, m = "`count` times the dimension of the table", "Length of the flat result."
        if n == 'out' and name == 'korobov_generator':
            m = "The length of the vector."
        if n == 'weights' and name in ('lattice_criterion', 'cbc_generator'):
            lim = "One value for each dimension. Each value is finite and 0 or more"
        if n == 'dim' and name == 'sobol_table_init':
            lim, m = "1 to 64", "The dimension of the table."
        if n == 'work' and name == 'cbc_generator':
            m, lim = "Size of the work space of the search.", "At least `n_points`"
        rows.append((n, t, u, m, lim))
    return rows


IV, LM = 'InvalidInputError', 'LengthMismatchError'
E_OUT = (IV, "`out` is below 1 or above 1000.", "Use `out` from 1 to 1000.")
E_PTS = (IV, "`points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN.", "Pass a flat list with `dim` numbers for each point, each from 0 to 1.")
E_DIM = (IV, "`dim` is below 1.", "Use `dim` of 1 or more.")
E_W = [(LM, "`weights` has not `dim` values.", "Give one weight for each dimension."),
       (IV, "A weight is negative or not finite.", "Use finite weights of 0 or more.")]
E_BASE = (IV, "`base` is below 2.", "Use `base` of 2 or more.")
E_PBASE = (IV, "`base` is not one of the first 54 primes.", "Use a prime from 2 to 251.")
E_NP = (IV, "`n_points` is 0.", "Use `n_points` of 1 or more.")
E_GEN = (LM, "`generator` and `out` have different lengths.", "Give one generator value for each dimension.")
E_NP2 = (IV, "`n_points` is below 2 or above 2^20.", "Use `n_points` from 2 to 2^20.")
E_WNF = (IV, "A weight is negative or not finite.", "Use finite weights of 0 or more.")
ERR = {}
for n in ('radical_inverse', 'radical_inverse_exact', 'scrambled_radical_inverse'):
    ERR[n] = [E_BASE]
for n in ('van_der_corput', 'unit_from_u64', 'mix64', 'dimension_seed', 'owen_scramble_u64', 'owen_van_der_corput'):
    ERR[n] = []
ERR['nth_prime'] = [(IV, "`j` is 1000 or more.", "Use `j` from 0 to 999.")]
for n in ('halton_point', 'scrambled_halton_point', 'sobol_point_u64', 'sobol_point', 'owen_sobol_point',
          'permuted_halton_point', 'digital_shift_sobol_point', 'lms_sobol_point', 'lms_sobol_point_u64'):
    ERR[n] = [E_OUT]
ERR['leaped_halton_point'] = [(IV, "`leap` is 0.", "Use `leap` of 1 or more."), E_OUT]
ERR['permuted_radical_inverse'] = [E_PBASE]
for n in ('interlaced_sobol_point', 'interlaced_sobol_point_u64'):
    ERR[n] = [(IV, "`alpha` is below 1 or above 4.", "Use `alpha` from 1 to 4."), E_OUT]
ERR['sobol_table_init'] = [(IV, "`dim` is 0 or above 64.", "Use `dim` from 1 to 64.")]
for n in ('sobol_point_with', 'sobol_point_u64_with'):
    ERR[n] = [(IV, "`out` is 0 or more than the dimension of the table.", "Use `out` from 1 to the dimension of the table.")]
ERR['sobol_points_with'] = [(LM, "`out` is not `count` times the dimension of the table.", "Set `out` to `count` times the dimension of the table.")]
ERR['lattice_point'] = [E_NP, E_GEN]
ERR['korobov_generator'] = [E_NP]
ERR['shifted_lattice_point'] = [E_NP, E_GEN, (LM, "`shift` and `out` have different lengths.", "Give one shift for each dimension."),
                                (IV, "A shift is not finite or is outside [0, 1).", "Use shifts from 0 up to, not including, 1.")]
ERR['cbc_generator'] = [E_NP2, (LM, "`weights` has not `out` values, or `work` is too small.", "Give one weight for each dimension and a larger `work`."), E_WNF]
ERR['lattice_criterion'] = [E_NP2, (LM, "`generator` and `weights` have different lengths.", "Give one value of each for each dimension."), E_WNF]
for n in ('embedded_lattice_point', 'embedded_lattice_point_u64'):
    ERR[n] = [(IV, "`m_max` is below 1 or above 63.", "Use `m_max` from 1 to 63."), E_GEN]
for n in ('l2_star_discrepancy_squared', 'centered_discrepancy_squared', 'wrap_around_discrepancy_squared',
          'mixture_discrepancy_squared', 'symmetric_discrepancy_squared', 'unanchored_discrepancy_squared'):
    ERR[n] = [E_DIM, E_PTS]
for n in ('weighted_l2_star_discrepancy_squared', 'weighted_centered_discrepancy_squared'):
    ERR[n] = [E_DIM, E_PTS] + E_W
ERR['star_discrepancy_1d'] = [(IV, "`points` is empty or a coordinate is outside [0, 1] or is NaN.", "Pass a list of numbers from 0 to 1."),
                              (LM, "`work` is smaller than `points`.", "Use `work` of at least `len(points)`.")]
ERR['star_discrepancy_2d'] = [(IV, "`points` is empty, its length is odd, or a coordinate is outside [0, 1] or is NaN.", "Pass x and y of each point next to each other, each from 0 to 1."),
                              (LM, "`work` is smaller than `points`.", "Use `work` of at least `len(points)`.")]
METHOD = {
    'weighted_l2_star_discrepancy_squared': "It sums the product-weighted L2-star terms over all pairs of points.",
    'weighted_centered_discrepancy_squared': "It sums the product-weighted centered terms over all pairs of points.",
    'symmetric_discrepancy_squared': "It sums the closed-form symmetric L2 terms over all pairs of points.",
    'unanchored_discrepancy_squared': "It sums the closed-form unanchored L2 terms over all pairs of points.",
    'star_discrepancy_1d': "It finds the exact maximum over the grid of the point coordinates (supremum norm).",
    'star_discrepancy_2d': "It finds the exact maximum over the grid of the point coordinates (supremum norm).",
    'cbc_generator': "It builds the vector component by component and keeps the number that gives the smallest criterion.",
    'lattice_criterion': "It sums a weighted squared L2 criterion over the points of the lattice rule.",
    'embedded_lattice_point': "It makes a rank-1 lattice point in base 2 that stays valid when the count of points doubles.",
    'embedded_lattice_point_u64': "It makes the same base-2 lattice point and gives the exact numerators. They have the denominator 2^m_max.",
    'permuted_radical_inverse': "It applies a Fisher–Yates permutation to every digit of the index, also to the zero digits above the last digit.",
    'permuted_halton_point': "It applies a Fisher–Yates permutation to every digit, with its own permutation for each prime base.",
    'digital_shift_sobol_point': "It adds a random digital shift, made from the seed, to the bits of each Sobol coordinate.",
    'lms_sobol_point': "It scrambles the Sobol bits with a random linear matrix and then adds a digital shift. Both come from the seed.",
    'lms_sobol_point_u64': "It makes the same point as `lms_sobol_point` and gives the 64-bit fixed-point whole numbers.",
    'interlaced_sobol_point': "It interlaces the digits of `alpha` Sobol coordinates into one coordinate (a higher-order digital net).",
    'interlaced_sobol_point_u64': "It makes the same point as `interlaced_sobol_point` and gives the 64-bit fixed-point whole numbers.",
    'sobol_table_init': "It builds the direction numbers with the own table of this library and keeps them in an object.",
}
for t, b in cp.sections(ftext):
    m = re.search(r"\*\*Method:\*\*(.*?)(?:\n\s*\n|\Z)", b, re.S)
    k = cp.key(t)
    if m and t not in METHOD and k not in METHOD:
        METHOD[k] = " ".join(m.group(1).split())
fl = "A `float` from 0 up to, but not including, 1."
vec = "A `list[float]` with `out` numbers, each from 0 up to, but not including, 1."
vecu = "A `list[int]` with `out` fixed-point whole numbers. The whole number `x` stands for `x` divided by 2^64."
dsq = "A `float`: the squared discrepancy. It is 0 or more. A smaller number means a more even set."
RES = {}
for n in sigs:
    if n.endswith('_f32'):
        continue
    r = sigs[n].split('->')[1].strip()
    RES[n] = vecu if r == 'list[int]' and 'u64' in n else vec if r == 'list[float]' else fl if r == 'float' else None
RES.update({
    'radical_inverse_exact': "A `tuple[int, int]`: numerator and denominator of an exact fraction from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.",
    'nth_prime': "An `int`: the prime at place `j`. Place 0 gives 2.",
    'mix64': "An `int` from 0 to 2^64 − 1: the mixed bits of `x`.",
    'dimension_seed': "An `int` from 0 to 2^64 − 1: the seed for dimension `j`.",
    'owen_scramble_u64': "An `int` from 0 to 2^64 − 1: the scrambled fixed-point number.",
    'unit_from_u64': "A `float` from 0 up to, but not including, 1: `x` divided by 2^64, cut (not rounded).",
    'korobov_generator': "A `list[int]` with `out` whole numbers: 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`.",
    'cbc_generator': "A `CbcGenerator` object with two fields. `generator` is a `list[int]` with the generating vector. `criterion` is a `float` with the criterion of that vector.",
    'sobol_table_init': "A `SobolTable` object. Pass it to `sobol_point_with`, `sobol_point_u64_with` and `sobol_points_with`. Keep the object while you use it.",
    'sobol_points_with': "A flat `list[float]` with `out` numbers. The coordinates of each point are next to each other. Each is from 0 up to, but not including, 1.",
    'lattice_criterion': "A `float`: the criterion. It is 0 or more. A smaller number means a better rule.",
    'star_discrepancy_1d': "A `float`: the star discrepancy, from 0 to 1.",
    'star_discrepancy_2d': "A `float`: the star discrepancy, from 0 to 1.",
})
for n in ERR:
    if n.endswith('discrepancy_squared'):
        RES[n] = dsq
P8 = "[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8]"
EX = {
    'sobol_table_init': "t = q.sobol_table_init(3)\nprint(type(t).__name__)",
    'sobol_point_with': "t = q.sobol_table_init(3)\nprint(q.sobol_point_with(t, 5, 3))",
    'sobol_point_u64_with': "t = q.sobol_table_init(3)\nprint(q.sobol_point_u64_with(t, 5, 3))",
    'sobol_points_with': "t = q.sobol_table_init(3)\nprint(q.sobol_points_with(t, 0, 4, 12))",
    'cbc_generator': "print(q.cbc_generator(16, [1.0, 1.0], 2, 16))",
    'star_discrepancy_1d': "print(q.star_discrepancy_1d([0.1, 0.4, 0.7], 3))",
    'star_discrepancy_2d': "print(q.star_discrepancy_2d([0.1, 0.2, 0.4, 0.5, 0.7, 0.9], 6))",
    'lattice_criterion': "print(q.lattice_criterion(16, [1, 7], [1.0, 1.0]))",
    'embedded_lattice_point': "print(q.embedded_lattice_point(5, 4, [1, 7], 2))",
    'embedded_lattice_point_u64': "print(q.embedded_lattice_point_u64(5, 4, [1, 7], 2))",
    'lattice_point': "print(q.lattice_point(3, 16, [1, 7], 2))",
    'shifted_lattice_point': "print(q.shifted_lattice_point(3, 16, [1, 7], [0.1, 0.2], 2))",
    'korobov_generator': "print(q.korobov_generator(3, 16, 4))",
    'radical_inverse_exact': "print(q.radical_inverse_exact(6, 2))",
    'radical_inverse': "print(q.radical_inverse(5, 3))",
    'van_der_corput': "print(q.van_der_corput(6))",
    'unit_from_u64': "print(q.unit_from_u64(2**63))",
    'nth_prime': "print(q.nth_prime(10))",
    'halton_point': "print(q.halton_point(5, 3))",
    'leaped_halton_point': "print(q.leaped_halton_point(5, 3, 2))",
    'mix64': "print(q.mix64(1))",
    'dimension_seed': "print(q.dimension_seed(1, 2))",
    'owen_scramble_u64': "print(q.owen_scramble_u64(5, 1))",
    'owen_van_der_corput': "print(q.owen_van_der_corput(5, 1))",
    'weighted_l2_star_discrepancy_squared': "print(q.weighted_l2_star_discrepancy_squared(" + P8 + ", 2, [1.0, 1.0]))",
    'weighted_centered_discrepancy_squared': "print(q.weighted_centered_discrepancy_squared(" + P8 + ", 2, [1.0, 0.5]))",
}
for n in ('l2_star_discrepancy_squared', 'centered_discrepancy_squared', 'wrap_around_discrepancy_squared',
          'mixture_discrepancy_squared', 'symmetric_discrepancy_squared', 'unanchored_discrepancy_squared'):
    EX[n] = "print(q." + n + "(" + P8 + ", 2))"
for n, a in (('scrambled_radical_inverse', '5, 3, 7'), ('permuted_radical_inverse', '5, 3, 42'),
             ('scrambled_halton_point', '5, 7, 3'), ('permuted_halton_point', '5, 42, 3'),
             ('sobol_point', '5, 3'), ('sobol_point_u64', '5, 3'), ('owen_sobol_point', '5, 1, 3'),
             ('digital_shift_sobol_point', '5, 42, 3'), ('lms_sobol_point', '5, 42, 3'),
             ('lms_sobol_point_u64', '5, 42, 3'), ('interlaced_sobol_point', '5, 2, 3'),
             ('interlaced_sobol_point_u64', '5, 2, 3')):
    EX[n] = "print(q." + n + "(" + a + "))"


def run(code):
    r = subprocess.run([sys.executable, '-B', '-c', code], cwd='python', capture_output=True, text=True, timeout=30)
    assert r.returncode == 0, (code, r.stderr)
    return r.stdout


GROUPS = [
    ("Radical inverses and van der Corput", ['radical_inverse', 'radical_inverse_exact', 'van_der_corput', 'nth_prime']),
    ("Halton", ['halton_point', 'leaped_halton_point']),
    ("Scrambled and permuted Halton", ['scrambled_radical_inverse', 'scrambled_halton_point', 'permuted_radical_inverse', 'permuted_halton_point']),
    ("Sobol", ['sobol_point', 'sobol_point_u64', 'interlaced_sobol_point', 'interlaced_sobol_point_u64']),
    ("Sobol with a table", ['sobol_table_init', 'sobol_point_with', 'sobol_point_u64_with', 'sobol_points_with']),
    ("Scrambled Sobol", ['owen_sobol_point', 'digital_shift_sobol_point', 'lms_sobol_point', 'lms_sobol_point_u64']),
    ("Owen scrambling of values", ['owen_scramble_u64', 'owen_van_der_corput']),
    ("Rank-1 lattice points", ['lattice_point', 'shifted_lattice_point', 'embedded_lattice_point', 'embedded_lattice_point_u64']),
    ("Lattice generators", ['korobov_generator', 'cbc_generator', 'lattice_criterion']),
    ("Squared discrepancies", ['l2_star_discrepancy_squared', 'centered_discrepancy_squared', 'wrap_around_discrepancy_squared',
                               'mixture_discrepancy_squared', 'symmetric_discrepancy_squared', 'unanchored_discrepancy_squared']),
    ("Weighted squared discrepancies", ['weighted_l2_star_discrepancy_squared', 'weighted_centered_discrepancy_squared']),
    ("Star discrepancy in one or two dimensions", ['star_discrepancy_1d', 'star_discrepancy_2d']),
    ("Seeds and conversion", ['mix64', 'dimension_seed', 'unit_from_u64']),
]
allf = [f for _, fs in GROUPS for f in fs]
pub = [n for n in sigs if not n.endswith('_f32')]
assert sorted(allf) == sorted(pub), set(pub) ^ set(allf)


def esc(s):
    return s.replace('|', '\\|')


body = ["## Functions\n",
        "Pass arguments by position or by name. Most functions with a `float` result also have an `_f32` form. "
        "An `_f32` function calculates in `f32` and returns the exact `f32` values as Python floats. "
        "Click a name to read its section.\n"]
for g, fs in GROUPS:
    body.append(f"- {g}: " + ", ".join(f"[`{f}`](#{f})" for f in fs) + ".")
body.append("")
body.append("Not in this language: `halton_points`, `hammersley_point`, `SobolTable::new`. Use `halton_point` in a loop and `sobol_table_init`.\n")
body.append("The result class `CbcGenerator` is described in [`cbc_generator`](#cbc_generator). "
            "The result class `SobolTable` is described in [`sobol_table_init`](#sobol_table_init).\n")
for g, fs in GROUPS:
    for f in fs:
        has32 = f + '_f32' in sigs
        code = "import pyrmathqmc as q\n\n" + EX[f]
        out = run(code)
        body.append(f"### `{f}`\n")
        body.append(f"- **In plain words:** {ref[cp.key(f)]}\n")
        body.append(f"- **Call:** `{sigs[f]}`" + (f". The `_f32` form is `{f}_f32`, with the same arguments." if has32 else ""))
        body.append("- **Inputs:**\n")
        body.append("  | Name | Type | Unit | Meaning | Limits |\n  |---|---|---|---|---|")
        for n, t, u, m, lim in inputs(f):
            body.append(f"  | `{n}` | `{t}` | {u} | {esc(m)} | {esc(lim)} |")
        body.append("")
        body.append(f"- **Result:** {RES[f]}")
        errs = ERR[f]
        if errs:
            body.append("- **Errors:**\n")
            body.append("  | Exception (built-in base class) | Cause | What to correct |\n  |---|---|---|")
            for c, cause, fix in errs:
                body.append(f"  | `{c}` (`ValueError`) | {cause} | {fix} |")
            body.append("")
        else:
            body.append("- **Errors:** None for an integer in the stated limits.")
        body.append("- **Example:**\n")
        body.append("  ```python\n" + "\n".join("  " + l if l else "" for l in code.split("\n")) + "\n  ```\n")
        body.append("  This prints:\n\n  ```text\n" + "".join("  " + l + "\n" for l in out.splitlines()) + "  ```\n")
        body.append(f"- **Method:** {METHOD.get(f) or METHOD[cp.key(f)]}\n")
fn_text = "\n".join(body)
desc = re.search(r"## In plain words\n\n(.*?)\n\n## ", ftext, re.S).group(1)
Q1 = "import pyrmathqmc as q\n\nprint(q.halton_point(5, 3))\nprint(q.sobol_point(3, 3))\npoints = [x for n in range(8) for x in q.halton_point(n, 2)]\nprint(q.l2_star_discrepancy_squared(points, 2))"
Q2 = ("import pyrmathqmc as q\n\ntry:\n    q.radical_inverse(5, 1)\nexcept q.InvalidInputError as error:\n"
      "    print(error.kind_name)\n    print(error.name)\n    print(error.reason)\n    print(error.status)\n    print(isinstance(error, ValueError))")
o1, o2 = run(Q1), run(Q2)
page = Path('docs/worker-notes/readme_template.txt').read_text()
for k, v in (("@LANGUAGES@", cp.LANGUAGES), ("@DESC@", desc), ("@Q1@", Q1), ("@O1@", o1), ("@Q2@", Q2), ("@O2@", o2),
             ("@FUNCS@", fn_text), ("@FOOTER@", cp.FOOTER), ("@BASE@", BASE)):
    page = page.replace(k, v)
Path('python/README.md').write_text(page)
print(len(page.splitlines()))
