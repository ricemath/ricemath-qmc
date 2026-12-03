"""The oracle of the fixtures: every definition of PLAN.md in exact integer arithmetic.

Route O of the point functions: Python integers and fractions.Fraction (exact), then the
truncation rule of design point Q2 (the largest value of the type that is not above the
exact value). Route O of the discrepancies: mpmath at DPS digits.

Nothing here calls the crate. Nothing here is a port of another library: each function is
written from the definition in PLAN.md (design points Q2 to Q9).
"""

from __future__ import annotations

import math
from fractions import Fraction
from typing import TYPE_CHECKING

import mpmath
from mpmath import mp, mpf

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Sequence

DPS = 50
MASK = (1 << 64) - 1
GOLDEN = 0x9E3779B97F4A7C15
MAX_DIMENSION = 1000
MANT = {"f64": 53, "f32": 24}
MINPOS = {"f64": 1074, "f32": 149}


# ---------------------------------------------------------------- Q3: hash
def mix64(x: int) -> int:
    """Apply the 64-bit mixer of design point Q3 (the output step of SplitMix64)."""
    z = (x + GOLDEN) & MASK
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
    return z ^ (z >> 31)


def dimension_seed(seed: int, j: int) -> int:
    """Return the seed of coordinate j (design point Q3)."""
    return mix64(seed ^ mix64((j + 1) & MASK))


# ---------------------------------------------------------------- Q2: truncation
def truncate(num: int, den: int, t: str) -> float:
    """Return the largest value of type t not above num / den (0 <= num < den).

    Type t is "f64" or "f32". The result is a Python float, which represents every
    f32 value exactly.
    """
    assert 0 <= num < den
    if num == 0:
        return 0.0
    # p: the position of the leading bit, 2^-p <= num/den < 2^-(p-1)
    p = 1
    while num * (1 << p) < den:
        p += 1
    last = min(p + MANT[t] - 1, MINPOS[t])
    q = (num << last) // den
    v = math.ldexp(q, -last)
    assert Fraction(v) <= Fraction(num, den) < Fraction(v) + Fraction(1, 1 << last)
    return v


def unit_from_u64(x: int, t: str) -> float:
    """Truncate a 64-bit fixed-point fraction to the requested float type."""
    return truncate(x, 1 << 64, t)


# ---------------------------------------------------------------- primes
def first_primes(count: int) -> list[int]:
    """Return the first count primes in ascending order."""
    out, c = [], 2
    while len(out) < count:
        if all(c % p for p in out if p * p <= c):
            out.append(c)
        c += 1
    return out


PRIMES = first_primes(MAX_DIMENSION)


# ---------------------------------------------------------------- Q4: radical inverse
def radical_inverse_exact(n: int, b: int) -> tuple[int, int]:
    """(num, den) with den = b^k, k = the number of base-b digits of n (k = 0 for n = 0)."""
    num, den = 0, 1
    while n > 0:
        n, d = divmod(n, b)
        num = num * b + d
        den *= b
    return num, den


def radical_inverse(n: int, b: int, t: str) -> float:
    """Truncate the exact base-b radical inverse of n."""
    num, den = radical_inverse_exact(n, b)
    return truncate(num, den, t)


def van_der_corput(n: int, t: str) -> float:
    """Return the base-2 radical inverse using the reversed 64-bit index."""
    rev = int(format(n, "064b")[::-1], 2)
    return unit_from_u64(rev, t)


def halton_point(n: int, dim: int, t: str) -> list[float]:
    """Return a Halton point with the first dim prime bases."""
    return [radical_inverse(n, PRIMES[j], t) for j in range(dim)]


# ---------------------------------------------------------------- Q5: digit scrambling
def scramble_digits(b: int) -> int:
    """J: the smallest J with b^J >= 2^64."""
    j, p = 0, 1
    while p < (1 << 64):
        p *= b
        j += 1
    return j


def affine(b: int, seed: int, i: int) -> tuple[int, int]:
    """Return (a, c) of the digit permutation of digit position i: pi(d) = (a d + c) mod b."""
    h = mix64(seed ^ mix64(i))
    return 1 + h % (b - 1) if b > 2 else 1, (h >> 32) % b


def scrambled_radical_inverse_exact(n: int, b: int, seed: int) -> tuple[int, int]:
    """Return the exact fraction with affine-permuted base-b digits."""
    J = scramble_digits(b)
    num = 0
    for i in range(J):
        n, d = divmod(n, b)
        a, c = affine(b, seed, i)
        num = num * b + (a * d + c) % b
    return num, b**J


def scrambled_radical_inverse(n: int, b: int, seed: int, t: str) -> float:
    """Truncate the exact affine-scrambled radical inverse."""
    return truncate(*scrambled_radical_inverse_exact(n, b, seed), t)


def scrambled_halton_point(n: int, dim: int, seed: int, t: str) -> list[float]:
    """Return a Halton point with coordinate-specific affine scrambling."""
    return [scrambled_radical_inverse(n, PRIMES[j], dimension_seed(seed, j), t) for j in range(dim)]


# ---------------------------------------------------------------- Q6: lattice rules
def lattice_exact(n: int, N: int, g: int) -> tuple[int, int]:
    """Return the exact rank-1 lattice coordinate as a numerator and denominator."""
    return ((n % N) * (g % N)) % N, N


def lattice_point(n: int, N: int, gen: Sequence[int], t: str) -> list[float]:
    """Return a truncated rank-1 lattice point for the generating vector."""
    return [truncate(*lattice_exact(n, N, g), t) for g in gen]


def korobov(a: int, N: int, dim: int) -> list[int]:
    """Return the Korobov generating vector of successive powers modulo N."""
    return [pow(a, j, N) for j in range(dim)]


def shift_fixed(delta: float) -> int:
    """floor(delta * 2^64) of a float delta in [0, 1)."""
    return int(Fraction(delta) * (1 << 64))


def shifted_lattice_exact(n: int, N: int, g: int, delta: float) -> tuple[int, int]:
    """Return the exact lattice coordinate after a fixed-point shift modulo one."""
    M = N << 64
    return (((n % N) * (g % N)) % N * (1 << 64) + shift_fixed(delta) * N) % M, M


def shifted_lattice_point(
    n: int, N: int, gen: Sequence[int], shift: Sequence[float], t: str
) -> list[float]:
    """Return the shifted lattice point, pairing generators and shifts in order."""
    return [
        truncate(*shifted_lattice_exact(n, N, g, d), t) for g, d in zip(gen, shift, strict=False)
    ]


# ---------------------------------------------------------------- Q7: nested scrambling, base 2
def owen_scramble_u64(x: int, seed: int) -> int:
    """Apply nested binary scrambling to a 64-bit fixed-point value."""
    y = x
    for j in range(64):
        prefix = x >> (64 - j) if j > 0 else 0
        key = prefix | (1 << j)
        flip = mix64(seed ^ mix64(key)) >> 63
        y ^= flip << (63 - j)
    return y


def owen_van_der_corput(n: int, seed: int, t: str) -> float:
    """Return a nested-scrambled base-2 radical inverse."""
    rev = int(format(n, "064b")[::-1], 2)
    return unit_from_u64(owen_scramble_u64(rev, seed), t)


# ---------------------------------------------------------------- Q8: Sobol, own direction numbers
def _polymulmod(a: int, b: int, p: int, d: int) -> int:
    r = 0
    while b:
        if b & 1:
            r ^= a
        b >>= 1
        a <<= 1
        if a >> d & 1:
            a ^= p
    return r


def _polypowmod(e: int, p: int, d: int) -> int:
    r, base = 1, 2  # base: the polynomial x
    while e:
        if e & 1:
            r = _polymulmod(r, base, p, d)
        base = _polymulmod(base, base, p, d)
        e >>= 1
    return r


def _prime_factors(m: int) -> list[int]:
    f, q = [], 2
    while q * q <= m:
        if m % q == 0:
            f.append(q)
            while m % q == 0:
                m //= q
        q += 1
    if m > 1:
        f.append(m)
    return f


def is_primitive(p: int, d: int) -> bool:
    """Test whether polynomial p of degree d is primitive over GF(2).

    Bit i is the coefficient of x^i; the order of x modulo p must be 2^d - 1.
    """
    if not (p & 1) or p >> d != 1:
        return False
    order = (1 << d) - 1
    if _polypowmod(order, p, d) != 1:
        return False
    return all(_polypowmod(order // q, p, d) != 1 for q in _prime_factors(order))


def primitive_polynomials(count: int) -> list[tuple[int, int]]:
    """Return primitive binary polynomials ordered by degree and then value."""
    out, d = [], 1
    while len(out) < count:
        for p in range(1 << d, 1 << (d + 1)):
            if is_primitive(p, d):
                out.append((d, p))
                if len(out) == count:
                    break
        d += 1
    return out


SOBOL_POLY = primitive_polynomials(MAX_DIMENSION - 1)


def sobol_initial(dim: int) -> list[int]:
    """m_1 .. m_d of coordinate dim >= 1 (design point Q8)."""
    d, _ = SOBOL_POLY[dim - 1]
    return [2 * (mix64((dim << 8) | k) % (1 << (k - 1))) + 1 for k in range(1, d + 1)]


def sobol_m(dim: int) -> list[int]:
    """m_1 .. m_64 of coordinate dim."""
    if dim == 0:
        return [1] * 64
    d, p = SOBOL_POLY[dim - 1]
    m = sobol_initial(dim)
    for k in range(d + 1, 65):
        v = m[k - d - 1] ^ (m[k - d - 1] << d)
        for i in range(1, d):
            if p >> (d - i) & 1:
                v ^= m[k - i - 1] << i
        m.append(v)
    for k, v in enumerate(m, 1):
        assert v & 1
        assert v < (1 << k)
    return m


def sobol_v(dim: int) -> list[int]:
    """Return the 64 fixed-point Sobol direction numbers of a coordinate."""
    return [mk << (64 - k) for k, mk in enumerate(sobol_m(dim), 1)]


_V = {}


def sobol_u64(n: int, dim: int) -> int:
    """Return a Sobol coordinate as a 64-bit fixed-point value."""
    v = _V.setdefault(dim, sobol_v(dim))
    x, k = 0, 0
    while n:
        if n & 1:
            x ^= v[k]
        n >>= 1
        k += 1
    return x


def sobol_point(n: int, dim: int, t: str) -> list[float]:
    """Return a truncated Sobol point with the generated direction numbers."""
    return [unit_from_u64(sobol_u64(n, j), t) for j in range(dim)]


def owen_sobol_point(n: int, dim: int, seed: int, t: str) -> list[float]:
    """Return a Sobol point with coordinate-specific nested binary scrambling."""
    return [
        unit_from_u64(owen_scramble_u64(sobol_u64(n, j), dimension_seed(seed, j)), t)
        for j in range(dim)
    ]


def hammersley_point(i: int, N: int, dim: int, t: str) -> list[float]:
    """Return a Hammersley point with first coordinate i / N."""
    return [truncate(i, N, t)] + [radical_inverse(i, PRIMES[j], t) for j in range(dim - 1)]


# ---------------------------------------------------------------- Q9: discrepancies (mpmath)
def _mpmath_f(method: str, half: mpf) -> Callable[[mpf], mpf] | None:
    """Select the single-point kernel without changing arithmetic."""
    if method == "l2_star":

        def f(x: mpf) -> mpf:
            return 1 - x * x

        return f
    elif method == "centered":

        def f(x: mpf) -> mpf:
            return 1 + abs(x - half) / 2 - abs(x - half) ** 2 / 2

        return f
    elif method == "mixture":

        def f(x: mpf) -> mpf:
            return mpf(5) / 3 - abs(x - half) / 4 - abs(x - half) ** 2 / 4

        return f
    return None


def _mpmath_g(method: str, half: mpf) -> Callable[[mpf, mpf], mpf]:
    """Select the pair kernel without changing arithmetic."""
    if method == "l2_star":

        def g(a: mpf, b: mpf) -> mpf:
            return 1 - max(a, b)

        return g
    elif method == "centered":

        def g(a: mpf, b: mpf) -> mpf:
            return 1 + abs(a - half) / 2 + abs(b - half) / 2 - abs(a - b) / 2

        return g
    elif method == "wrap_around":

        def g(a: mpf, b: mpf) -> mpf:
            return mpf(3) / 2 - abs(a - b) * (1 - abs(a - b))

        return g
    else:

        def g(a: mpf, b: mpf) -> mpf:
            return (
                mpf(15) / 8
                - abs(a - half) / 4
                - abs(b - half) / 4
                - 3 * abs(a - b) / 4
                + abs(a - b) ** 2 / 2
            )

        return g


def discrepancy_terms(
    method: str, pts: Sequence[Sequence[float | Fraction]]
) -> tuple[mpf, mpf, mpf]:
    """(t1, c1 * s1 / n, s2 / n^2) in mpmath; the value is t1 - second + third."""
    n, s = len(pts), len(pts[0])
    P = [[mpf(v) for v in p] for p in pts]
    half = mpf(1) / 2
    if method == "l2_star":
        c = mpf(1) / 3

        c1 = mpf(2) ** (1 - s)

    elif method == "centered":
        c, c1 = mpf(13) / 12, mpf(2)

    elif method == "wrap_around":
        c, c1 = mpf(4) / 3, mpf(0)

    elif method == "mixture":
        c, c1 = mpf(19) / 12, mpf(2)

    else:
        raise ValueError(method)
    f = _mpmath_f(method, half)
    g = _mpmath_g(method, half)
    t1 = c**s if method != "wrap_around" else -(c**s)
    s1 = mpf(0)
    if f is not None:
        for p in P:
            s1 += mpmath.fprod(f(x) for x in p)
    s2 = mpf(0)
    for p in P:
        for q in P:
            s2 += mpmath.fprod(g(a, b) for a, b in zip(p, q, strict=False))
    return t1, c1 * s1 / n, s2 / (n * n)


def discrepancy(method: str, pts: Sequence[Sequence[float | Fraction]]) -> tuple[mpf, mpf]:
    """Return the discrepancy squared and the sum of absolute formula terms."""
    t1, second, third = discrepancy_terms(method, pts)
    return t1 - second + third, abs(t1) + abs(second) + abs(third)


def _fraction_f(method: str, h: Fraction) -> Callable[[Fraction], Fraction] | None:
    """Select the single-point kernel without changing arithmetic."""
    if method == "l2_star":

        def f(x: Fraction) -> Fraction:
            return 1 - x * x

        return f
    elif method == "centered":

        def f(x: Fraction) -> Fraction:
            return 1 + abs(x - h) / 2 - abs(x - h) ** 2 / 2

        return f
    elif method == "mixture":

        def f(x: Fraction) -> Fraction:
            return Fraction(5, 3) - abs(x - h) / 4 - abs(x - h) ** 2 / 4

        return f
    return None


def _fraction_g(method: str, h: Fraction) -> Callable[[Fraction, Fraction], Fraction]:
    """Select the pair kernel without changing arithmetic."""
    if method == "l2_star":

        def g(a: Fraction, b: Fraction) -> Fraction:
            return 1 - max(a, b)

        return g
    elif method == "centered":

        def g(a: Fraction, b: Fraction) -> Fraction:
            return 1 + abs(a - h) / 2 + abs(b - h) / 2 - abs(a - b) / 2

        return g
    elif method == "wrap_around":

        def g(a: Fraction, b: Fraction) -> Fraction:
            return Fraction(3, 2) - abs(a - b) * (1 - abs(a - b))

        return g
    else:

        def g(a: Fraction, b: Fraction) -> Fraction:
            return (
                Fraction(15, 8)
                - abs(a - h) / 4
                - abs(b - h) / 4
                - 3 * abs(a - b) / 4
                + abs(a - b) ** 2 / 2
            )

        return g


def discrepancy_exact(method: str, pts: Sequence[Sequence[float | Fraction]]) -> Fraction:
    """Evaluate route S with exact fractions and the symmetric double sum.

    Sum the diagonal plus twice the sum over i < j.
    """
    n, s = len(pts), len(pts[0])
    P = [[Fraction(v) for v in p] for p in pts]
    h = Fraction(1, 2)

    def prod(it: Iterable[Fraction]) -> Fraction:
        r = Fraction(1)
        for v in it:
            r *= v
        return r

    if method == "l2_star":
        t1, c1 = Fraction(1, 3**s), Fraction(2) ** (1 - s)

    elif method == "centered":
        t1, c1 = Fraction(13, 12) ** s, Fraction(2)

    elif method == "wrap_around":
        t1, c1, f = -(Fraction(4, 3) ** s), Fraction(0), None

    else:
        t1, c1 = Fraction(19, 12) ** s, Fraction(2)

    f = _fraction_f(method, h)
    g = _fraction_g(method, h)
    s1 = sum((prod(f(x) for x in p) for p in P), Fraction(0)) if f else Fraction(0)
    s2 = sum((prod(g(a, b) for a, b in zip(p, p, strict=False)) for p in P), Fraction(0))
    for i in range(n):
        for j in range(i + 1, n):
            s2 += 2 * prod(g(a, b) for a, b in zip(P[i], P[j], strict=False))
    return t1 - c1 * s1 / n + s2 / (n * n)


def l2_star_by_integral(pts: Sequence[Sequence[float | Fraction]]) -> Fraction:
    """Integrate the squared local discrepancy exactly in dimension 1 or 2.

    Route S integrates (vol([0, y)) - #{x_i < y} / n)^2 over the unit cube,
    using cells between sorted coordinates rather than the closed form.
    """
    n, s = len(pts), len(pts[0])
    P = [[Fraction(v) for v in p] for p in pts]
    cuts = [sorted({Fraction(0), Fraction(1)} | {p[k] for p in P}) for k in range(s)]
    total = Fraction(0)
    if s == 1:
        for lo, hi in zip(cuts[0], cuts[0][1:], strict=False):
            cnt = Fraction(sum(1 for p in P if p[0] <= lo), n)  # y in (lo, hi): x < y iff x <= lo
            # integral of (y - cnt)^2 dy over (lo, hi)
            total += ((hi - cnt) ** 3 - (lo - cnt) ** 3) / 3
        return total
    assert s == 2
    for a0, a1 in zip(cuts[0], cuts[0][1:], strict=False):
        for b0, b1 in zip(cuts[1], cuts[1][1:], strict=False):
            cnt = Fraction(sum(1 for p in P if p[0] <= a0 and p[1] <= b0), n)
            # integral of (y1 y2 - cnt)^2 over the cell
            i_y2 = (a1**3 - a0**3) / 3 * (b1**3 - b0**3) / 3
            i_y = (a1**2 - a0**2) / 2 * (b1**2 - b0**2) / 2
            area = (a1 - a0) * (b1 - b0)
            total += i_y2 - 2 * cnt * i_y + cnt * cnt * area
    return total


def setup() -> None:
    """Set the mpmath precision for route O."""
    mp.dps = DPS
