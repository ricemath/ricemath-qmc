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
/// prime bases or the Sobol table).
pub const MAX_DIMENSION: usize = 1000;

/// The prime of index `j` (`nth_prime(0) = 2`, `nth_prime(999) = 7919`): the base of
/// Halton coordinate `j`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"j"` when `j >= MAX_DIMENSION`.
///
/// # Example
///
/// ```
/// use ricemath_qmc::halton::nth_prime;
/// assert_eq!(nth_prime(0), Ok(2));
/// assert_eq!(nth_prime(3), Ok(7));
/// ```
pub fn nth_prime(j: usize) -> Result<u32, Error> {
    PRIMES.get(j).copied().ok_or(Error::InvalidInput {
        name: "j",
        reason: "must be below MAX_DIMENSION",
    })
}

/// The Halton point of index `n` in dimension `out.len()`: `out[j]` is the radical inverse
/// of `n` in base `nth_prime(j)`, truncated to `T` (design point Q2). Each coordinate is in
/// `[0, 1)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`];
/// `out` is not changed then.
///
/// # Example
///
/// ```
/// use ricemath_qmc::halton::halton_point;
/// let mut p = [0.0_f64; 2];
/// halton_point(1, &mut p).unwrap();
/// assert_eq!(p, [0.5, 1.0 / 3.0]);
/// ```
pub fn halton_point<T: Float>(n: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    for (o, &base) in out.iter_mut().zip(PRIMES.iter()) {
        let (num, den) = digits_reversed(n, base);
        *o = truncate_ratio(num, den);
    }
    Ok(())
}
