//! The squares of the L2-star discrepancy (Warnock formula) and of the centered L2
//! discrepancy of a point set.
//!
//! Status: implemented. Row `L2-STAR-AND-CENTERED-DISCREPANCY` wrote the functions below
//! and `tests/discrepancy.rs`, and set `status: implemented` in the spec files named
//! below.
//!
//! Signatures (kept exactly; the spec file holds the formula, the input rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn l2_star_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error>
//! pub fn centered_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/l2_star_discrepancy.yaml` | `l2_star_discrepancy_squared` | `discrepancy.tsv l2_star_discrepancy_squared` |
//! | `spec/centered_discrepancy.yaml` | `centered_discrepancy_squared` | `discrepancy.tsv centered_discrepancy_squared` |
//!
//! `points` holds `n` points of dimension `dim`, point `i` in `points[i * dim .. (i + 1) *
//! dim]`. Input checks in this order (a private helper in this file):
//! `dim >= 1`, else `Error::InvalidInput { name: "dim", .. }`; `points.len()` is at least
//! `dim` and a multiple of `dim`, else `InvalidInput` `"points"`; each coordinate is not NaN
//! and `0 <= x <= 1`, else `InvalidInput` `"points"`.
//!
//! Method (design point Q9 of `PLAN.md`; the tolerance factors of the fixture rows were
//! measured for this order of operations, so keep it). All arithmetic in `T`; `n` is
//! `T::from_u64(n as u64)`; constants are `T::from_f64` of the `f64` value.
//!
//! ```text
//! t1 = c^dim       (repeated multiplication from 1: c = 1/3 for L2-star, 13/12 centered)
//! c1 = (1/2)^(dim-1) for L2-star (repeated multiplication from 1), 2 for centered
//! s1 = sum over i in order of (product over k in order of f(x_ik))
//! s2 = sum over i in order, then over j in order, of (product over k of g(x_ik, x_jk))
//! result = (t1 - c1 * s1 / n) + s2 / (n * n)
//! ```
//!
//! L2-star: `f(x) = 1 - x * x`, `g(a, b) = 1 - max(a, b)`.
//! Centered: with `u = |x - 1/2|`: `f(x) = 1 + u * (1/2) - u * u * (1/2)`;
//! `g(a, b) = 1 + |a - 1/2| * (1/2) + |b - 1/2| * (1/2) - |a - b| * (1/2)`
//! (evaluated from the left). The double sum is the full sum over all ordered pairs
//! `(i, j)`, not the half sum. The work is `n * n * dim` products: the function has no
//! limit on `n`, its doc says so.

use crate::error::Error;
use crate::float::Float;

/// Checks `dim`, then the length of `points`, then each coordinate. Returns `n`.
fn point_count<T: Float>(points: &[T], dim: usize) -> Result<usize, Error> {
    // `dim` first: the length test divides by `dim`.
    if dim == 0 {
        return Err(Error::InvalidInput {
            name: "dim",
            reason: "must be at least 1",
        });
    }
    if points.len() < dim || points.len() % dim != 0 {
        return Err(Error::InvalidInput {
            name: "points",
            reason: "the length must be a non-zero multiple of dim",
        });
    }
    for &x in points {
        if x.is_nan() || x < T::ZERO || x > T::ONE {
            return Err(Error::InvalidInput {
                name: "points",
                reason: "a coordinate must lie in [0, 1] and not be NaN",
            });
        }
    }
    Ok(points.len() / dim)
}

/// `factor` multiplied `times` times, starting from 1 (`times == 0` returns 1).
fn product_from_one<T: Float>(factor: T, times: usize) -> T {
    let mut value = T::ONE;
    for _ in 0..times {
        value = value * factor;
    }
    value
}

/// `s1` over points in order, then `s2` over pairs `(i, j)` with `i` outer and `j` inner.
/// Each product runs over the coordinates in order, starting from 1.
fn term_sums<T, F, G>(points: &[T], dim: usize, mut f: F, mut g: G) -> (T, T)
where
    T: Float,
    F: FnMut(T) -> T,
    G: FnMut(T, T) -> T,
{
    let mut s1 = T::ZERO;
    for point in points.chunks(dim) {
        let mut prod = T::ONE;
        for &x in point {
            prod = prod * f(x);
        }
        s1 = s1 + prod;
    }
    let mut s2 = T::ZERO;
    for left in points.chunks(dim) {
        for right in points.chunks(dim) {
            let mut prod = T::ONE;
            for (&a, &b) in left.iter().zip(right.iter()) {
                prod = prod * g(a, b);
            }
            s2 = s2 + prod;
        }
    }
    (s1, s2)
}

/// The square of the L2-star discrepancy (Warnock's formula) of the point set `points`.
///
/// `points` holds `n` points of dimension `dim`: point `i` is
/// `points[i * dim .. (i + 1) * dim]`. With `f(x) = 1 - x * x` and
/// `g(a, b) = 1 - max(a, b)`:
///
/// ```text
/// t1 = (1/3)^dim                 (repeated multiplication from 1)
/// c1 = (1/2)^(dim - 1)           (repeated multiplication from 1)
/// s1 = sum over i of (prod over k of f(x_ik))
/// s2 = sum over i, then j, of (prod over k of g(x_ik, x_jk))
/// result = (t1 - c1 * s1 / n) + s2 / (n * n)
/// ```
///
/// `i` is the outer index of `s2` and `j` the inner index: every ordered pair, not the
/// half sum. Products run over the coordinates in order. Every operation is in `T`. `n`
/// is `T::from_u64(n as u64)` and each constant is `T::from_f64` of its `f64` value.
/// The result is the square (scipy returns the root for the L2-star discrepancy). The
/// work is `n * n * dim` products. There is no limit on `n`.
///
/// `dim` must be at least 1. `points.len()` must be at least `dim` and a multiple of
/// `dim`. Each coordinate must not be NaN and must lie in `[0, 1]`.
///
/// # Usage
///
/// Use this to measure origin-anchored L2-star uniformity; use
/// [`crate::centered_discrepancy_squared`] for centered rather than origin-anchored boxes.
/// `points` contains dimensionless coordinates in `[0, 1]`, including both
/// endpoints; NaN is invalid. `dim` is a positive coordinate count and the
/// slice length must be a nonzero multiple of it, with each point contiguous.
/// The result is a square, not a root. Work is `n * n * dim` for `n` points,
/// with no point-count limit; do not pass column-major coordinates.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dim"` when `dim` is 0, and `"points"` when the length is
/// not a positive multiple of `dim` or a coordinate is NaN or outside `[0, 1]`.
///
/// # Examples
///
/// One point at `1/2` in dimension 1. The square is `1/12`.
///
/// ```
/// use ricemath_qmc::l2_star_discrepancy_squared;
/// let y = l2_star_discrepancy_squared(&[0.5_f64], 1).unwrap();
/// assert!((y - 1.0 / 12.0).abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`centered_discrepancy_squared`](crate::centered_discrepancy_squared): centered rather than origin-anchored boxes.
/// - [`halton_points`](crate::halton_points): row-major points suitable as input.
pub fn l2_star_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error> {
    let n = point_count(points, dim)?;
    let count = T::from_u64(n as u64);
    let t1 = product_from_one(T::from_f64(1.0 / 3.0), dim);
    let c1 = product_from_one(T::from_f64(0.5), dim - 1);
    let (s1, s2) = term_sums(
        points,
        dim,
        |x| T::ONE - x * x,
        |a, b| {
            // `Float` has no `max`. Equal values take `a`.
            let m = if a >= b { a } else { b };
            T::ONE - m
        },
    );
    Ok((t1 - c1 * s1 / count) + s2 / (count * count))
}

/// The square of the centered L2 discrepancy of the point set `points`.
///
/// `points` holds `n` points of dimension `dim`: point `i` is
/// `points[i * dim .. (i + 1) * dim]`. With `u = |x - 1/2|`,
/// `f(x) = 1 + u * (1/2) - u * u * (1/2)` and, evaluated from the left,
/// `g(a, b) = 1 + |a - 1/2| * (1/2) + |b - 1/2| * (1/2) - |a - b| * (1/2)`:
///
/// ```text
/// t1 = (13/12)^dim               (repeated multiplication from 1)
/// c1 = 2
/// s1 = sum over i of (prod over k of f(x_ik))
/// s2 = sum over i, then j, of (prod over k of g(x_ik, x_jk))
/// result = (t1 - c1 * s1 / n) + s2 / (n * n)
/// ```
///
/// `i` is the outer index of `s2` and `j` the inner index: every ordered pair, not the
/// half sum. Products run over the coordinates in order. Every operation is in `T`. `n`
/// is `T::from_u64(n as u64)` and each constant is `T::from_f64` of its `f64` value.
/// The result is the square of the centered L2 discrepancy. The work is `n * n * dim`
/// products. There is no limit on `n`.
///
/// `dim` must be at least 1. `points.len()` must be at least `dim` and a multiple of
/// `dim`. Each coordinate must not be NaN and must lie in `[0, 1]`.
///
/// # Usage
///
/// Use this to measure centered L2 uniformity; use
/// [`crate::l2_star_discrepancy_squared`] for origin-anchored boxes.
/// `points` contains dimensionless coordinates in `[0, 1]`, including both
/// endpoints; NaN is invalid. `dim` is a positive coordinate count and the
/// slice length must be a nonzero multiple of it, with each point contiguous.
/// The result is a square, not a root. Work is `n * n * dim` for `n` points,
/// with no point-count limit; do not pass column-major coordinates.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dim"` when `dim` is 0, and `"points"` when the length is
/// not a positive multiple of `dim` or a coordinate is NaN or outside `[0, 1]`.
///
/// # Examples
///
/// One point at `1/2` in dimension 1. The square is `1/12`.
///
/// ```
/// use ricemath_qmc::centered_discrepancy_squared;
/// let y = centered_discrepancy_squared(&[0.5_f64], 1).unwrap();
/// assert!((y - 1.0 / 12.0).abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`l2_star_discrepancy_squared`](crate::l2_star_discrepancy_squared): origin-anchored boxes.
/// - [`halton_points`](crate::halton_points): row-major points suitable as input.
pub fn centered_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error> {
    let n = point_count(points, dim)?;
    let count = T::from_u64(n as u64);
    let half = T::from_f64(0.5);
    let t1 = product_from_one(T::from_f64(13.0 / 12.0), dim);
    let c1 = T::from_f64(2.0);
    let (s1, s2) = term_sums(
        points,
        dim,
        |x| {
            let u = (x - half).abs();
            T::ONE + u * half - u * u * half
        },
        |a, b| {
            let d = (a - b).abs();
            T::ONE + (a - half).abs() * half + (b - half).abs() * half - d * half
        },
    );
    Ok((t1 - c1 * s1 / count) + s2 / (count * count))
}
