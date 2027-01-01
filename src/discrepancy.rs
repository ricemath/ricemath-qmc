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

/// Square of the product-weighted L2-star discrepancy of row-major points.
///
/// Computes `(prod(1+g/3) - (2/n)*s1) + s2/(n*n)`, with
/// `f(x,g)=1+g*(1-x*x)/2` and `h(a,b,g)=1+g*(1-max(a,b))`. All arithmetic uses `T`.
/// `s1` sums coordinate products; `s2` sums products over ordered pairs, all in index order.
/// # Usage
/// Pass row-major points in `[0,1]` and finite nonnegative coordinate weights.
/// Zero weights omit coordinates. Work is `n*n*dim`, without allocation or size limit;
/// roundoff can give negative squares, and large finite weights can overflow.
/// # Errors
/// Checks points as [`l2_star_discrepancy_squared`], then weight length `dim`
/// ([`Error::LengthMismatch`]), then finite nonnegative values ([`Error::InvalidInput`]).
/// Both weight errors are named `"weights"`.
/// # Examples
/// ```
/// use ricemath_qmc::discrepancy::weighted_l2_star_discrepancy_squared;
/// let d = weighted_l2_star_discrepancy_squared(&[0.5_f64], 1, &[2.0]).unwrap();
/// assert!((d - 1.0/6.0).abs() < 8.0*f64::EPSILON);
/// ```
/// # See also
/// [`weighted_centered_discrepancy_squared`], [`l2_star_discrepancy_squared`].
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`. Each coordinate must be in the range `[0, 1]`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy.md#weighted_l2_star_discrepancy_squared`.
/// - `hickernell1998` (formula), locator missing, read: none.
/// - Gap: formula is published in a work that nobody read; no full derivation written.
pub fn weighted_l2_star_discrepancy_squared<T: Float>(
    points: &[T],
    dim: usize,
    weights: &[T],
) -> Result<T, Error> {
    weighted_discrepancy(points, dim, weights, false)
}
/// Square of the product-weighted centered L2 discrepancy of row-major points.
///
/// Uses [`weighted_l2_star_discrepancy_squared`]'s order with `prod(1+g/12)`, `u=|x-1/2|`,
/// `f(x,g)=1+g*(u/2-u*u/2)` and
/// `h(a,b,g)=1+g*(|a-1/2|/2+|b-1/2|/2-|a-b|/2)`.
/// # Usage
/// Inputs, cost and roundoff follow [`weighted_l2_star_discrepancy_squared`].
/// Unit weights recover [`centered_discrepancy_squared`] within roundoff.
/// # Errors
/// Checks and error precedence follow [`weighted_l2_star_discrepancy_squared`].
/// # Examples
/// ```
/// use ricemath_qmc::discrepancy::weighted_centered_discrepancy_squared;
/// let d = weighted_centered_discrepancy_squared(&[0.5_f32], 1, &[0.0]).unwrap();
/// assert_eq!(d, 0.0);
/// ```
/// # See also
/// [`weighted_l2_star_discrepancy_squared`], [`centered_discrepancy_squared`].
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`. Each coordinate must be in the range `[0, 1]`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy.md#weighted_centered_discrepancy_squared`.
/// - `hickernell1998` (formula), locator missing, read: none.
/// - Gap: formula is published in a work that nobody read; no full derivation written.
pub fn weighted_centered_discrepancy_squared<T: Float>(
    points: &[T],
    dim: usize,
    weights: &[T],
) -> Result<T, Error> {
    weighted_discrepancy(points, dim, weights, true)
}
fn weighted_discrepancy<T: Float>(
    points: &[T],
    dim: usize,
    weights: &[T],
    centered: bool,
) -> Result<T, Error> {
    let n = T::from_u64(point_count(points, dim)? as u64);
    if weights.len() != dim {
        return Err(Error::LengthMismatch {
            name: "weights",
            expected: dim,
            got: weights.len(),
        });
    }
    if weights.iter().any(|&g| !g.is_finite() || g < T::ZERO) {
        return Err(Error::InvalidInput {
            name: "weights",
            reason: "must be finite and nonnegative",
        });
    }
    let two = T::from_f64(2.0);
    let mut t1 = T::ONE;
    for &g in weights {
        t1 = t1 * (T::ONE + g / T::from_f64(if centered { 12.0 } else { 3.0 }));
    }
    let mut s1 = T::ZERO;
    for point in points.chunks(dim) {
        let mut prod = T::ONE;
        for (&x, &g) in point.iter().zip(weights) {
            let u = (x - T::HALF).abs();
            let f = if centered {
                u / two - u * u / two
            } else {
                (T::ONE - x * x) / two
            };
            prod = prod * (T::ONE + g * f);
        }
        s1 = s1 + prod;
    }
    let mut s2 = T::ZERO;
    for left in points.chunks(dim) {
        for right in points.chunks(dim) {
            let mut prod = T::ONE;
            for ((&a, &b), &g) in left.iter().zip(right).zip(weights) {
                let h = if centered {
                    (a - T::HALF).abs() / two + (b - T::HALF).abs() / two - (a - b).abs() / two
                } else {
                    T::ONE - if a >= b { a } else { b }
                };
                prod = prod * (T::ONE + g * h);
            }
            s2 = s2 + prod;
        }
    }
    let value = (t1 - (two / n) * s1) + s2 / (n * n);
    if !value.is_finite() {
        return Err(Error::InvalidInput {
            name: "weights",
            reason: "the result overflows",
        });
    }
    Ok(value)
}
/// The square of the symmetric L2 discrepancy of row-major points in `[0, 1]`.
///
/// With `f(x) = 1 + 2*x - 2*x*x` and `g(a,b) = 1 - |a-b|`, computes
/// `((4/3)^dim - (2/n)*s1) + (2^dim/(n*n))*s2`, where `s1` sums the
/// coordinate products of `f` and `s2` sums those of `g` over all ordered pairs.
/// Powers start at one and use repeated multiplication. All operations use `T`;
/// constants are converted from `f64`. Points and coordinates are visited in order.
///
/// # Usage
///
/// Pass contiguous points with `dim` coordinates each. Both endpoints are valid.
/// The result is a square and can be slightly negative from roundoff.
/// Work is `n * n * dim`, with no point-count limit and no allocation.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"points"` if the computed result
/// is nonfinite. Products can overflow in high dimension even with valid coordinates.
///
/// Returns [`Error::InvalidInput`] named `"dim"` for zero dimension, then
/// `"points"` for a length that is not a positive multiple of `dim`, then
/// `"points"` for NaN or a coordinate outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::discrepancy::symmetric_discrepancy_squared;
/// let d = symmetric_discrepancy_squared(&[0.5_f64], 1).unwrap();
/// assert!((d - 1.0 / 3.0).abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`unanchored_discrepancy_squared`]: unanchored L2 boxes.
/// - [`l2_star_discrepancy_squared`]: origin-anchored L2 boxes.
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy.md#symmetric_discrepancy_squared`.
/// - `hickernell1998` (formula), locator missing, read: none.
/// - Gap: formula is published in a work that nobody read; no full derivation written.
pub fn symmetric_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error> {
    let count = T::from_u64(point_count(points, dim)? as u64);
    let two = T::from_f64(2.0);
    let t1 = product_from_one(T::from_f64(4.0 / 3.0), dim);
    let c2 = product_from_one(two, dim);
    let (s1, s2) = term_sums(
        points,
        dim,
        |x| T::ONE + two * x - two * x * x,
        |a, b| T::ONE - (a - b).abs(),
    );
    finite_discrepancy((t1 - (two / count) * s1) + (c2 / (count * count)) * s2)
}

/// The square of the unanchored L2 discrepancy of row-major points in `[0, 1]`.
///
/// With `f(x) = x*(1-x)/2` and `g(a,b) = min(a,b) - a*b`, computes
/// `((1/12)^dim - (2/n)*s1) + s2/(n*n)`. The sums, repeated powers and
/// traversal order follow [`symmetric_discrepancy_squared`], with arithmetic in `T`.
///
/// # Usage
///
/// Pass contiguous points with `dim` coordinates each. Both endpoints are valid.
/// This measures unanchored L2 boxes. The square can be slightly negative from
/// roundoff. Work is `n * n * dim`, with no point-count limit or allocation.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"points"` if the computed result
/// is nonfinite. Products can overflow in high dimension even with valid coordinates.
///
/// Returns [`Error::InvalidInput`] named `"dim"` for zero dimension, then
/// `"points"` for a length that is not a positive multiple of `dim`, then
/// `"points"` for NaN or a coordinate outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::discrepancy::unanchored_discrepancy_squared;
/// let d = unanchored_discrepancy_squared(&[0.5_f64], 1).unwrap();
/// assert!((d - 1.0 / 12.0).abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`symmetric_discrepancy_squared`]: symmetric L2 boxes.
/// - [`l2_star_discrepancy_squared`]: origin-anchored L2 boxes.
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy.md#unanchored_discrepancy_squared`.
/// - `hickernell1998` (formula), locator missing, read: none.
/// - Gap: formula is published in a work that nobody read; no full derivation written.
pub fn unanchored_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error> {
    let count = T::from_u64(point_count(points, dim)? as u64);
    let two = T::from_f64(2.0);
    let t1 = product_from_one(T::from_f64(1.0 / 12.0), dim);
    let (s1, s2) = term_sums(
        points,
        dim,
        |x| x * (T::ONE - x) / two,
        |a, b| (if a <= b { a } else { b }) - a * b,
    );
    finite_discrepancy((t1 - (two / count) * s1) + s2 / (count * count))
}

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

/// Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of
/// points. A smaller number is better.
///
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
/// Returns [`Error::InvalidInput`] named `"points"` if the computed result
/// is nonfinite. Products can overflow in high dimension even with valid coordinates.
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
/// # How it fits
///
/// Compare it with [`centered_discrepancy_squared`]. The input can come from
/// [`halton_points`](crate::halton_points).
/// [`l2_star_discrepancy_squared_batch`](crate::l2_star_discrepancy_squared_batch) runs many sets
/// at once. For background, see
/// [discrepancy](https://en.wikipedia.org/wiki/Equidistributed_sequence#Discrepancy).
///
/// # See also
///
/// - [`crate::centered_discrepancy_squared`]: centered rather than origin-anchored boxes.
/// - [`crate::halton_points`]: row-major points suitable as input.
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy.md#l2_star_discrepancy_squared`.
/// - Gap: formula is published in a work that nobody read; no full derivation written.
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
    finite_discrepancy((t1 - c1 * s1 / count) + s2 / (count * count))
}

/// Tells you how uneven a set of points is, with the centered measure. Use it when the corners of
/// the unit cube must not count more than the middle.
///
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
/// Returns [`Error::InvalidInput`] named `"points"` if the computed result
/// is nonfinite. Products can overflow in high dimension even with valid coordinates.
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
/// # How it fits
///
/// Compare it with [`l2_star_discrepancy_squared`].
/// [`centered_discrepancy_squared_batch`](crate::centered_discrepancy_squared_batch) runs many sets
/// at once. For background, see
/// [discrepancy](https://en.wikipedia.org/wiki/Equidistributed_sequence#Discrepancy).
///
/// # See also
///
/// - [`crate::l2_star_discrepancy_squared`]: origin-anchored boxes.
/// - [`crate::halton_points`]: row-major points suitable as input.
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy.md#centered_discrepancy_squared`.
/// - `hickernell1998` (formula), locator missing, read: none.
/// - Gap: formula is published in a work that nobody read; no full derivation written.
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
    finite_discrepancy((t1 - c1 * s1 / count) + s2 / (count * count))
}

/// The star discrepancy of a nonempty one-dimensional point set in `[0, 1]`.
///
/// Copies and sorts the points in the first `n` work slots. For sorted `x_i`,
/// with `i` starting at one, computes `1/(2n) + max_i |x_i - (2i-1)/(2n)|`.
/// Uses no allocation; sorting costs O(n log n).
///
/// # Usage
///
/// Pass the points and a work slice of at least `n` slots. Use it to check
/// a one-dimensional sequence against the uniform distribution.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"points"` for empty input, NaN or
/// coordinates outside `[0, 1]`, then [`Error::LengthMismatch`] named `"work"`
/// if fewer than `n` slots are supplied. Errors leave the work slice unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::discrepancy::star_discrepancy_1d;
/// let d = star_discrepancy_1d(&[0.25_f64, 0.75], &mut [0.0; 2]).unwrap();
/// assert_eq!(d, 0.25);
/// ```
///
/// # See also
///
/// - [`crate::discrepancy::star_discrepancy_2d`]: the two-dimensional star discrepancy.
/// - [`crate::l2_star_discrepancy_squared`]: the L2 measure for any dimension.
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy.md#star_discrepancy_1d`.
/// - Gap: no source read and no derivation written.
pub fn star_discrepancy_1d<T: Float>(points: &[T], work: &mut [T]) -> Result<T, Error> {
    let n = point_count(points, 1)?;
    let work = star_work(work, points.len())?;
    work.copy_from_slice(points);
    sort_coordinates(work);
    let count = T::from_u64(n as u64);
    let twice = count + count;
    let mut largest = T::ZERO;
    for (i, &x) in work.iter().enumerate() {
        let rank = T::from_u64(i as u64) + T::ONE;
        let gap = x - (rank + rank - T::ONE) / twice;
        let gap = if gap < T::ZERO { T::ZERO - gap } else { gap };
        if gap > largest {
            largest = gap;
        }
    }
    Ok(T::ONE / twice + largest)
}

/// The star discrepancy of interleaved two-dimensional points `(x, y)`.
///
/// Over every `a` in the x-coordinate grid plus `{1}` and every `b` in the
/// y-coordinate grid plus `{1}`, returns the maximum of
/// `closed(a,b)/n - a*b` and `a*b - open(a,b)/n`. Closed counts both coordinates
/// with `<=`; open uses `<`. For each x boundary, the first `2n` work slots
/// hold sorted y coordinates for the open and closed x strips. Each distinct
/// x boundary extends the strips by sorted insertion; sorted ranks count their
/// y prefixes. Work is O(n^2), with no allocation.
///
/// # Usage
///
/// Pass interleaved `(x, y)` points and a work slice of at least `2n` slots.
/// Use it for small point sets; the cost is O(n^2).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"points"` for empty or odd-length
/// input, NaN or coordinates outside `[0, 1]`, then [`Error::LengthMismatch`]
/// named `"work"` for fewer than `2n` slots. Errors leave work unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::discrepancy::star_discrepancy_2d;
/// let d = star_discrepancy_2d(&[0.5_f64, 0.5], &mut [0.0; 2]).unwrap();
/// assert_eq!(d, 0.75);
/// ```
///
/// # See also
///
/// - [`crate::discrepancy::star_discrepancy_1d`]: the one-dimensional star discrepancy.
/// - [`crate::l2_star_discrepancy_squared`]: the L2 measure for any dimension.
///
/// Both float types are accepted; all arithmetic is in `T`, so `f32` gives fewer correct
/// digits than `f64`.
///
/// # References
///
/// - Method: `docs/methods/discrepancy.md#star_discrepancy_2d`.
/// - Gap: no source read and no derivation written.
pub fn star_discrepancy_2d<T: Float>(points: &[T], work: &mut [T]) -> Result<T, Error> {
    let n = point_count(points, 2)?;
    let work = star_work(work, points.len())?;
    let (open_ys, closed_ys) = work.split_at_mut(n);
    let count = T::from_u64(n as u64);
    let mut largest = T::ZERO;
    // Sweep distinct x boundaries in increasing order. Each y is inserted once;
    // the previous closed strip becomes the next open strip, including all ties.
    let mut a = points
        .iter()
        .step_by(2)
        .copied()
        .fold(T::ONE, |a, x| if x < a { x } else { a });
    let (mut open_len, mut closed_len) = (0, 0);
    loop {
        let mut next = T::ONE;
        for p in points.chunks_exact(2) {
            if let [x, y] = p {
                if *x == a {
                    // Validation guarantees at most n insertions in n slots.
                    let (sorted, rest) = closed_ys.split_at_mut(closed_len);
                    let rank = sorted.partition_point(|v| *v <= *y);
                    if let Some(slot) = rest.first_mut() {
                        *slot = *y;
                    }
                    closed_len += 1;
                    if let Some(prefix) = closed_ys.get_mut(..closed_len) {
                        if let Some(tail) = prefix.get_mut(rank..) {
                            tail.rotate_right(1);
                        }
                    }
                } else if *x > a && *x < next {
                    next = *x;
                }
            }
        }
        let (open_strip, _) = open_ys.split_at(open_len);
        let (closed_strip, _) = closed_ys.split_at(closed_len);
        // Between successive strip coordinates the count is constant. The closed
        // gap is largest at the left endpoint; the open gap at the right endpoint.
        // Thus only strip coordinates and 1 can maximize either gap on the full grid.
        let mut closed = closed_strip.iter().enumerate().peekable();
        while let Some((i, &b)) = closed.next() {
            if closed.peek().is_some_and(|(_, next)| **next == b) {
                continue;
            }
            let volume = a * b;
            let gap = T::from_u64((i + 1) as u64) / count - volume;
            if gap > largest {
                largest = gap;
            }
        }
        let mut previous = None;
        for (i, &b) in open_strip.iter().enumerate() {
            if previous == Some(b) {
                continue;
            }
            previous = Some(b);
            let volume = a * b;
            let gap = volume - T::from_u64(i as u64) / count;
            if gap > largest {
                largest = gap;
            }
        }
        let open = open_strip.partition_point(|y| *y < T::ONE) as u64;
        let volume = a * T::ONE;
        for gap in [
            T::from_u64(closed_len as u64) / count - volume,
            volume - T::from_u64(open) / count,
        ] {
            if gap > largest {
                largest = gap;
            }
        }
        if a == T::ONE {
            break;
        }
        open_ys.copy_from_slice(closed_ys);
        open_len = closed_len;
        a = next;
    }
    Ok(largest)
}

fn star_work<T>(work: &mut [T], expected: usize) -> Result<&mut [T], Error> {
    let got = work.len();
    work.get_mut(..expected).ok_or(Error::LengthMismatch {
        name: "work",
        expected,
        got,
    })
}

fn sort_coordinates<T: Float>(values: &mut [T]) {
    // Validation excludes NaNs, so these comparisons form a total order.
    values.sort_unstable_by(|a, b| {
        if a < b {
            core::cmp::Ordering::Less
        } else if a > b {
            core::cmp::Ordering::Greater
        } else {
            core::cmp::Ordering::Equal
        }
    });
}

#[rustfmt::skip]
#[path = "generated/discrepancy.rs"]
mod forms;
pub use forms::*;

/// Reject nonfinite kernel results after preserving the specified arithmetic order.
pub(crate) fn finite_discrepancy<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::InvalidInput {
            name: "points",
            reason: "the discrepancy calculation overflows",
        })
    }
}
