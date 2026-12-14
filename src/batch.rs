//! Many Halton points into one caller slice, and Hammersley points.
//!
//! Coordinates are exact integer fractions truncated to the output type (design points
//! Q2 and Q4 of `PLAN.md`). Both functions validate inputs before changing the output.

use crate::error::{Error, check_out_len};
use crate::exact::truncate_ratio;
use crate::float::Float;
use crate::halton::{MAX_DIMENSION, halton_point};
use crate::primes::PRIMES;
use crate::radical::digits_reversed;

/// Consecutive Halton points written row by row into `out`: row `r`, of length `dim`,
/// is the point of index `start + r`. Coordinate `j` is the radical inverse of that
/// index in the `j`-th prime base, truncated to `T`.
///
/// `dim` must be in `1..=MAX_DIMENSION`, `out.len()` must be a multiple of `dim`,
/// and the last index must fit in `u64`. An empty output is allowed.
///
/// # Usage
///
/// Use this to fill several consecutive Halton points; use [`crate::halton_point`]
/// for a single point. `start` is a zero-based `u64` index and `dim` is the number
/// of coordinates per row (`1..=1000`). `out` is row-major with length divisible
/// by `dim`; an empty slice is allowed. The last index must fit in `u64`.
/// Coordinates are dimensionless in `[0, 1)`. Do not pass a point count as `dim`;
/// index zero includes the origin.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"dim"` outside `1..=1000`, `"out"` when its
/// length is not a multiple of `dim`, or `"start"` when the last index would
/// exceed `u64::MAX`, checked in that order. A failed check leaves `out` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::halton_points;
/// let mut points = [0.0_f64; 3];
/// halton_points(0, 1, &mut points).unwrap();
/// assert_eq!(points, [0.0, 0.5, 0.25]);
/// ```
///
/// # See also
///
/// - [`crate::halton_point`]: one point.
/// - [`crate::hammersley_point`]: a fixed-size set.
///
/// Both float types are accepted; `f32` keeps fewer bits of each coordinate than `f64`.
pub fn halton_points<T: Float>(start: u64, dim: usize, out: &mut [T]) -> Result<(), Error> {
    if dim == 0 || dim > MAX_DIMENSION {
        return Err(Error::InvalidInput {
            name: "dim",
            reason: "must be 1 to the maximum dimension",
        });
    }
    if out.len() % dim != 0 {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "the length must be a multiple of dim",
        });
    }
    let rows = out.len() / dim;
    if rows > 0 {
        let offset = u64::try_from(rows - 1).map_err(|_| Error::InvalidInput {
            name: "start",
            reason: "the last index must fit in u64",
        })?;
        start.checked_add(offset).ok_or(Error::InvalidInput {
            name: "start",
            reason: "the last index must fit in u64",
        })?;
    }
    for (r, row) in out.chunks_mut(dim).enumerate() {
        // The last-index check proves that every row index fits in u64.
        halton_point(start + r as u64, row)?;
    }
    Ok(())
}

/// Point `i` of a Hammersley set of `n_points` points: `(i / n_points, phi_2(i),
/// phi_3(i), ...)`, where `phi_b` is the radical inverse in base `b`. Each exact
/// fraction is truncated to `T`, giving coordinates in `[0, 1)`.
///
/// The dimension `out.len()` must be in `1..=MAX_DIMENSION`, `n_points` must be
/// positive, and `i < n_points`. In dimension one, only `i / n_points` is written.
///
/// # Usage
///
/// Use this for a fixed-size set; use [`crate::halton_point`] for a sequence
/// whose length need not be chosen in advance. `n_points` is a positive `u64`
/// point count, `i` is a zero-based index below it, and `out.len()` is the
/// dimension (`1..=1000`). Coordinates are dimensionless in `[0, 1)`.
/// Changing `n_points` changes the first coordinate. In dimension one the
/// output is only `i / n_points`, not a radical inverse.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"out"` when its length is outside `1..=1000`,
/// `"n_points"` when zero, or `"i"` when `i >= n_points`, checked in that order.
/// A failed check leaves `out` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::hammersley_point;
/// let mut point = [0.0_f32; 2];
/// hammersley_point(1, 4, &mut point).unwrap();
/// assert_eq!(point, [0.25, 0.5]);
/// ```
///
/// # See also
///
/// - [`crate::halton_point`]: a sequence independent of a chosen set size.
/// - [`crate::halton_points`]: several consecutive Halton points.
///
/// Both float types are accepted; `f32` keeps fewer bits of each coordinate than `f64`.
pub fn hammersley_point<T: Float>(i: u64, n_points: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    if n_points == 0 {
        return Err(Error::InvalidInput {
            name: "n_points",
            reason: "must be positive",
        });
    }
    if i >= n_points {
        return Err(Error::InvalidInput {
            name: "i",
            reason: "must be below n_points",
        });
    }
    let (first, tail) = out.split_first_mut().ok_or(Error::InvalidInput {
        name: "out",
        reason: "must be 1 to the maximum dimension",
    })?;
    *first = truncate_ratio(u128::from(i), u128::from(n_points));
    for (o, &base) in tail.iter_mut().zip(PRIMES.iter()) {
        let (num, den) = digits_reversed(i, base);
        *o = truncate_ratio(num, den);
    }
    Ok(())
}

mod kernel;

/// A batch slice has the wrong number of lanes. No output is written.
/// The accepted length range is exactly the number of input point sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice length differs from the number of input point sets.
    LengthMismatch {
        /// The slice name: `"dims"` or `"out"`.
        name: &'static str,
        /// The number of input point sets.
        expected: usize,
        /// The supplied slice length.
        got: usize,
    },
}

impl core::fmt::Display for BatchError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::LengthMismatch {
                name,
                expected,
                got,
            } => write!(f, "length of {name} is {got}, it must be {expected}"),
        }
    }
}
impl core::error::Error for BatchError {}

/// The active batch kernel: `"scalar"`. Its result has no numeric range.
///
/// # Usage
/// Use this to report which kernel runs the batch functions.
/// # Examples
/// ```
/// assert_eq!(ricemath_qmc::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`l2_star_discrepancy_squared_batch`].
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Apply [`crate::l2_star_discrepancy_squared`] to independent point sets.
///
/// # Usage
/// `points[i]` is a row-major point set with dimension `dims[i]`.
/// All three slices must have the same length. Empty batches are valid.
/// Each output keeps the scalar bits and range rules for both float types, `f32` and `f64`.
/// Lanes run in stack chunks of at most 64, without allocation.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] for `dims`, then `out`, before
/// writing any output. A scalar error is stored in its lane; other lanes run.
/// # Examples
/// ```
/// use ricemath_qmc::{l2_star_discrepancy_squared, l2_star_discrepancy_squared_batch};
/// let points = [0.5_f64];
/// let mut out = [Ok(0.0)];
/// l2_star_discrepancy_squared_batch(&[&points], &[1], &mut out).unwrap();
/// assert_eq!(out[0], l2_star_discrepancy_squared(&points, 1));
/// ```
/// # See also
/// [`crate::l2_star_discrepancy_squared`], [`batch_kernel`].
pub fn l2_star_discrepancy_squared_batch<T: Float>(
    points: &[&[T]],
    dims: &[usize],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(points, dims, out, crate::l2_star_discrepancy_squared)
}

/// Apply [`crate::centered_discrepancy_squared`] to independent point sets.
///
/// # Usage
/// `points[i]` is a row-major point set with dimension `dims[i]`.
/// All three slices must have the same length. Empty batches are valid.
/// Each output keeps the scalar bits and range rules for both float types, `f32` and `f64`.
/// Lanes run in stack chunks of at most 64, without allocation.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] for `dims`, then `out`, before
/// writing any output. A scalar error is stored in its lane; other lanes run.
/// # Examples
/// ```
/// use ricemath_qmc::{centered_discrepancy_squared, centered_discrepancy_squared_batch};
/// let points = [0.5_f64];
/// let mut out = [Ok(0.0)];
/// centered_discrepancy_squared_batch(&[&points], &[1], &mut out).unwrap();
/// assert_eq!(out[0], centered_discrepancy_squared(&points, 1));
/// ```
/// # See also
/// [`crate::centered_discrepancy_squared`], [`batch_kernel`].
pub fn centered_discrepancy_squared_batch<T: Float>(
    points: &[&[T]],
    dims: &[usize],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(points, dims, out, crate::centered_discrepancy_squared)
}

/// Apply [`crate::wrap_around_discrepancy_squared`] to independent point sets.
///
/// # Usage
/// `points[i]` is a row-major point set with dimension `dims[i]`.
/// All three slices must have the same length. Empty batches are valid.
/// Each output keeps the scalar bits and range rules for both float types, `f32` and `f64`.
/// Lanes run in stack chunks of at most 64, without allocation.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] for `dims`, then `out`, before
/// writing any output. A scalar error is stored in its lane; other lanes run.
/// # Examples
/// ```
/// use ricemath_qmc::{wrap_around_discrepancy_squared, wrap_around_discrepancy_squared_batch};
/// let points = [0.5_f64];
/// let mut out = [Ok(0.0)];
/// wrap_around_discrepancy_squared_batch(&[&points], &[1], &mut out).unwrap();
/// assert_eq!(out[0], wrap_around_discrepancy_squared(&points, 1));
/// ```
/// # See also
/// [`crate::wrap_around_discrepancy_squared`], [`batch_kernel`].
pub fn wrap_around_discrepancy_squared_batch<T: Float>(
    points: &[&[T]],
    dims: &[usize],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(points, dims, out, crate::wrap_around_discrepancy_squared)
}

/// Apply [`crate::mixture_discrepancy_squared`] to independent point sets.
///
/// # Usage
/// `points[i]` is a row-major point set with dimension `dims[i]`.
/// All three slices must have the same length. Empty batches are valid.
/// Each output keeps the scalar bits and range rules for both float types, `f32` and `f64`.
/// Lanes run in stack chunks of at most 64, without allocation.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] for `dims`, then `out`, before
/// writing any output. A scalar error is stored in its lane; other lanes run.
/// # Examples
/// ```
/// use ricemath_qmc::{mixture_discrepancy_squared, mixture_discrepancy_squared_batch};
/// let points = [0.5_f64];
/// let mut out = [Ok(0.0)];
/// mixture_discrepancy_squared_batch(&[&points], &[1], &mut out).unwrap();
/// assert_eq!(out[0], mixture_discrepancy_squared(&points, 1));
/// ```
/// # See also
/// [`crate::mixture_discrepancy_squared`], [`batch_kernel`].
pub fn mixture_discrepancy_squared_batch<T: Float>(
    points: &[&[T]],
    dims: &[usize],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(points, dims, out, crate::mixture_discrepancy_squared)
}
