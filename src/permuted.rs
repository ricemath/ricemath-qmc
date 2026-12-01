//! Scrambled Halton points (a random affine permutation of each digit) and leaped Halton
//! points.
//!
//! Design point Q5 (`PLAN.md`). A scrambled coordinate permutes every digit of the index,
//! including the zero digits above its last digit. A leaped point is the Halton point of
//! index `n * leap`.

use crate::error::{Error, check_out_len};
use crate::exact::truncate_ratio;
use crate::float::Float;
use crate::halton::{MAX_DIMENSION, halton_point};
use crate::hash::{dimension_seed, mix64};
use crate::primes::PRIMES;

/// The radical inverse of `n` in prime base `base`, with a random affine permutation of
/// each digit, truncated to `T` (design points Q2 and Q5).
///
/// `J` is the smallest integer with `base^J >= 2^64`. Digit position `i` runs from `0` to
/// `J - 1` (`i = 0` is the lowest digit of `n`, and its weight in the result is
/// `1/base`). With `d` that digit (0 above the last digit of `n`),
/// `h = mix64(seed ^ mix64(i))`, `a = 1 + h mod (base - 1)` (`a = 1` when `base` is 2)
/// and `c = (h >> 32) mod base`, the permuted digit is `(a * d + c) mod base`. A zero
/// digit is permuted to `c`, not left at 0. The result is the truncation of `num / base^J`
/// (`num` is those permuted digits) and lies in `[0, 1)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"base"` when `base` is not one of the first 1000 primes
/// (2 to 7919).
///
/// # Example
///
/// ```
/// let y = ricemath_qmc::permuted::scrambled_radical_inverse::<f64>(5, 3, 1).unwrap();
/// let z = ricemath_qmc::permuted::scrambled_radical_inverse::<f64>(5, 3, 2).unwrap();
/// assert!((0.0..1.0).contains(&y));
/// assert_ne!(y, z);
/// ```
pub fn scrambled_radical_inverse<T: Float>(n: u64, base: u32, seed: u64) -> Result<T, Error> {
    if PRIMES.binary_search(&base).is_err() {
        return Err(Error::InvalidInput {
            name: "base",
            reason: "must be one of the first 1000 primes",
        });
    }
    let b = u128::from(base);
    let mut den = 1_u128;
    let mut digits = 0_u32;
    while den < (1_u128 << 64) {
        den *= b;
        digits += 1;
    }
    let base_u64 = u64::from(base);
    let mut index = n;
    let mut num = 0_u128;
    // `i = 0` is the lowest digit. Digits above `n` are 0 and are still permuted.
    for i in 0..digits {
        let d = index % base_u64;
        index /= base_u64;
        let h = mix64(seed ^ mix64(u64::from(i)));
        let a = if base > 2 {
            1 + (h % (base_u64 - 1))
        } else {
            1
        };
        let c = (h >> 32) % base_u64;
        let digit = (a * d + c) % base_u64;
        num = num * b + u128::from(digit);
    }
    Ok(truncate_ratio(num, den))
}

/// The scrambled Halton point of index `n` and seed `seed`, in dimension `out.len()`.
///
/// Coordinate `j` is [`scrambled_radical_inverse`] of `n` in base `nth_prime(j)`, with
/// seed `dimension_seed(seed, j)`. Each coordinate is in `[0, 1)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`];
/// `out` is not changed then.
///
/// # Example
///
/// ```
/// let mut p = [0.0_f64; 2];
/// ricemath_qmc::permuted::scrambled_halton_point(4, 9, &mut p).unwrap();
/// let y = ricemath_qmc::permuted::scrambled_radical_inverse::<f64>(
///     4,
///     2,
///     ricemath_qmc::hash::dimension_seed(9, 0),
/// )
/// .unwrap();
/// assert_eq!(p[0], y);
/// assert!((0.0..1.0).contains(&p[1]));
/// ```
pub fn scrambled_halton_point<T: Float>(n: u64, seed: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    for (j, (slot, &base)) in out.iter_mut().zip(PRIMES.iter()).enumerate() {
        *slot = scrambled_radical_inverse(n, base, dimension_seed(seed, j))?;
    }
    Ok(())
}

/// Exact radical inverse `(num, den)` of `index` in `base`.
///
/// `None` when `den` would be above `base * 2^64` or would not fit in `u128`. An index
/// below `2^64` always returns `Some`: its denominator is below that bound.
fn radical_inverse_wide(index: u128, base: u32) -> Option<(u128, u128)> {
    let b = u128::from(base);
    let limit = b << 64;
    let mut m = index;
    let mut num = 0_u128;
    let mut den = 1_u128;
    while m > 0 {
        let d = m % b;
        m /= b;
        let next_den = den.checked_mul(b)?;
        if next_den > limit {
            return None;
        }
        // `num * b + d` is the next numerator, and it is below `next_den <= limit`.
        num = num * b + d;
        den = next_den;
    }
    Some((num, den))
}

/// The leaped Halton point of index `n`: the Halton point of index `n * leap`, in
/// dimension `out.len()`.
///
/// The product is formed in `u128`. When it fits in `u64`, the point is
/// `halton_point` of that index. When it does not, coordinate `j` is still the radical
/// inverse of the full product in base `nth_prime(j)`, provided every denominator
/// satisfies `den <= base * 2^64` (design point Q4). Each coordinate is in `[0, 1)`.
/// The leap of Kocis and Whiten is usually a prime that is not a base of the point;
/// this function does not require that.
///
/// # Errors
///
/// Checked in this order. A failure does not change `out`.
///
/// - [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// - [`Error::InvalidInput`] `"leap"` when `leap` is 0.
/// - [`Error::InvalidInput`] `"n"` when `n * leap` is so large that a coordinate
///   denominator would exceed `base * 2^64`.
///
/// # Example
///
/// ```
/// let mut leaped = [0.0_f64; 2];
/// let mut plain = [0.0_f64; 2];
/// ricemath_qmc::permuted::leaped_halton_point(3, 1, &mut leaped).unwrap();
/// ricemath_qmc::halton::halton_point(3, &mut plain).unwrap();
/// assert_eq!(leaped, plain);
/// let mut kept = [0.25_f64; 2];
/// assert!(ricemath_qmc::permuted::leaped_halton_point(3, 0, &mut kept).is_err());
/// assert_eq!(kept, [0.25, 0.25]);
/// ```
pub fn leaped_halton_point<T: Float>(n: u64, leap: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    if leap == 0 {
        return Err(Error::InvalidInput {
            name: "leap",
            reason: "must be at least 1",
        });
    }
    let index = u128::from(n) * u128::from(leap);
    if let Ok(index) = u64::try_from(index) {
        return halton_point(index, out);
    }
    // `n = 2^32 - 1` and `leap = 2^32 + 15` do not fit in `u64`, and the fixture stores
    // the radical inverse of that full product. A product whose denominator would exceed
    // `base * 2^64` (the row `n = 2^63`, `leap = 409`) is an error.
    let fits = out
        .iter()
        .zip(PRIMES.iter())
        .all(|(_, &base)| radical_inverse_wide(index, base).is_some());
    if !fits {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "n * leap is too large",
        });
    }
    for (slot, &base) in out.iter_mut().zip(PRIMES.iter()) {
        let (num, den) = radical_inverse_wide(index, base).ok_or(Error::InvalidInput {
            name: "n",
            reason: "n * leap is too large",
        })?;
        *slot = truncate_ratio(num, den);
    }
    Ok(())
}
