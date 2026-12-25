//! Sobol points with nested uniform scrambling in base 2.
//!
//! Row `OWEN-SCRAMBLED-SOBOL`; replay and property tests are in `tests/owen_sobol.rs`.
//! The spec file below holds the formula, the input rules, the citations and the routes.
//!
//! Signature:
//!
//! ```text
//! pub fn owen_sobol_point<T: Float>(n: u64, seed: u64, out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/owen_sobol.yaml` | `owen_sobol_point` | `points.tsv owen_sobol_point` |
//!
//! Method (design points Q7 and Q8 of `PLAN.md`; the fixture rows are exact). Input check:
//! `crate::error::check_out_len(out.len(), crate::halton::MAX_DIMENSION)`. Then compute the
//! Sobol point of index `n` with `crate::sobol::sobol_point_u64` into a local
//! `[u64; MAX_DIMENSION]` array (no allocation), and set
//! `out[j] = crate::exact::unit_from_fixed(crate::owen::owen_scramble_u64(x_j,
//! crate::hash::dimension_seed(seed, j)))`.
//!
//! The nested scrambling keeps the net property: the first `2^m` scrambled points of
//! coordinates `0 .. s-1` are a `(t, m, s)`-net with the `t` of the unscrambled points.

use crate::error::{Error, check_out_len};
use crate::float::Float;
use crate::halton::MAX_DIMENSION;

/// Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good
/// Sobol sets, for example to measure the error of an estimate.
///
/// The Sobol point of index `n` with nested uniform scrambling of each coordinate.
///
/// Coordinate `j` of the Sobol point of [`sobol_point_u64`](crate::sobol::sobol_point_u64)
/// (the direction numbers of this crate, NOT those of Joe and Kuo) is scrambled with
/// [`owen_scramble_u64`](crate::owen::owen_scramble_u64) and then truncated to `T`, so
/// every coordinate is in `[0, 1)`. The seed of coordinate `j` is
/// [`dimension_seed`](crate::hash::dimension_seed)`(seed, j)`, so the point is fixed bit
/// for bit by `n`, `seed` and `out.len()`.
///
/// The scrambling keeps the net property: the first `2^m` scrambled points of the first
/// `s` coordinates are a `(t, m, s)`-net in base 2 with the `t` of the unscrambled points.
///
/// The function uses a stack array of [`MAX_DIMENSION`] `u64` values (8000 bytes) and
/// does not allocate. It is not a cryptographic generator.
///
/// # Usage
///
/// Use this for multidimensional Sobol points with nested scrambling; use
/// [`crate::sobol_point`] for unscrambled points. `n` is any zero-based `u64`
/// index, `seed` is any `u64` key, and `out.len()` is the dimension (`1..=1000`).
/// Coordinates are dimensionless in `[0, 1)` for `f32` and `f64`.
/// Keep the seed fixed across points. These direction numbers are the crate's
/// own, with high-dimensional quality not tuned; they are not Joe-Kuo numbers.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::owen_sobol_point;
/// let mut p = [0.0_f64; 3];
/// owen_sobol_point(1, 5, &mut p).unwrap();
/// // Every coordinate is in the half-open unit interval.
/// assert!(p.iter().all(|y| (0.0..1.0).contains(y)));
/// ```
///
/// # How it fits
///
/// Use [`sobol_point`](crate::sobol_point) for no scramble. It combines
/// [`dimension_seed`](crate::dimension_seed) and [`owen_scramble_u64`](crate::owen_scramble_u64).
/// For one dimension use [`owen_van_der_corput`](crate::owen_van_der_corput). For background, see
/// [Sobol sequence](https://en.wikipedia.org/wiki/Sobol_sequence).
///
/// # See also
///
/// - [`crate::sobol_point`]: the unscrambled point.
/// - [`crate::owen_van_der_corput`]: a one-dimensional scrambled sequence.
/// - [`crate::scrambled_halton_point`]: affine scrambling in prime bases.
///
/// # References
///
/// - Method: `docs/methods/owen_sobol.md#owen_sobol_point`.
/// - `owen1995` (see-also), locator missing, read: none.
/// - Gap: uses the Sobol point `sobol_point_u64`, which is next part.
pub fn owen_sobol_point<T: Float>(n: u64, seed: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    let mut buffer = [0_u64; MAX_DIMENSION];
    // The check above gives `out.len() <= MAX_DIMENSION`.
    let (x, _) = buffer.split_at_mut(out.len());
    crate::sobol::sobol_point_u64(n, x)?;
    for (j, (slot, &x_j)) in out.iter_mut().zip(x.iter()).enumerate() {
        let scrambled = crate::owen::owen_scramble_u64(x_j, crate::hash::dimension_seed(seed, j));
        *slot = crate::exact::unit_from_fixed(scrambled);
    }
    Ok(())
}

/// The mask of the `r` leading bits of a `u64`; 0 for `r = 0`.
fn top_bits(r: u32) -> u64 {
    if r == 0 { 0 } else { u64::MAX << (64 - r) }
}

/// Linear matrix scrambling of the fixed-point value `x` with the seed `s`, without the shift.
fn lms_u64(x: u64, s: u64) -> u64 {
    use crate::hash::mix64;
    let mut y = 0_u64;
    for r in 0..64_u32 {
        let w = mix64(s ^ mix64(u64::from(r) + 1)) & top_bits(r);
        let bit = ((x >> (63 - r)) & 1) ^ u64::from((x & w).count_ones() & 1);
        y |= bit << (63 - r);
    }
    y
}

/// The Sobol point of index `n` with a random digital shift of each coordinate.
///
/// Coordinate `j` of [`sobol_point_u64`](crate::sobol::sobol_point_u64) is combined by XOR with
/// `mix64(dimension_seed(seed, j))` and truncated to `T`, so every coordinate is in `[0, 1)`.
/// The shift keeps the net property. The function uses a stack array of [`MAX_DIMENSION`]
/// `u64` values and does not allocate. It is not a cryptographic generator.
///
/// # Usage
///
/// Use this for the cheapest randomisation of Sobol points. `n` is any `u64` index, `seed`
/// any `u64` key, and `out.len()` is the dimension (`1..=1000`). Keep the seed fixed across
/// points. The bits follow the hash rule of this crate.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::owen_sobol::digital_shift_sobol_point;
/// let mut p = [0.0_f64; 3];
/// digital_shift_sobol_point(1, 5, &mut p).unwrap();
/// assert!(p.iter().all(|y| (0.0..1.0).contains(y)));
/// ```
///
/// # See also
///
/// - [`owen_sobol_point`]: nested uniform scrambling.
/// - [`lms_sobol_point`]: linear matrix scrambling plus a shift.
///
/// Both float types are accepted; `f32` keeps fewer bits of each coordinate than `f64`.
///
/// # References
///
/// - Method: `docs/methods/owen_sobol.md#digital_shift_sobol_point`.
/// - Gap: uses the Sobol point `sobol_point_u64`, which is next part.
pub fn digital_shift_sobol_point<T: Float>(n: u64, seed: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    let mut buffer = [0_u64; MAX_DIMENSION];
    // The check above gives `out.len() <= MAX_DIMENSION`.
    let (x, _) = buffer.split_at_mut(out.len());
    crate::sobol::sobol_point_u64(n, x)?;
    for (j, (slot, &x_j)) in out.iter_mut().zip(x.iter()).enumerate() {
        let s = crate::hash::dimension_seed(seed, j);
        *slot = crate::exact::unit_from_fixed(x_j ^ crate::hash::mix64(s));
    }
    Ok(())
}

/// The Sobol point of index `n` with linear matrix scrambling and a digital shift, as `u64`.
///
/// With `s = dimension_seed(seed, j)`, row `r` (from the top bit) of the scrambling matrix is
/// `mix64(s ^ mix64(r + 1))` masked to the `r` leading bits, plus the unit diagonal. Bit `r`
/// of the result is bit `r` of `x` XOR the parity of `x & w_r`; then the result gets an XOR with
/// `mix64(s)`. The matrix is lower triangular with unit diagonal, so the net property is kept.
/// The function does not allocate.
///
/// # Usage
///
/// Use this when exact 64-bit fixed-point values are needed. `n` is any `u64` index, `seed`
/// any `u64` key, and `out.len()` is the dimension (`1..=1000`).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::owen_sobol::lms_sobol_point_u64;
/// let mut p = [0_u64; 3];
/// lms_sobol_point_u64(1, 5, &mut p).unwrap();
/// ```
///
/// # See also
///
/// - [`lms_sobol_point`]: the same as floating-point values.
/// - [`digital_shift_sobol_point`]: the shift only.
///
/// Each value is a numerator in units of `2^-64`; the fraction it represents is in the
/// range `[0, 1)`.
///
/// # References
///
/// - Same method as `lms_sobol_point`.
/// - Gap: same as `lms_sobol_point`, which is a gap.
pub fn lms_sobol_point_u64(n: u64, seed: u64, out: &mut [u64]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    crate::sobol::sobol_point_u64(n, out)?;
    for (j, slot) in out.iter_mut().enumerate() {
        let s = crate::hash::dimension_seed(seed, j);
        *slot = lms_u64(*slot, s) ^ crate::hash::mix64(s);
    }
    Ok(())
}

/// The Sobol point of index `n` with linear matrix scrambling and a digital shift.
///
/// The value of [`lms_sobol_point_u64`] truncated to `T`, so every coordinate is in `[0, 1)`.
/// The function uses a stack array of [`MAX_DIMENSION`] `u64` values and does not allocate.
///
/// # Usage
///
/// Use this for randomised Sobol points that keep the net property. `n` is any `u64` index,
/// `seed` any `u64` key, and `out.len()` is the dimension (`1..=1000`).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::owen_sobol::lms_sobol_point;
/// let mut p = [0.0_f64; 3];
/// lms_sobol_point(1, 5, &mut p).unwrap();
/// assert!(p.iter().all(|y| (0.0..1.0).contains(y)));
/// ```
///
/// # See also
///
/// - [`lms_sobol_point_u64`]: the fixed-point values.
/// - [`owen_sobol_point`]: nested uniform scrambling.
///
/// Both float types are accepted; `f32` keeps fewer bits of each coordinate than `f64`.
///
/// # References
///
/// - Method: `docs/methods/owen_sobol.md#lms_sobol_point`.
/// - Gap: uses the Sobol point `sobol_point_u64`, which is next part.
pub fn lms_sobol_point<T: Float>(n: u64, seed: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    let mut buffer = [0_u64; MAX_DIMENSION];
    // The check above gives `out.len() <= MAX_DIMENSION`.
    let (y, _) = buffer.split_at_mut(out.len());
    lms_sobol_point_u64(n, seed, y)?;
    for (slot, &v) in out.iter_mut().zip(y.iter()) {
        *slot = crate::exact::unit_from_fixed(v);
    }
    Ok(())
}
