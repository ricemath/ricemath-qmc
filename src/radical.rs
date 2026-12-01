//! The radical inverse in any base, the van der Corput sequence, and the conversion of a
//! 64-bit fixed-point value to a float.
//!
//! Design points Q2 and Q4 (`PLAN.md`). The radical inverse is computed exactly as a
//! fraction of integers and converted by truncation, so every result is fixed bit for bit.

use crate::error::Error;
use crate::exact::{truncate_ratio, unit_from_fixed};
use crate::float::Float;

/// The radical inverse of `n` in base `base` as an exact fraction `(num, den)`.
///
/// With the base-`b` digits `n = d_0 + d_1 b + ... + d_(k-1) b^(k-1)` (`k` the number of
/// digits; `k = 0` for `n = 0`): `num / den = d_0 / b + d_1 / b^2 + ... + d_(k-1) / b^k`,
/// with `den = b^k` and `num < den` (`(0, 1)` for `n = 0`). `den < base * 2^64 < 2^96`, so
/// both fit in `u128` for every `n` and every base.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"base"` when `base < 2`.
///
/// # Example
///
/// ```
/// use ricemath_qmc::radical::radical_inverse_exact;
/// // 6 = 110 in base 2: 0.011 = 3/8.
/// assert_eq!(radical_inverse_exact(6, 2), Ok((3, 8)));
/// assert_eq!(radical_inverse_exact(0, 3), Ok((0, 1)));
/// ```
pub fn radical_inverse_exact(n: u64, base: u32) -> Result<(u128, u128), Error> {
    if base < 2 {
        return Err(Error::InvalidInput {
            name: "base",
            reason: "must be at least 2",
        });
    }
    Ok(digits_reversed(n, base))
}

/// The exact fraction of the radical inverse; `base >= 2` is checked by the caller.
pub(crate) fn digits_reversed(n: u64, base: u32) -> (u128, u128) {
    let b = u128::from(base);
    let mut m = n;
    let (mut num, mut den) = (0_u128, 1_u128);
    while m > 0 {
        let d = m % u64::from(base);
        m /= u64::from(base);
        num = num * b + u128::from(d);
        den *= b;
    }
    (num, den)
}

/// The radical inverse of `n` in base `base`, truncated to `T` (design point Q2: the
/// largest value of `T` that is not above the exact fraction of [`radical_inverse_exact`]).
/// The result is in `[0, 1)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"base"` when `base < 2`.
///
/// # Example
///
/// ```
/// use ricemath_qmc::radical::radical_inverse;
/// assert_eq!(radical_inverse::<f64>(6, 2), Ok(0.375));
/// assert_eq!(radical_inverse::<f64>(1, 3), Ok(1.0 / 3.0));
/// // 2/3 in f32: round to nearest gives the value above 2/3; truncation the value below.
/// assert!(radical_inverse::<f32>(2, 3).unwrap() < 2.0 / 3.0);
/// ```
pub fn radical_inverse<T: Float>(n: u64, base: u32) -> Result<T, Error> {
    let (num, den) = radical_inverse_exact(n, base)?;
    Ok(truncate_ratio(num, den))
}

/// The van der Corput sequence (the radical inverse in base 2) at index `n`, truncated to
/// `T`: `reverse_bits(n) / 2^64`. The result is in `[0, 1)`; for `n = u64::MAX` it is
/// `1 - 2^-24` (`f32`) or `1 - 2^-53` (`f64`), not 1.
///
/// # Example
///
/// ```
/// use ricemath_qmc::radical::van_der_corput;
/// assert_eq!(van_der_corput::<f64>(1), 0.5);
/// assert_eq!(van_der_corput::<f64>(3), 0.75);
/// assert!(van_der_corput::<f32>(u64::MAX) < 1.0);
/// ```
#[must_use]
pub fn van_der_corput<T: Float>(n: u64) -> T {
    unit_from_fixed(n.reverse_bits())
}

/// The 64-bit fixed-point value `x / 2^64`, truncated to `T`. The result is in `[0, 1)`.
/// This is the conversion of every base-2 point of the crate (Sobol points and the nested
/// scrambling).
///
/// # Example
///
/// ```
/// use ricemath_qmc::radical::unit_from_u64;
/// assert_eq!(unit_from_u64::<f64>(1 << 63), 0.5);
/// assert!(unit_from_u64::<f32>(u64::MAX) < 1.0);
/// ```
#[must_use]
pub fn unit_from_u64<T: Float>(x: u64) -> T {
    unit_from_fixed(x)
}
