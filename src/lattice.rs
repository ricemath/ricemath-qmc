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
/// # Errors
///
/// [`Error::InvalidInput`] `"n_points"` when `n_points` is 0, or `"out"` when `out` is
/// empty. [`Error::LengthMismatch`] `"generator"` when `generator` and `out` differ in
/// length.
///
/// # Example
///
/// ```
/// use ricemath_qmc::lattice::lattice_point;
/// let mut p = [0.0_f64; 2];
/// lattice_point(1, 4, &[1, 3], &mut p).unwrap();
/// assert_eq!(p, [0.25, 0.75]);
/// ```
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

/// The Korobov generating vector `(1, a, a^2, ...) modulo n_points`.
///
/// `out[j] = a^j mod n_points`, so `out[0] = 1 mod n_points`. Each later entry is the
/// previous entry times `a`, modulo `n_points`, with the product formed in `u128`. An empty
/// `out` is allowed and writes nothing. Every `a` is allowed. `n_points` must be at least 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"n_points"` when `n_points` is 0. `out` is not changed then.
///
/// # Example
///
/// ```
/// use ricemath_qmc::lattice::korobov_generator;
/// let mut g = [0_u64; 3];
/// korobov_generator(76, 1021, &mut g).unwrap();
/// assert_eq!(g, [1, 76, 671]);
/// ```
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
/// # Errors
///
/// The errors of [`lattice_point`]. [`Error::LengthMismatch`] `"shift"` when `shift` and
/// `out` differ in length. [`Error::InvalidInput`] `"shift"` when a shift is not finite or
/// not in `[0, 1)`.
///
/// # Example
///
/// ```
/// use ricemath_qmc::lattice::shifted_lattice_point;
/// let mut p = [0.0_f64; 1];
/// shifted_lattice_point(0, 4, &[1], &[0.25], &mut p).unwrap();
/// assert_eq!(p, [0.25]);
/// ```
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
