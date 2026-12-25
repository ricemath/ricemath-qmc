//! The radical inverse in any base, the van der Corput sequence, and the conversion of a
//! 64-bit fixed-point value to a float.
//!
//! Design points Q2 and Q4 (`PLAN.md`). The radical inverse is computed exactly as a
//! fraction of integers and converted by truncation, so every result is fixed bit for bit.

use crate::error::Error;
use crate::exact::{truncate_ratio, unit_from_fixed};
use crate::float::Float;

/// Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when
/// a rounding error is not allowed.
///
/// The radical inverse of `n` in base `base` as an exact fraction `(num, den)`.
///
/// With the base-`b` digits `n = d_0 + d_1 b + ... + d_(k-1) b^(k-1)` (`k` the number of
/// digits; `k = 0` for `n = 0`): `num / den = d_0 / b + d_1 / b^2 + ... + d_(k-1) / b^k`,
/// with `den = b^k` and `num < den` (`(0, 1)` for `n = 0`). `den < base * 2^64 < 2^96`, so
/// both fit in `u128` for every `n` and every base.
///
/// # Usage
///
/// Use when the integer numerator and denominator must be retained without float loss;
/// use [`radical_inverse`] when a floating coordinate is sufficient.
/// `n` is any zero-based `u64` index; the integer base is from 2 through `u32::MAX`.
/// The pair represents a unitless fraction in `[0, 1)` and need not be reduced.
/// Index zero returns `(0, 1)`; bases 0 and 1 are invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"base"` when `base < 2`.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::radical_inverse_exact;
/// // 6 = 110 in base 2: 0.011 = 3/8.
/// assert_eq!(radical_inverse_exact(6, 2).unwrap(), (3, 8));
/// assert_eq!(radical_inverse_exact(0, 3).unwrap(), (0, 1));
/// ```
///
/// # How it fits
///
/// Use [`radical_inverse`] when a float is enough. [`van_der_corput`] is the float form for base 2.
/// For background, see [rational number](https://en.wikipedia.org/wiki/Rational_number).
///
/// # See also
///
/// - [`radical_inverse`]: truncated float result.
/// - [`van_der_corput`]: base-2 float sequence.
///
/// # References
///
/// - Method: `docs/methods/radical.md#radical_inverse_exact`.
/// - `halton1960` (see-also), locator missing, read: none.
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

/// Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one
/// number of a quasi-random sequence in one base.
///
/// The radical inverse of `n` in base `base`, truncated to `T` (design point Q2: the
/// largest value of `T` that is not above the exact fraction of [`radical_inverse_exact`]).
/// The result is in `[0, 1)`.
///
/// # Usage
///
/// Use for one unitless coordinate in `[0, 1)` in a chosen integer base; use
/// [`van_der_corput`] for base 2 or [`radical_inverse_exact`] to retain the exact fraction.
/// `n` is any zero-based `u64` index; `base` is from 2 through `u32::MAX`.
/// Choose `f64` to retain more precision than `f32`; both truncate at or below the exact fraction.
/// Do not assume round-to-nearest division gives the same bits; index zero gives zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"base"` when `base < 2`.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::radical_inverse;
/// assert_eq!(radical_inverse::<f64>(6, 2).unwrap(), 0.375);
/// assert_eq!(radical_inverse::<f64>(1, 3).unwrap(), 1.0 / 3.0);
/// // 2/3 in f32: round to nearest gives the value above 2/3; truncation the value below.
/// assert!(radical_inverse::<f32>(2, 3).unwrap() < 2.0 / 3.0);
/// ```
///
/// # How it fits
///
/// Use [`van_der_corput`] for base 2 and [`radical_inverse_exact`] for the exact fraction.
/// [`halton_point`](crate::halton_point) applies this rule once per dimension, each with its own
/// prime base. For background, see [van der Corput
/// sequence](https://en.wikipedia.org/wiki/Van_der_Corput_sequence).
///
/// # See also
///
/// - [`radical_inverse_exact`]: integer fraction.
/// - [`van_der_corput`]: base 2 without errors.
/// - [`scrambled_radical_inverse`](crate::scrambled_radical_inverse): affine digit scrambling.
///
/// # References
///
/// - Method: `docs/methods/radical.md#radical_inverse`.
/// - `halton1960` (see-also), locator missing, read: none.
pub fn radical_inverse<T: Float>(n: u64, base: u32) -> Result<T, Error> {
    let (num, den) = radical_inverse_exact(n, base)?;
    Ok(truncate_ratio(num, den))
}

/// Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to
/// place sample points on a line from 0 to 1.
///
/// The van der Corput sequence (the radical inverse in base 2) at index `n`, truncated to
/// `T`: `reverse_bits(n) / 2^64`. The result is in `[0, 1)`; for `n = u64::MAX` it is
/// `1 - 2^-24` (`f32`) or `1 - 2^-53` (`f64`), not 1.
///
/// # Usage
///
/// Use for a one-dimensional base-2 sequence; use [`radical_inverse`] for other bases
/// or [`unit_from_u64`] to convert an already computed fixed-point coordinate.
/// `n` is any zero-based `u64` sequence index, not a fixed-point numerator.
/// The unitless result is in `[0, 1)`; index zero gives zero.
/// Choose `f64` for more precision: at `u64::MAX`, `f32` truncates to `1 - 2^-24`
/// and `f64` to `1 - 2^-53`. Neither returns 1.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::van_der_corput;
/// assert_eq!(van_der_corput::<f64>(1), 0.5);
/// assert_eq!(van_der_corput::<f64>(3), 0.75);
/// assert!(van_der_corput::<f32>(u64::MAX) < 1.0);
/// ```
///
/// # How it fits
///
/// Use [`radical_inverse`] for other bases and [`owen_van_der_corput`](crate::owen_van_der_corput)
/// for the scrambled form. [`halton_point`](crate::halton_point) uses base 2 for its first number.
/// For background, see [van der Corput
/// sequence](https://en.wikipedia.org/wiki/Van_der_Corput_sequence).
///
/// # See also
///
/// - [`radical_inverse`]: other integer bases.
/// - [`unit_from_u64`]: conversion without bit reversal.
/// - [`owen_van_der_corput`](crate::owen_van_der_corput): nested scrambling.
///
/// # References
///
/// - Method: `docs/methods/radical.md#van_der_corput`.
#[must_use]
pub fn van_der_corput<T: Float>(n: u64) -> T {
    unit_from_fixed(n.reverse_bits())
}

/// Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number
/// form of a point and need a float.
///
/// The 64-bit fixed-point value `x / 2^64`, truncated to `T`. The result is in `[0, 1)`.
/// This is the conversion of every base-2 point of the crate (Sobol points and the nested
/// scrambling).
///
/// # Usage
///
/// Use to convert a base-2 fixed-point numerator, such as output from
/// [`crate::sobol_point_u64`]; use [`van_der_corput`] to reverse an index's bits first.
/// `x` is any `u64`, measured in units of `2^-64`, not an ordinary integer coordinate.
/// The unitless result is in `[0, 1)`, including for `u64::MAX`.
/// Choose `f64` for more precision: the maximum becomes `1 - 2^-53`, versus
/// `1 - 2^-24` for `f32`. Conversion truncates rather than rounds to nearest.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::unit_from_u64;
/// assert_eq!(unit_from_u64::<f64>(1 << 63), 0.5);
/// assert!(unit_from_u64::<f32>(u64::MAX) < 1.0);
/// ```
///
/// # How it fits
///
/// Call it on the output of [`sobol_point_u64`](crate::sobol_point_u64) or
/// [`owen_scramble_u64`](crate::owen_scramble_u64). Use [`van_der_corput`] when you start from an
/// index. For background, see [fixed-point
/// arithmetic](https://en.wikipedia.org/wiki/Fixed-point_arithmetic).
///
/// # See also
///
/// - [`van_der_corput`]: reverses index bits first.
/// - [`sobol_point_u64`](crate::sobol_point_u64): fixed-point Sobol coordinates.
/// - [`sobol_point`](crate::sobol_point): direct float coordinates.
///
/// # References
///
/// - Method: `docs/methods/radical.md#unit_from_u64`.
#[must_use]
pub fn unit_from_u64<T: Float>(x: u64) -> T {
    unit_from_fixed(x)
}
