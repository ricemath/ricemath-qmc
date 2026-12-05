//! The exact integer core: the conversion of an exact fraction to a float by truncation.
//!
//! Design point Q2 (`PLAN.md`). Every point function of the crate computes its coordinate
//! as an exact fraction `num / den` of integers (`0 <= num < den <= 2^128`) and converts it
//! with [`truncate_ratio`]: the result is the largest value of the type that is not above
//! the fraction. So a coordinate is never rounded up to 1, and each result is fixed bit for
//! bit by the definition.

use crate::float::Float;

/// The largest value of `T` that is not above `num / den`. Needs `num < den` (`den > 0`).
///
/// Method: the binary digits of the fraction by long division (one digit for each step,
/// `rem < den` all the time, so `rem + rem` is formed only when it is below `den` and
/// nothing overflows), until `MANTISSA_DIGITS` digits after the first 1, or the position of
/// the smallest positive value of the type, or a remainder of 0. The digits are an integer
/// `q < 2^MANTISSA_DIGITS`, and the result is `q * 2^-position` (exact).
pub(crate) fn truncate_ratio<T: Float>(num: u128, den: u128) -> T {
    debug_assert!(num < den);
    if num == 0 {
        return T::ZERO;
    }
    let mut rem = num;
    let mut q: u64 = 0;
    let mut digits: u32 = 0;
    let mut position: u32 = 0;
    loop {
        position += 1;
        let one = rem >= den - rem;
        rem = if one { rem - (den - rem) } else { rem + rem };
        if digits > 0 || one {
            q = (q << 1) | u64::from(one);
            digits += 1;
        }
        if digits == T::MANTISSA_DIGITS || position == T::LEAST_POSITION || rem == 0 {
            break;
        }
    }
    T::from_u64(q).times_pow2_neg(position)
}

/// The fraction `x / 2^64` truncated to `T`.
pub(crate) fn unit_from_fixed<T: Float>(x: u64) -> T {
    truncate_ratio(u128::from(x), 1_u128 << 64)
}

#[cfg(test)]
mod tests {
    use super::{truncate_ratio, unit_from_fixed};

    #[test]
    fn truncation_never_rounds_up() {
        assert_eq!(truncate_ratio::<f64>(0, 7), 0.0);
        assert_eq!(truncate_ratio::<f64>(1, 2), 0.5);
        assert_eq!(truncate_ratio::<f64>(1, 3), 1.0 / 3.0);
        // Round to nearest gives the value above for 1/5 in f64 and 2/3 in f32; truncation
        // gives the value below.
        assert!(truncate_ratio::<f64>(1, 5) < 0.2);
        assert_eq!(truncate_ratio::<f64>(1, 5).to_bits() + 1, 0.2_f64.to_bits());
        assert!(truncate_ratio::<f32>(2, 3) < 2.0 / 3.0);
        assert_eq!(unit_from_fixed::<f32>(u64::MAX), 1.0 - f32::EPSILON / 2.0);
        assert_eq!(unit_from_fixed::<f64>(u64::MAX), 1.0 - f64::EPSILON / 2.0);
        assert_eq!(unit_from_fixed::<f64>(1), f64::from_bits((1023 - 64) << 52));
        let den = u128::MAX;
        assert!(truncate_ratio::<f64>(den - 1, den) < 1.0);
        assert_eq!(truncate_ratio::<f32>(1, den), f32::from_bits(1 << 21));
    }

    #[test]
    fn subnormal_ratio_truncates_at_the_least_position() {
        // In units of 2^-149, 1 / (3 * 2^126) is 2^23 / 3.
        // Integer division independently gives the largest representable value below it.
        let units = (1_u32 << 23) / 3;
        assert_eq!(truncate_ratio::<f32>(1, 3_u128 << 126).to_bits(), units);
        // Perturb that denominator so the discarded fraction exceeds half a
        // subnormal unit: 2^149 / den = 2^46 / (3 * 2^23 - 1).
        let divisor = (3_u64 << 23) - 1;
        let units = u32::try_from((1_u64 << 46) / divisor).unwrap();
        let den = u128::from(divisor) << 103;
        assert_eq!(truncate_ratio::<f32>(1, den).to_bits(), units);
    }
}
