//! Rank-1 lattice rules: the points `frac(n g / N)`, the Korobov generating vector, and the
//! random shift.
//!
//! Design point Q6 (`PLAN.md`). Row `RANK-1-LATTICE-AND-KOROBOV` (test file
//! `tests/lattice.rs`).
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/lattice.yaml` | `lattice_point` | `points.tsv lattice_point` |
//! | `spec/korobov.yaml` | `korobov_generator` | `integers.tsv korobov_generator` |
//! | `spec/shifted_lattice.yaml` | `shifted_lattice_point` | `points.tsv shifted_lattice_point` |
//!
//! Method (design point Q6 of `PLAN.md`). Below, `N` is `n_points`. All products are formed
//! in `u128`, so nothing overflows.
//!
//! `lattice_point`: input checks in this order: `N >= 1`, else
//! `Error::InvalidInput { name: "n_points", .. }`; `out.len() >= 1`, else `InvalidInput`
//! `"out"`; `generator.len() == out.len()`, else
//! `Error::LengthMismatch { name: "generator", expected: out.len(), got: generator.len() }`.
//! Then `out[j] = truncate_ratio(((n mod N) * (g_j mod N)) mod N, N)` with
//! `crate::exact::truncate_ratio`. Any `n` is allowed: the point set has period `N`.
//!
//! `korobov_generator(a, N, out)`: `N >= 1`, else `InvalidInput` `"n_points"`. Then
//! `out[j] = a^j mod N` for `j = 0 .. out.len()-1` (`out[0] = 1 mod N`), each step one
//! multiplication modulo `N` in `u128`. An empty `out` is allowed.
//!
//! `shifted_lattice_point`: the checks of `lattice_point`, then
//! `shift.len() == out.len()` (else `LengthMismatch { name: "shift", .. }`), then each
//! `shift[j]` is finite and `0 <= shift[j] < 1` (else `InvalidInput` `"shift"`; `-0.0` is
//! 0). The shift is first made a 64-bit fixed-point value
//! `D_j = floor(shift[j] * 2^64)` (exact: `(shift[j].to_f64() * 2^64) as u64`; the bits of
//! a shift below `2^-64` are dropped). With `r_j = ((n mod N) * (g_j mod N)) mod N` and
//! `M = N * 2^64` (fits in `u128`): `num = (r_j * 2^64 + D_j * N) mod M`, formed without
//! overflow as `a = r_j * 2^64`, `b = D_j * N` (both below `M`), `num = a + b` when
//! `a < M - b`, else `a - (M - b)`. Then `out[j] = truncate_ratio(num, M)`: the exact value
//! of `frac(n g_j / N + D_j / 2^64)`, truncated.

use crate::error::Error;
use crate::exact::truncate_ratio;
use crate::float::Float;

/// Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your
/// problem and a fixed count of points.
///
/// The point `n` of a rank-1 lattice rule with `n_points` points and generating vector
/// `generator`.
///
/// Coordinate `j` is `((n mod N) * (generator[j] mod N) mod N) / N`, with `N = n_points`,
/// truncated to `T` (design point Q2). The product is formed in `u128`. Every `n` is
/// allowed: the point set has period `N`, and each coordinate is in `[0, 1)`.
///
/// `n_points` must be at least 1. `out.len()` must be at least 1. `generator.len()` must
/// equal `out.len()`. A failed check does not change `out`.
///
/// # Usage
///
/// Use this for a rank-1 rule with a caller-chosen integer generating vector;
/// use [`crate::shifted_lattice_point`] to add a shift modulo one.
/// `n_points` is a positive `u64` point count and `n` is any `u64` index,
/// repeating with period `n_points`. `out` must be nonempty and have the same
/// length as `generator`; each generator entry accepts every `u64`.
/// Coordinates are dimensionless in `[0, 1)`. A zero or non-coprime generator
/// entry need not produce distinct coordinates across the rule.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"n_points"` when `n_points` is 0, or `"out"` when `out` is
/// empty. [`Error::LengthMismatch`] `"generator"` when `generator` and `out` differ in
/// length.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::lattice_point;
/// let mut p = [0.0_f64; 2];
/// lattice_point(1, 4, &[1, 3], &mut p).unwrap();
/// assert_eq!(p, [0.25, 0.75]);
/// ```
///
/// # How it fits
///
/// Make `generator` with [`korobov_generator`] or bring your own. Add a shift with
/// [`shifted_lattice_point`]. Measure the set with
/// [`wrap_around_discrepancy_squared`](crate::wrap_around_discrepancy_squared). For background, see
/// [lattice](https://en.wikipedia.org/wiki/Lattice_(group)).
///
/// # See also
///
/// - [`crate::korobov_generator`]: a generating vector built from powers.
/// - [`crate::shifted_lattice_point`]: a shift modulo one.
///
/// Both float types are accepted; `f32` keeps fewer bits of each coordinate than `f64`.
///
/// # References
///
/// - Method: `docs/methods/lattice.md#lattice_point`.
/// - `hlawka1962` (see-also), locator missing, read: none.
/// - `sloan1994` (see-also), locator missing, read: none.
pub fn lattice_point<T: Float>(
    n: u64,
    n_points: u64,
    generator: &[u64],
    out: &mut [T],
) -> Result<(), Error> {
    check_lattice(n_points, generator, out.len())?;
    for (slot, &g) in out.iter_mut().zip(generator.iter()) {
        *slot = truncate_ratio(residue(n, n_points, g), u128::from(n_points));
    }
    Ok(())
}

/// Makes a generating vector from one whole number. Use it when you want a lattice rule and you
/// have no vector of your own.
///
/// The Korobov generating vector `(1, a, a^2, ...) modulo n_points`.
///
/// `out[j] = a^j mod n_points`, so `out[0] = 1 mod n_points`. Each later entry is the
/// previous entry times `a`, modulo `n_points`, with the product formed in `u128`. An empty
/// `out` is allowed and writes nothing. Every `a` is allowed. `n_points` must be at least 1.
///
/// # Usage
///
/// Use this to build integer generators for [`crate::lattice_point`]; use a
/// caller-chosen vector instead when powers of one multiplier are unsuitable.
/// `a` is any `u64` multiplier, `n_points` is a positive `u64` point count,
/// and `out.len()` sets the vector length; an empty output is allowed.
/// Entries are integer residues, not unit-interval coordinates. With
/// `n_points == 1`, every entry is zero; this does not select an optimal rule.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"n_points"` when `n_points` is 0. `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::korobov_generator;
/// let mut g = [0_u64; 3];
/// korobov_generator(76, 1021, &mut g).unwrap();
/// assert_eq!(g, [1, 76, 671]);
/// ```
///
/// # How it fits
///
/// Pass the result to [`lattice_point`] or [`shifted_lattice_point`]. For background, see [modular
/// arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
///
/// # See also
///
/// - [`crate::lattice_point`]: points using the resulting vector.
/// - [`crate::shifted_lattice_point`]: points with a shift modulo one.
///
/// Each entry is in the range `0..n_points`.
///
/// # References
///
/// - Method: `docs/methods/lattice.md#korobov_generator`.
/// - `hlawka1962` (see-also), locator missing, read: none.
pub fn korobov_generator(a: u64, n_points: u64, out: &mut [u64]) -> Result<(), Error> {
    check_n_points(n_points)?;
    let modulus = u128::from(n_points);
    let mut value = 1_u128 % modulus;
    for slot in out.iter_mut() {
        // The remainder is below the u64 modulus, so this conversion always fits.
        *slot = u64::try_from(value).map_err(|_| Error::InvalidInput {
            name: "n_points",
            reason: "modular remainder must fit in u64",
        })?;
        value = (value * u128::from(a)) % modulus;
    }
    Ok(())
}

/// Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many
/// different but equally good copies of a lattice rule.
///
/// The point `n` of a rank-1 lattice rule with a shift modulo 1.
///
/// The shift is first the 64-bit fixed-point value `D_j = floor(shift[j] * 2^64)`, formed
/// as `(shift[j].to_f64() * 2^64) as u64` (bits of the shift below `2^-64` are dropped).
/// With `r_j = ((n mod N) * (generator[j] mod N)) mod N` and `M = N * 2^64`, coordinate
/// `j` is `(r_j * 2^64 + D_j * N) mod M` over `M`, truncated to `T`: the exact value of
/// `frac(n * generator[j] / N + D_j / 2^64)`. The sum modulo `M` does not overflow `u128`.
/// Each coordinate is in `[0, 1)`.
///
/// The checks of [`lattice_point`] come first. Then `shift.len()` must equal `out.len()`,
/// and each shift must be finite and in `[0, 1)` (`-0.0` counts as 0). A failed check does
/// not change `out`.
///
/// # Usage
///
/// Use this for a lattice rule shifted modulo one; use [`crate::lattice_point`]
/// for the unshifted rule. `n_points` is a positive `u64` count; every `u64` index
/// `n` is allowed with period `n_points`. `out` must be nonempty; `generator`
/// and `shift` must have the same length as `out`. Generator entries are `u64`.
/// Shifts are dimensionless, finite values in `[0, 1)`, not angles; outputs
/// also lie in `[0, 1)`. A shift of 1 is invalid; bits below `2^-64` are dropped.
/// A zero shift gives the unshifted rule.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"n_points"` when zero, `"out"` when empty, or `"shift"`
/// when a shift is not finite or outside `[0, 1)`. [`Error::LengthMismatch`]
/// `"generator"` or `"shift"` when that slice and `out` differ in length.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::shifted_lattice_point;
/// let mut p = [0.0_f64; 1];
/// shifted_lattice_point(0, 4, &[1], &[0.25], &mut p).unwrap();
/// assert_eq!(p, [0.25]);
/// ```
///
/// # How it fits
///
/// Start from [`lattice_point`] and a vector from [`korobov_generator`]. Measure each shifted copy
/// with [`wrap_around_discrepancy_squared`](crate::wrap_around_discrepancy_squared). For
/// background, see [lattice](https://en.wikipedia.org/wiki/Lattice_(group)).
///
/// # See also
///
/// - [`crate::lattice_point`]: the unshifted rule.
/// - [`crate::korobov_generator`]: integer generating vectors.
///
/// Both float types are accepted; `f32` keeps fewer bits of each coordinate than `f64`.
///
/// # References
///
/// - Method: `docs/methods/lattice.md#shifted_lattice_point`.
/// - `cranley1976` (see-also), locator missing, read: none.
pub fn shifted_lattice_point<T: Float>(
    n: u64,
    n_points: u64,
    generator: &[u64],
    shift: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    check_lattice(n_points, generator, out.len())?;
    if shift.len() != out.len() {
        return Err(Error::LengthMismatch {
            name: "shift",
            expected: out.len(),
            got: shift.len(),
        });
    }
    for &s in shift {
        if !s.is_finite() || s < T::ZERO || s >= T::ONE {
            return Err(Error::InvalidInput {
                name: "shift",
                reason: "must be finite and in [0, 1)",
            });
        }
    }
    let modulus = u128::from(n_points) << 64;
    for (slot, (&g, &s)) in out.iter_mut().zip(generator.iter().zip(shift.iter())) {
        *slot = truncate_ratio(
            shifted_numerator(residue(n, n_points, g), s, n_points),
            modulus,
        );
    }
    Ok(())
}

/// `n_points >= 1`, else [`Error::InvalidInput`] `"n_points"`.
fn check_n_points(n_points: u64) -> Result<(), Error> {
    if n_points == 0 {
        Err(Error::InvalidInput {
            name: "n_points",
            reason: "must be at least 1",
        })
    } else {
        Ok(())
    }
}

/// The checks of `lattice_point`, in order. A failure means the caller writes nothing.
fn check_lattice(n_points: u64, generator: &[u64], out_len: usize) -> Result<(), Error> {
    check_n_points(n_points)?;
    if out_len == 0 {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "the length (the dimension) must be at least 1",
        });
    }
    if generator.len() != out_len {
        return Err(Error::LengthMismatch {
            name: "generator",
            expected: out_len,
            got: generator.len(),
        });
    }
    Ok(())
}

/// `((n mod N) * (g mod N)) mod N`, with the product in `u128`. `n_points >= 1`.
fn residue(n: u64, n_points: u64, g: u64) -> u128 {
    let modulus = u128::from(n_points);
    (u128::from(n % n_points) * u128::from(g % n_points)) % modulus
}

/// `(r * 2^64 + D * N) mod (N * 2^64)`, `D = floor(shift * 2^64)`.
///
/// `a = r * 2^64` and `b = D * N` are below `M`, and `a + b` can pass `u128::MAX`. The sum
/// modulo `M` is `a + b` when `a < M - b`, otherwise `a - (M - b)`.
fn shifted_numerator<T: Float>(r: u128, shift: T, n_points: u64) -> u128 {
    let n = u128::from(n_points);
    let m = n << 64;
    // For a normal f64, shift * 2^64 is significand * 2^(exponent - 1011).
    // Smaller exponents (including subnormals and signed zero) truncate to zero.
    let bits = shift.to_f64().to_bits();
    let exponent = (bits >> 52) & 0x7ff;
    let significand = u128::from((bits & ((1_u64 << 52) - 1)) | (1_u64 << 52));
    let d = if exponent < 959 {
        0
    } else if exponent < 1011 {
        significand >> (1011 - exponent)
    } else {
        significand << (exponent - 1011)
    };
    let a = r << 64;
    let b = d * n;
    if a < m - b { a + b } else { a - (m - b) }
}

/// Construct a rank-1 lattice vector component by component.
///
/// Minimize `e2 = -1 + sum_k prod_j (1 + weights[j] * q(k * out[j] mod n)) / n`,
/// where `n = n_points` and `q(r) = (6*r*r - 6*r*n + n*n)/(n*n)`.
/// The first component is 1. Each later component is the smallest coprime
/// candidate in `1..n` attaining the minimum, with rounding ties resolved downward.
/// `work` holds running products. Search is quadratic in `n_points`;
/// f32 ranking recomputes f64 prefix products. Only caller storage is used.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n_points` outside `2..=2^20`, dimension outside
/// `1..=crate::MAX_DIMENSION`, or weights that are negative or nonfinite.
/// [`Error::LengthMismatch`] for `out` differing from `weights` in length or
/// `work` differing from `n_points` in length. Checks precede all writes.
/// Very large finite weights can overflow the returned criterion and workspace.
///
/// # Usage
///
/// Use this to choose an integer generating vector for [`crate::lattice_point`]
/// when you have per-dimension weights; use [`crate::korobov_generator`] for a
/// cheaper power-of-one-multiplier vector. `n_points` is a count in `2..=2^20`,
/// `weights` are finite nonnegative dimensionless values, and `out` and `work`
/// are caller buffers. The result is the criterion `e2`, not a coordinate.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::lattice::cbc_generator;
/// let mut vector = [0; 2];
/// let mut work = [0.0_f64; 31];
/// let e2 = cbc_generator(31, &[1.0, 0.25], &mut vector, &mut work).unwrap();
/// assert_eq!(vector[0], 1);
/// assert!(e2 >= 0.0);
/// ```
///
/// # See also
///
/// - [`crate::lattice_point`]: points using the resulting vector.
/// - [`crate::korobov_generator`]: a generating vector built from powers.
///
/// Each component of `out` is in the range `1..n_points`.
///
/// # References
///
/// - Method: `docs/methods/lattice.md#cbc_generator`.
/// - Gap: no source read and no derivation written.
pub fn cbc_generator<T: Float>(
    n_points: u64,
    weights: &[T],
    out: &mut [u64],
    work: &mut [T],
) -> Result<T, Error> {
    check_cbc(n_points, weights, out.len(), work.len())?;
    work.fill(T::ONE);
    for (j, &weight) in weights.iter().enumerate() {
        let mut best = 1;
        let mut minimum = f64::INFINITY;
        if j != 0 && weight > T::ZERO {
            for z in 1..=n_points / 2 {
                if cbc_gcd(z, n_points) != 1 {
                    continue;
                }
                let (score, scale) = cbc_score(n_points, z, work, (weights, out, j));
                let tolerance = 32.0 * f64::EPSILON * scale;
                if score < minimum - tolerance {
                    best = z;
                    minimum = score;
                }
            }
        }
        if let Some(slot) = out.get_mut(j) {
            *slot = best;
        }
        for (k, product) in (0..n_points).zip(work.iter_mut()) {
            *product = *product * (T::ONE + weight * cbc_q::<T>(k * best % n_points, n_points));
        }
    }
    let sum = work.iter().fold(T::ZERO, |sum, &x| sum + x);
    finite_criterion(sum / T::from_u64(n_points) - T::ONE)
}

/// A criterion that overflowed is an error of the weights, never a NaN or an infinity.
fn finite_criterion<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::InvalidInput {
            name: "weights",
            reason: "the criterion overflows",
        })
    }
}

fn check_cbc<T: Float>(n: u64, weights: &[T], out: usize, work: usize) -> Result<(), Error> {
    let invalid = |name, reason| Err(Error::InvalidInput { name, reason });
    if !(2..=1 << 20).contains(&n) {
        return invalid("n_points", "must be in 2..=2^20");
    }
    if weights.is_empty() || weights.len() > crate::MAX_DIMENSION {
        return invalid("weights", "dimension must be in 1..=MAX_DIMENSION");
    }
    for (name, expected, got) in [
        ("out", weights.len(), out),
        ("work", usize::try_from(n).unwrap_or(0), work),
    ] {
        if expected != got {
            return Err(Error::LengthMismatch {
                name,
                expected,
                got,
            });
        }
    }
    if weights.iter().any(|&w| !w.is_finite() || w < T::ZERO) {
        return invalid("weights", "must be finite and nonnegative");
    }
    Ok(())
}

fn cbc_gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn cbc_q<T: Float>(r: u64, n: u64) -> T {
    let square = n * n;
    let term = 6 * r * (n - r);
    if square >= term {
        T::from_u64(square - term) / T::from_u64(square)
    } else {
        -T::from_u64(term - square) / T::from_u64(square)
    }
}

/// Evaluate the weighted squared L2 criterion of a caller supplied rank-1 lattice vector.
///
/// `e2 = -1 + sum_k prod_j (1 + weights[j] * q(k * (generator[j] mod n) mod n, n)) / n`.
/// Products are formed in ascending dimension order and the sum in ascending point order.
///
/// # Usage
///
/// Score any rank-1 lattice vector with finite nonnegative dimension weights. `n_points`
/// must be in `2..=2^20`; the vector and weights must have equal dimensions from 1 to
/// [`crate::MAX_DIMENSION`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an invalid point count, empty or oversized vector,
/// or nonfinite or negative weights. Returns [`Error::LengthMismatch`] when weights and
/// generator have different lengths.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::lattice::lattice_criterion;
/// let e2 = lattice_criterion(4, &[1, 3], &[1.0_f64, 0.25]).unwrap();
/// assert!(e2 >= 0.0);
/// ```
///
/// # See also
///
/// - [`cbc_generator`]: construct a vector minimizing this criterion.
/// - [`lattice_point`]: evaluate points of a lattice rule.
///
/// Both float types are accepted; `f32` gives fewer correct digits than `f64`. The accepted
/// `n_points` range is `2..=2^20`.
///
/// # References
///
/// - Method: `docs/methods/lattice.md#lattice_criterion`.
/// - Gap: no source read and no derivation written.
pub fn lattice_criterion<T: Float>(
    n_points: u64,
    generator: &[u64],
    weights: &[T],
) -> Result<T, Error> {
    if !(2..=1 << 20).contains(&n_points) {
        return Err(Error::InvalidInput {
            name: "n_points",
            reason: "must be in 2..=2^20",
        });
    }
    if generator.is_empty() || generator.len() > crate::MAX_DIMENSION {
        return Err(Error::InvalidInput {
            name: "generator",
            reason: "dimension must be in 1..=MAX_DIMENSION",
        });
    }
    if generator.len() != weights.len() {
        return Err(Error::LengthMismatch {
            name: "weights",
            expected: generator.len(),
            got: weights.len(),
        });
    }
    if weights.iter().any(|&w| !w.is_finite() || w < T::ZERO) {
        return Err(Error::InvalidInput {
            name: "weights",
            reason: "must be finite and nonnegative",
        });
    }
    let mut sum = T::ZERO;
    for k in 0..n_points {
        let mut product = T::ONE;
        for (&g, &weight) in generator.iter().zip(weights) {
            let r = (u128::from(k) * u128::from(g % n_points)) % u128::from(n_points);
            let r = u64::try_from(r).map_err(|_| Error::InvalidInput {
                name: "n_points",
                reason: "modular remainder must fit in u64",
            })?;
            product = product * (T::ONE + weight * cbc_q::<T>(r, n_points));
        }
        sum = sum + product;
    }
    finite_criterion(sum / T::from_u64(n_points) - T::ONE)
}

fn cbc_score<T: Float>(n: u64, z: u64, work: &[T], prefix: (&[T], &[u64], usize)) -> (f64, f64) {
    let mut sum = 0.0;
    let mut scale = 0.0;
    for (k, &product) in (0..n).zip(work) {
        let value = if T::MANTISSA_DIGITS == 53 {
            product.to_f64()
        } else {
            let (weights, vector, j) = prefix;
            weights.iter().zip(vector).take(j).fold(1.0, |p, (&w, &g)| {
                p * (1.0 + w.to_f64() * cbc_q::<f64>(k * g % n, n))
            })
        };
        let term = value * cbc_q::<f64>(k * z % n, n);
        sum += term;
        scale += term.abs();
    }
    (sum, scale)
}

/// A point of an extensible base-2 rank-1 lattice sequence, truncated to `T`.
///
/// Reverse the lowest `m_max` bits of `i` to obtain `k`. Coordinate `j` is
/// `((k * (generator[j] mod 2^m_max)) mod 2^m_max) / 2^m_max`, truncated by
/// design point Q2, with the product formed in `u128`.
///
/// # Usage
///
/// Choose `m_max` in `1..=63` and a nonempty generating vector matching `out`.
/// Every `u64` index and generator entry is accepted; indices repeat with period
/// `2^m_max`. For each `m <= m_max`, the first `2^m` points form the lattice rule
/// with `2^m` points and the generator reduced modulo `2^m`, in bit-reversed order.
/// Even or zero generator entries may give repeated points. Coordinates lie in `[0, 1)`.
///
/// # Errors
///
/// Checks, in order: [`Error::InvalidInput`] `"m_max"` outside `1..=63`,
/// [`Error::InvalidInput`] `"out"` for an empty output, then [`Error::LengthMismatch`]
/// `"generator"` for unequal slice lengths. A failed check leaves `out` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::lattice::embedded_lattice_point;
/// let mut point = [0.0_f64; 2];
/// embedded_lattice_point(2, 5, &[1, 3], &mut point).unwrap();
/// assert_eq!(point, [0.25, 0.75]);
/// ```
///
/// # See also
///
/// [`embedded_lattice_point_u64`] returns the exact numerators; [`lattice_point`]
/// evaluates a fixed lattice rule.
///
/// Both float types are accepted; `f32` keeps fewer bits of each coordinate than `f64`.
///
/// # References
///
/// - Method: `docs/methods/lattice.md#embedded_lattice_point`.
pub fn embedded_lattice_point<T: Float>(
    i: u64,
    m_max: u32,
    generator: &[u64],
    out: &mut [T],
) -> Result<(), Error> {
    let modulus = check_embedded_lattice(m_max, generator, out.len())?;
    let k = i.reverse_bits() >> (64 - m_max);
    for (slot, &g) in out.iter_mut().zip(generator) {
        *slot = truncate_ratio(residue(k, modulus, g), u128::from(modulus));
    }
    Ok(())
}

/// Exact integer numerators of an extensible base-2 rank-1 lattice sequence.
///
/// # Usage
///
/// The denominator is `2^m_max`. With `k` the reversal of the lowest `m_max` bits
/// of `i`, each output is `(k * (generator[j] mod 2^m_max)) mod 2^m_max`,
/// formed in `u128`. Choose `m_max` in `1..=63` and nonempty slices of equal length.
/// Indices repeat with period `2^m_max`; generators accept every `u64` value.
/// Prefixes of length `2^m`, for `m <= m_max`, form the corresponding smaller rule.
///
/// # Errors
///
/// Checks, in order: [`Error::InvalidInput`] `"m_max"` outside `1..=63`,
/// [`Error::InvalidInput`] `"out"` for an empty output, then [`Error::LengthMismatch`]
/// `"generator"` for unequal slice lengths. A failed check leaves `out` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::lattice::embedded_lattice_point_u64;
/// let mut numerators = [0; 2];
/// embedded_lattice_point_u64(2, 5, &[1, 3], &mut numerators).unwrap();
/// assert_eq!(numerators, [8, 24]);
/// ```
///
/// # See also
///
/// [`embedded_lattice_point`] converts the exact fractions to floats by truncation.
///
/// Each numerator is in the range `0..2^m_max`.
///
/// # References
///
/// - Same method as `embedded_lattice_point`.
pub fn embedded_lattice_point_u64(
    i: u64,
    m_max: u32,
    generator: &[u64],
    out: &mut [u64],
) -> Result<(), Error> {
    let modulus = check_embedded_lattice(m_max, generator, out.len())?;
    let k = i.reverse_bits() >> (64 - m_max);
    for (slot, &g) in out.iter_mut().zip(generator) {
        // The remainder is below 2^m_max with m_max <= 63, so it fits in u64.
        *slot = u64::try_from(residue(k, modulus, g)).map_err(|_| Error::InvalidInput {
            name: "m_max",
            reason: "modular remainder must fit in u64",
        })?;
    }
    Ok(())
}

fn check_embedded_lattice(m_max: u32, generator: &[u64], out_len: usize) -> Result<u64, Error> {
    if !(1..=63).contains(&m_max) {
        return Err(Error::InvalidInput {
            name: "m_max",
            reason: "must be in 1..=63",
        });
    }
    let modulus = 1_u64 << m_max;
    check_lattice(modulus, generator, out_len)?;
    Ok(modulus)
}

#[rustfmt::skip]
#[path = "generated/lattice.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::shifted_numerator;

    #[test]
    fn shifted_numerator_wraps_at_the_modulus() {
        // n = 2, M = 2^65. A shift of 1/2 gives D = 2^63 and D * n = 2^64.
        assert_eq!(shifted_numerator::<f64>(0, 0.5, 2), 1_u128 << 64);
        // r = 1 gives a = 2^64 = M - b: the sum is M, which is 0 modulo M.
        assert_eq!(shifted_numerator::<f64>(1, 0.5, 2), 0);
    }
}
