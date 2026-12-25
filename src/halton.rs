//! Halton points: coordinate `j` is the radical inverse of the index in the `j`-th prime.
//!
//! Design point Q4 (`PLAN.md`). The bases are the first [`MAX_DIMENSION`] primes (2 to
//! 7919, table `src/generated/primes.rs`, made by the generator). Point 0 is the origin; no
//! point is left out (the caller chooses the first index).

use crate::error::{Error, check_out_len};
use crate::exact::truncate_ratio;
use crate::float::Float;
use crate::primes::PRIMES;
use crate::radical::digits_reversed;

/// The largest dimension of a Halton point (and of the other point functions that use the
/// prime bases or the Sobol table). Valid dimensions are in the range `1..=1000`.
pub const MAX_DIMENSION: usize = 1000;

/// Tells you which prime number is at a given place in the list of primes. Use it to see which base
/// a Halton number uses.
///
/// The prime of index `j` (`nth_prime(0) = 2`, `nth_prime(999) = 7919`): the base of
/// Halton coordinate `j`. The result is a prime in the range `2..=7919`.
///
/// # Usage
///
/// Use this to obtain the base of a Halton coordinate; use [`crate::halton_point`]
/// to generate the coordinates themselves. `j` is a zero-based coordinate index
/// in `0..1000`, not a prime value or a one-based index. The result is an
/// integer base; index zero gives 2.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"j"` when `j >= MAX_DIMENSION`.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::nth_prime;
/// assert_eq!(nth_prime(0), Ok(2));
/// assert_eq!(nth_prime(3), Ok(7));
/// ```
///
/// # How it fits
///
/// [`halton_point`] uses `nth_prime(j)` as the base of coordinate `j`.
/// [`scrambled_radical_inverse`](crate::scrambled_radical_inverse) accepts only these primes as its
/// base. For background, see [prime number](https://en.wikipedia.org/wiki/Prime_number).
///
/// # See also
///
/// - [`crate::halton_point`]: coordinates using these bases.
/// - [`crate::radical_inverse`]: one coordinate with a caller-chosen base.
///
/// # References
///
/// - Method: `docs/methods/halton.md#nth_prime`.
pub fn nth_prime(j: usize) -> Result<u32, Error> {
    PRIMES.get(j).copied().ok_or(Error::InvalidInput {
        name: "j",
        reason: "must be below MAX_DIMENSION",
    })
}

/// Fills one point of a Halton sequence. Use it when you need the next point in a space with many
/// settings.
///
/// The Halton point of index `n` in dimension `out.len()`: `out[j]` is the radical inverse
/// of `n` in base `nth_prime(j)`, truncated to `T` (design point Q2). Each coordinate is in
/// `[0, 1)`.
///
/// # Usage
///
/// Use this for one deterministic Halton point; use [`crate::halton_points`]
/// for consecutive points or [`crate::scrambled_halton_point`] for scrambling.
/// `n` is any zero-based `u64` point index; `out.len()` is the dimension
/// (`1..=1000`). Coordinates are dimensionless in `[0, 1)` for `f32` and `f64`.
/// Index zero is the origin. Coordinates truncate exact fractions rather than
/// round to nearest, so a rounded division need not have the same bits.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`];
/// `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::halton_point;
/// let mut p = [0.0_f64; 2];
/// halton_point(1, &mut p).unwrap();
/// assert_eq!(p, [0.5, 1.0 / 3.0]);
/// ```
///
/// # How it fits
///
/// Use [`halton_points`](crate::halton_points) for a block,
/// [`scrambled_halton_point`](crate::scrambled_halton_point) for scrambled copies and
/// [`hammersley_point`](crate::hammersley_point) when the count is fixed. [`nth_prime`] gives the
/// base of each coordinate. For background, see [Halton
/// sequence](https://en.wikipedia.org/wiki/Halton_sequence).
///
/// # See also
///
/// - [`crate::halton_points`]: batch output.
/// - [`crate::scrambled_halton_point`]: affine digit scrambling.
/// - [`crate::hammersley_point`]: a fixed-size set.
///
/// # References
///
/// - Method: `docs/methods/halton.md#halton_point`.
/// - `halton1960` (see-also), locator missing, read: none.
pub fn halton_point<T: Float>(n: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    for (o, &base) in out.iter_mut().zip(PRIMES.iter()) {
        let (num, den) = digits_reversed(n, base);
        *o = truncate_ratio(num, den);
    }
    Ok(())
}
