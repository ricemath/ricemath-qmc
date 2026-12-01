//! The float trait of the crate: the operations that the point sets and the discrepancies
//! need, for `f32` and `f64`.
//!
//! Design point Q1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! The crate needs no transcendental function, so it has no `libm` dependency. Every
//! operation here is exact or correctly rounded in IEEE 754 arithmetic, so a function gives
//! the same bits on every platform.
#![expect(
    trivial_numeric_casts,
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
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

macro_rules! impl_float {
    ($t:ty, $bits:ty, $least:expr) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const HALF: Self = 0.5;
            const EPSILON: Self = <$t>::EPSILON;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;
            const LEAST_POSITION: u32 = $least;

            #[inline]
            fn from_u64(v: u64) -> Self {
                v as $t
            }
            #[inline]
            fn from_f64(v: f64) -> Self {
                v as $t
            }
            #[inline]
            fn to_f64(self) -> f64 {
                self as f64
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
                const STEP: $t = 1.0 / 1_152_921_500_000_000_000.0;
                let mut v = self;
                let mut k = k;
                while k > 60 {
                    v *= STEP;
                    k -= 60;
                }
                v * (1.0 / (1_u64 << k) as $t)
            }
        }
    };
}

impl_float!(f32, u32, 149);
impl_float!(f64, u64, 1074);

#[cfg(test)]
#[expect(
    clippy::float_cmp_const,
    reason = "lint standard v1 baseline: refactory clears it"
)]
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
            <f64 as Float>::HALF + <f64 as Float>::HALF,
            <f64 as Float>::ONE
        );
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
