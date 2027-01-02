//! The squares of the wrap-around L2 discrepancy and of the mixture discrepancy.
//!
//! Design point Q9 (`PLAN.md`). Each value is the square, as `scipy.stats.qmc.discrepancy`
//! gives it for `WD` and `MD`. A point set is `n` points of dimension `dim` in `points`,
//! point `i` in `points[i * dim .. (i + 1) * dim]`. The work of each function is
//! `n * n * dim` products; there is no limit on `n`.

use crate::error::Error;
use crate::float::Float;

/// Input checks, in order: `dim >= 1`; `points.len()` is at least `dim` and a multiple of
/// `dim`; every coordinate is not NaN and lies in `[0, 1]`. Returns the number of points.
fn check_points<T: Float>(points: &[T], dim: usize) -> Result<usize, Error> {
    if dim == 0 {
        return Err(Error::InvalidInput {
            name: "dim",
            reason: "must be at least 1",
        });
    }
    if points.len() < dim || points.len() % dim != 0 {
        return Err(Error::InvalidInput {
            name: "points",
            reason: "the length must be at least the dimension and a multiple of it",
        });
    }
    for &x in points {
        if Float::is_nan(x) || x < T::ZERO || x > T::ONE {
            return Err(Error::InvalidInput {
                name: "points",
                reason: "each coordinate must not be NaN and must lie in [0, 1]",
            });
        }
    }
    Ok(points.len() / dim)
}

/// Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps
/// around. Use it for sets that repeat, such as lattice rules.
///
/// The square of the wrap-around L2 discrepancy of `points`.
///
/// The value is the square, as `scipy.stats.qmc.discrepancy` gives it for `WD` (not the
/// square root). With `n` points of dimension `dim` and `d = |x_ik - x_jk|`:
///
/// `t1 = -(4/3)^dim` (repeated multiplication from 1, then the sign),
/// `s2 = sum_i sum_j prod_k (3/2 - d * (1 - d))` over every ordered pair `(i, j)`
/// (`i` outer, `j` inner, coordinates `k` in order),
/// `result = (t1 - 0) + s2 / (n * n)`.
///
/// The work is `n * n * dim` products. There is no limit on `n`.
///
/// `dim` must be at least 1. `points.len()` must be at least `dim` and a multiple of `dim`.
/// Each coordinate must not be NaN and must lie in `[0, 1]`.
///
/// # Usage
///
/// Use this to measure periodic L2 uniformity; use
/// [`crate::centered_discrepancy_squared`] for centered, nonperiodic uniformity.
/// `points` contains dimensionless coordinates in `[0, 1]`, including both
/// endpoints; NaN is invalid. `dim` is a positive coordinate count and the
/// slice length must be a nonzero multiple of it, with each point contiguous.
/// The result is a square, not a root. Work is `n * n * dim` for `n` points,
/// with no point-count limit; do not pass column-major coordinates.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"points"` if the computed result
/// is nonfinite. Products can overflow in high dimension even with valid coordinates.
///
/// [`Error::InvalidInput`] `"dim"` when `dim` is 0, and `"points"` when the length is not a
/// positive multiple of `dim` or a coordinate is NaN or outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::wrap_around_discrepancy_squared;
/// let y = wrap_around_discrepancy_squared(&[0.5_f64], 1).unwrap();
/// // The spec bounds error by k * epsilon * scale; the scale is at least 1.
/// assert!((y - 1.0 / 6.0).abs() <= f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Use it on [`lattice_point`](crate::lattice_point) sets. Compare it with
/// [`centered_discrepancy_squared`](crate::centered_discrepancy_squared).
/// [`wrap_around_discrepancy_squared_batch`](crate::wrap_around_discrepancy_squared_batch) runs
/// many sets at once. For background, see
/// [discrepancy](https://en.wikipedia.org/wiki/Equidistributed_sequence#Discrepancy).
///
/// # See also
///
/// - [`crate::centered_discrepancy_squared`]: centered, nonperiodic uniformity.
/// - [`crate::halton_points`]: row-major points suitable as input.
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy_periodic.md#wrap_around_discrepancy_squared`.
/// - `hickernell1998` (formula), locator missing, read: none.
/// - Gap: formula is published in a work that nobody read; no full derivation written.
pub fn wrap_around_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error> {
    let n_points = check_points(points, dim)?;
    let n = T::from_u64(n_points as u64);
    let four_thirds = T::from_f64(4.0 / 3.0);
    let mut t1 = T::ONE;
    for _ in 0..dim {
        t1 = t1 * four_thirds;
    }
    t1 = -t1;

    let three_halves = T::from_f64(1.5);
    let mut s2 = T::ZERO;
    for a in points.chunks(dim) {
        for b in points.chunks(dim) {
            let mut prod = T::ONE;
            for (&ak, &bk) in a.iter().zip(b.iter()) {
                let d = Float::abs(ak - bk);
                prod = prod * (three_halves - d * (T::ONE - d));
            }
            s2 = s2 + prod;
        }
    }
    crate::discrepancy::finite_discrepancy((t1 - T::ZERO) + s2 / (n * n))
}

/// Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views.
/// Use it when you want one number that is fair to both.
///
/// The square of the mixture discrepancy of `points`.
///
/// The value is the square, as `scipy.stats.qmc.discrepancy` gives it for `MD` (not the
/// square root). With `n` points of dimension `dim`, `u = |x_ik - 1/2|`, `a = x_ik`,
/// `b = x_jk` and `d = |a - b|`:
///
/// `t1 = (19/12)^dim` (repeated multiplication from 1),
/// `s1 = sum_i prod_k (5/3 - u * (1/4) - u * u * (1/4))`,
/// `s2 = sum_i sum_j prod_k (15/8 - |a - 1/2| * (1/4) - |b - 1/2| * (1/4) - d * (3/4)`
/// `+ d * d * (1/2))`
/// over every ordered pair `(i, j)` (`i` outer, `j` inner, coordinates `k` in order; each
/// kernel is evaluated from the left),
/// `result = (t1 - 2 * s1 / n) + s2 / (n * n)`.
///
/// The work is `n * n * dim` products. There is no limit on `n`.
///
/// `dim` must be at least 1. `points.len()` must be at least `dim` and a multiple of `dim`.
/// Each coordinate must not be NaN and must lie in `[0, 1]`.
///
/// # Usage
///
/// Use this to measure mixture uniformity; use
/// [`crate::wrap_around_discrepancy_squared`] for periodic uniformity alone.
/// `points` contains dimensionless coordinates in `[0, 1]`, including both
/// endpoints; NaN is invalid. `dim` is a positive coordinate count and the
/// slice length must be a nonzero multiple of it, with each point contiguous.
/// The result is a square, not a root. Work is `n * n * dim` for `n` points,
/// with no point-count limit; do not pass column-major coordinates.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"points"` if the computed result
/// is nonfinite. Products can overflow in high dimension even with valid coordinates.
///
/// [`Error::InvalidInput`] `"dim"` when `dim` is 0, and `"points"` when the length is not a
/// positive multiple of `dim` or a coordinate is NaN or outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::mixture_discrepancy_squared;
/// let y = mixture_discrepancy_squared(&[0.5_f64], 1).unwrap();
/// // The spec bounds error by k * epsilon * scale; the scale is at least 1.
/// assert!((y - 0.125).abs() <= f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Compare it with [`centered_discrepancy_squared`](crate::centered_discrepancy_squared) and
/// [`wrap_around_discrepancy_squared`].
/// [`mixture_discrepancy_squared_batch`](crate::mixture_discrepancy_squared_batch) runs many sets
/// at once. For background, see
/// [discrepancy](https://en.wikipedia.org/wiki/Equidistributed_sequence#Discrepancy).
///
/// # See also
///
/// - [`crate::wrap_around_discrepancy_squared`]: periodic uniformity alone.
/// - [`crate::halton_points`]: row-major points suitable as input.
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy_periodic.md#mixture_discrepancy_squared`.
/// - `zhou2013` (formula), locator missing, read: none.
/// - Gap: formula is published in a work that nobody read; no full derivation written.
pub fn mixture_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error> {
    let n_points = check_points(points, dim)?;
    let n = T::from_u64(n_points as u64);
    let nineteen_twelfths = T::from_f64(19.0 / 12.0);
    let mut t1 = T::ONE;
    for _ in 0..dim {
        t1 = t1 * nineteen_twelfths;
    }

    let five_thirds = T::from_f64(5.0 / 3.0);
    let quarter = T::from_f64(0.25);
    let mut s1 = T::ZERO;
    for p in points.chunks(dim) {
        let mut prod = T::ONE;
        for &x in p {
            let u = Float::abs(x - T::HALF);
            let term = (five_thirds - u * quarter) - (u * u) * quarter;
            prod = prod * term;
        }
        s1 = s1 + prod;
    }

    let fifteen_eighths = T::from_f64(15.0 / 8.0);
    let three_quarters = T::from_f64(0.75);
    let two = T::from_f64(2.0);
    let mut s2 = T::ZERO;
    for a in points.chunks(dim) {
        for b in points.chunks(dim) {
            let mut prod = T::ONE;
            for (&ak, &bk) in a.iter().zip(b.iter()) {
                let d = Float::abs(ak - bk);
                let ua = Float::abs(ak - T::HALF);
                let ub = Float::abs(bk - T::HALF);
                // Subtractions and the final addition, each from the left.
                let term = (((fifteen_eighths - ua * quarter) - ub * quarter) - d * three_quarters)
                    + (d * d) * T::HALF;
                prod = prod * term;
            }
            s2 = s2 + prod;
        }
    }
    crate::discrepancy::finite_discrepancy((t1 - two * s1 / n) + s2 / (n * n))
}

#[rustfmt::skip]
#[path = "generated/discrepancy_periodic.rs"]
mod forms;
pub use forms::*;
