//! The float trait of the crate: the operations that the point sets and the discrepancies
//! need, for `f32` and `f64`.
//!
//! Design point Q1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! The crate needs no transcendental function, so it has no `libm` dependency. Every
//! operation here is exact or correctly rounded in IEEE 754 arithmetic, so a function gives
//! the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it. The value range and precision
/// are those of the chosen IEEE 754 binary type.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 1/2.
    const HALF: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;
    /// The position `p` of the smallest positive value `2^-p` of the type (149 or 1074).
    const LEAST_POSITION: u32;

    /// The value nearest to `v` (exact when `v < 2^MANTISSA_DIGITS`).
    fn from_u64(v: u64) -> Self;
    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
    /// `self * 2^-k`, by multiplications with exact powers of two. The result is exact when
    /// it is a value of the type (each step then is exact too).
    #[must_use]
    fn times_pow2_neg(self, k: u32) -> Self;
}

// Round an unsigned significand to nearest, breaking ties toward an even low bit.
fn rounded_shift(value: u64, shift: u32) -> u64 {
    if shift == 0 {
        return value;
    }
    if shift >= 64 {
        return u64::from(shift == 64 && value > (1_u64 << 63));
    }
    let high = value >> shift;
    let low = value & ((1_u64 << shift) - 1);
    let half = 1_u64 << (shift - 1);
    high + u64::from(low > half || (low == half && high & 1 != 0))
}

// Encode the nearest IEEE value of an integer. A carry from rounding advances the exponent.
fn integer_bits(value: u64, fraction_bits: u32, bias: u32) -> u64 {
    if value == 0 {
        return 0;
    }
    let exponent = value.ilog2();
    let significand = if exponent > fraction_bits {
        rounded_shift(value, exponent - fraction_bits)
    } else {
        value << (fraction_bits - exponent)
    };
    (u64::from(exponent + bias) << fraction_bits) + significand - (1_u64 << fraction_bits)
}

fn integer_f32(value: u64) -> f32 {
    // Integer inputs have unbiased exponents at most 64, so the encoding fits u32.
    f32::from_bits(u32::try_from(integer_bits(value, 23, 127)).unwrap_or_default())
}

fn integer_f64(value: u64) -> f64 {
    f64::from_bits(integer_bits(value, 52, 1023))
}

// Narrow the significand once, including subnormal, overflow, and signed-zero cases.
fn narrow_f64(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = (bits >> 32) & (1_u64 << 31);
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1_u64 << 52) - 1);
    let magnitude = if exponent == 0x7ff {
        if fraction == 0 {
            0x7f80_0000
        } else {
            0x7fc0_0000 | (fraction >> 29)
        }
    } else if exponent >= 1151 {
        0x7f80_0000
    } else if exponent >= 897 {
        ((exponent - 897) << 23) + rounded_shift((1_u64 << 52) | fraction, 29)
    } else {
        // Here exponent < 897, so the shift is in 30..=926.
        let shift = u32::try_from(926 - exponent).unwrap_or_default();
        rounded_shift((1_u64 << 52) | fraction, shift)
    };
    // The sign and magnitude occupy only the 32 bits of the target encoding.
    f32::from_bits(u32::try_from(sign | magnitude).unwrap_or_default())
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $least:expr, $bias:expr, $integer:ident, $from_f64:expr) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const HALF: Self = 0.5;
            const EPSILON: Self = <$t>::EPSILON;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;
            const LEAST_POSITION: u32 = $least;

            #[inline]
            fn from_u64(v: u64) -> Self {
                $integer(v)
            }
            #[inline]
            fn from_f64(v: f64) -> Self {
                ($from_f64)(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn times_pow2_neg(self, k: u32) -> Self {
                // 2^-60 is a normal value of both types.
                const STEP: $t = 1.0 / <$t>::from_bits((60 + $bias) << (<$t>::MANTISSA_DIGITS - 1));
                let mut v = self;
                let mut k = k;
                while k > 60 {
                    v *= STEP;
                    k -= 60;
                }
                v * (1.0 / $integer(1_u64 << k))
            }
        }
    };
}

impl_float!(f32, u32, 149, 127, integer_f32, narrow_f64);
impl_float!(f64, u64, 1074, 1023, integer_f64, |v| v);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f64 as Float>::from_u64(1 << 53), 9_007_199_254_740_992.0);
        assert_eq!(<f32 as Float>::from_u64((1 << 24) - 1), 16_777_215.0);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert!(Float::is_finite(-0.0_f64));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::LEAST_POSITION, 149);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
        assert_eq!(
            (<f64 as Float>::HALF + <f64 as Float>::HALF).to_bits(),
            <f64 as Float>::ONE.to_bits()
        );
    }

    #[test]
    fn integer_conversions_round_ties_and_carries() {
        for power in 24..64 {
            let center = 1_u64 << power;
            let exact = f32::from_bits((power + 127) << 23);
            assert_eq!(<f32 as Float>::from_u64(center).to_bits(), exact.to_bits());
            let half = 1_u64 << (power - 24);
            assert_eq!(
                <f32 as Float>::from_u64(center + half).to_bits(),
                exact.to_bits()
            );
            assert_eq!(
                <f32 as Float>::from_u64(center + half + 1).to_bits(),
                exact.to_bits() + 1
            );
        }
        for power in 53_u32..64 {
            let center = 1_u64 << power;
            let exact = f64::from_bits((u64::from(power) + 1023) << 52);
            let half = 1_u64 << (power - 53);
            assert_eq!(
                <f64 as Float>::from_u64(center + half).to_bits(),
                exact.to_bits()
            );
            assert_eq!(
                <f64 as Float>::from_u64(center + half + 1).to_bits(),
                exact.to_bits() + 1
            );
        }
        assert_eq!(
            <f32 as Float>::from_u64(u64::MAX).to_bits(),
            f32::from_bits((64 + 127) << 23).to_bits()
        );
        assert_eq!(
            <f64 as Float>::from_u64(u64::MAX).to_bits(),
            f64::from_bits((64 + 1023) << 52).to_bits()
        );
    }

    #[test]
    fn narrowing_round_trips_and_rounds_midpoints_to_even() {
        for exponent in 0..255_u32 {
            for fraction in [0, 1, (1 << 22) - 1, (1 << 23) - 2] {
                let bits = (exponent << 23) | fraction;
                let lower = f64::from(f32::from_bits(bits));
                let upper = f64::from(f32::from_bits(bits + 1));
                let midpoint = f64::midpoint(lower, upper);
                let even = bits + (bits & 1);
                for sign in [1.0, -1.0] {
                    assert_eq!(
                        <f32 as Float>::from_f64(sign * lower).to_bits(),
                        (if sign > 0.0 { bits } else { bits | (1 << 31) })
                    );
                    let expected = even | if sign > 0.0 { 0 } else { 1 << 31 };
                    assert_eq!(
                        <f32 as Float>::from_f64(sign * midpoint).to_bits(),
                        expected
                    );
                    let sign_bit = if sign > 0.0 { 0 } else { 1 << 31 };
                    assert_eq!(
                        <f32 as Float>::from_f64(sign * f64::from_bits(midpoint.to_bits() + 1))
                            .to_bits(),
                        (bits + 1) | sign_bit
                    );
                    assert_eq!(
                        <f32 as Float>::from_f64(sign * f64::from_bits(midpoint.to_bits() - 1))
                            .to_bits(),
                        bits | sign_bit
                    );
                }
            }
        }
        for value in [f64::INFINITY, f64::NEG_INFINITY, f64::MAX, -f64::MAX] {
            let result = <f32 as Float>::from_f64(value);
            assert!(!Float::is_finite(result));
            assert_eq!(result.to_bits() >> 31 != 0, value.to_bits() >> 63 != 0);
        }
        assert!(Float::is_nan(<f32 as Float>::from_f64(f64::NAN)));
    }

    #[test]
    fn rounded_shift_by_64_or_more_rounds_to_nearest_even() {
        use super::rounded_shift;
        // A shift of 64 leaves only the rounding bit: 2^63 / 2^64 is the tie 1/2, which
        // goes to the even value 0; anything above the tie rounds up to 1.
        assert_eq!(rounded_shift(1_u64 << 63, 64), 0);
        assert_eq!(rounded_shift((1_u64 << 63) + 1, 64), 1);
        assert_eq!(rounded_shift(u64::MAX, 64), 1);
        assert_eq!(rounded_shift((1_u64 << 63) - 1, 64), 0);
        // A shift above 64 makes every u64 smaller than one half of a unit.
        assert_eq!(rounded_shift(u64::MAX, 65), 0);
        assert_eq!(rounded_shift(u64::MAX, 926), 0);
        assert_eq!(rounded_shift(5, 0), 5);
    }

    #[test]
    fn powers_of_two_are_exact() {
        assert_eq!(Float::times_pow2_neg(3.0_f64, 1), 1.5);
        assert_eq!(
            Float::times_pow2_neg(1.0_f64, 64),
            f64::from_bits((1023 - 64) << 52)
        );
        assert_eq!(Float::times_pow2_neg(1.0_f64, 1074), f64::from_bits(1));
        assert_eq!(Float::times_pow2_neg(1.0_f32, 149), f32::from_bits(1));
        assert_eq!(Float::times_pow2_neg(5.0_f32, 130), f32::from_bits(5 << 19));
        assert_eq!(Float::times_pow2_neg(7.0_f64, 0), 7.0);
    }
}
