//! Halton points with affine or Fisher–Yates digit permutations, and leaped points.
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

/// Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one
/// scrambled number in a prime base.
///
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
/// # Usage
///
/// Use for one reproducibly scrambled coordinate; use [`crate::scrambled_halton_point`]
/// for a full point, or [`crate::radical_inverse`] without scrambling.
/// `n` is any zero-based `u64` index; `seed` is any `u64` scrambling key.
/// `base` must be one of the first 1000 primes (2 through 7919), not any integer base.
/// The unitless result is in `[0, 1)`, truncated to `f32` or `f64`.
/// Zero index need not give zero: the leading zero digits are scrambled too.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"base"` when `base` is not one of the first 1000 primes
/// (2 to 7919).
///
/// # Examples
///
/// ```
/// use ricemath_qmc::scrambled_radical_inverse;
/// let y = scrambled_radical_inverse::<f64>(5, 3, 1).unwrap();
/// let z = scrambled_radical_inverse::<f64>(5, 3, 2).unwrap();
/// assert!((0.0..1.0).contains(&y));
/// assert_ne!(y, z);
/// ```
///
/// # How it fits
///
/// [`scrambled_halton_point`] calls this once per coordinate. Use
/// [`radical_inverse`](crate::radical_inverse) for no scramble and
/// [`owen_van_der_corput`](crate::owen_van_der_corput) for base 2 with nested scrambling. For
/// background, see [Halton sequence](https://en.wikipedia.org/wiki/Halton_sequence).
///
/// # See also
///
/// - [`radical_inverse`](crate::radical_inverse): no digit scrambling.
/// - [`scrambled_halton_point`]: all prime-base coordinates.
/// - [`owen_van_der_corput`](crate::owen_van_der_corput): nested base-2 scrambling.
///
/// # References
///
/// - Method: `docs/methods/permuted.md#scrambled_radical_inverse`.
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

/// Fills one Halton point with scrambled digits. Use it when you want many different but equally
/// good Halton sets, for example to measure the error of an estimate.
///
/// The scrambled Halton point of index `n` and seed `seed`, in dimension `out.len()`.
///
/// Coordinate `j` is [`scrambled_radical_inverse`] of `n` in base `nth_prime(j)`, with
/// seed `dimension_seed(seed, j)`. Each coordinate is in `[0, 1)`.
///
/// # Usage
///
/// Use for reproducible Halton points with affine digit scrambling; use
/// [`crate::halton_point`] for plain points or [`scrambled_radical_inverse`] for one base.
/// `n` is any zero-based `u64` index and `seed` is any `u64` scrambling key.
/// `out.len()` is the dimension, from 1 through 1000; coordinates are unitless in `[0, 1)`.
/// Choose `f32` or `f64` through the output slice; conversion truncates toward zero.
/// Keep the seed fixed across indices of one sequence; index zero need not give the origin.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`];
/// `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::{scrambled_halton_point, scrambled_radical_inverse, dimension_seed};
/// let mut point = [0.0_f64; 2];
/// scrambled_halton_point(4, 9, &mut point).unwrap();
/// let first = scrambled_radical_inverse::<f64>(4, 2, dimension_seed(9, 0)).unwrap();
/// assert_eq!(point[0], first);
/// assert!(point.iter().all(|&x| (0.0..1.0).contains(&x)));
/// ```
///
/// # How it fits
///
/// Use [`halton_point`] for no scramble. The keys come from [`dimension_seed`]. One number of the
/// point is [`scrambled_radical_inverse`]. For background, see [Halton
/// sequence](https://en.wikipedia.org/wiki/Halton_sequence).
///
/// # See also
///
/// - [`halton_point`]: no scrambling.
/// - [`scrambled_radical_inverse`]: one chosen prime base.
/// - [`leaped_halton_point`]: index stride instead of scrambling.
///
/// # References
///
/// - Method: `docs/methods/permuted.md#scrambled_halton_point`.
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

/// Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one
/// sequence between several workers.
///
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
/// # Usage
///
/// Use to sample every `leap`-th Halton index; use [`crate::halton_point`] for consecutive
/// indices or [`scrambled_halton_point`] for digit scrambling.
/// `n` is a zero-based `u64` index, `leap` is an integer stride from 1 through `u64::MAX`,
/// and `out.len()` is the dimension, from 1 through 1000.
/// The product `n * leap` must give denominators at most `base * 2^64` in every coordinate.
/// Coordinates are unitless in `[0, 1)`, truncated to the slice's `f32` or `f64` type.
/// A zero leap is invalid; leap 1 gives the plain Halton point.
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
/// # Examples
///
/// ```
/// use ricemath_qmc::{leaped_halton_point, halton_point};
/// let mut leaped = [0.0_f64; 2];
/// let mut plain = [0.0_f64; 2];
/// leaped_halton_point(3, 5, &mut leaped).unwrap();
/// halton_point(15, &mut plain).unwrap();
/// assert_eq!(leaped, plain);
/// ```
///
/// # How it fits
///
/// This is [`halton_point`] at a larger step. Use [`scrambled_halton_point`] when you want
/// scrambling and not skipping. For background, see [Halton
/// sequence](https://en.wikipedia.org/wiki/Halton_sequence).
///
/// # See also
///
/// - [`halton_point`]: consecutive indices.
/// - [`scrambled_halton_point`]: digit scrambling.
/// - [`halton_points`](crate::halton_points): a batch of plain points.
///
/// # References
///
/// - Method: `docs/methods/permuted.md#leaped_halton_point`.
/// - `kocis1997` (see-also), locator missing, read: none.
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

fn permutation(base: u32, seed: u64, position: u64) -> Result<[u8; 256], Error> {
    let invalid = Error::InvalidInput {
        name: "base",
        reason: "must be one of the first 54 primes",
    };
    let mut table = [0_u8; 256];
    for (slot, digit) in table.iter_mut().zip(0..=255_u8) {
        *slot = digit;
    }
    let s = mix64(seed ^ mix64(position));
    for t in (1..base).rev() {
        let h = mix64(s ^ u64::from(t));
        let r = (u128::from(h) * u128::from(t + 1)) >> 64;
        table.swap(
            usize::try_from(t).map_err(|_| invalid)?,
            usize::try_from(r).map_err(|_| invalid)?,
        );
    }
    Ok(table)
}

/// Radical inverse with a Fisher–Yates permutation of each digit, truncated to `T`.
///
/// For every position `i < J`, where `J` is the least integer with `base^J >= 2^64`,
/// initialize the identity permutation and set `s = mix64(seed ^ mix64(i))`.
/// For `t = base - 1` down to 1, swap entries `t` and
/// `floor(mix64(s ^ t) * (t + 1) / 2^64)`. Leading zero digits are permuted too.
/// The result is the exact fraction of the permuted digits, truncated toward zero.
///
/// # Usage
///
/// Use a fixed seed across indices for reproducible points. `n` and `seed` may be
/// any `u64`; `base` must be one of the first 54 primes (2 through 251).
/// The unitless result is in `[0, 1)` for `f32` and `f64`; no allocation is used.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"base"` for any other base.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::permuted::permuted_radical_inverse;
/// let x = permuted_radical_inverse::<f64>(0, 251, 1).unwrap();
/// assert!((0.0..1.0).contains(&x));
/// ```
///
/// # See also
///
/// [`permuted_halton_point`] for full points; [`scrambled_radical_inverse`] for
/// affine digit permutations over a larger range of bases.
///
/// # References
///
/// - Method: `docs/methods/permuted.md#permuted_radical_inverse`.
pub fn permuted_radical_inverse<T: Float>(n: u64, base: u32, seed: u64) -> Result<T, Error> {
    let invalid = Error::InvalidInput {
        name: "base",
        reason: "must be one of the first 54 primes",
    };
    if base > 251 || PRIMES.binary_search(&base).is_err() {
        return Err(invalid);
    }
    let (mut num, mut den, mut index, mut position) = (0_u128, 1_u128, n, 0);
    while den < (1_u128 << 64) {
        let table = permutation(base, seed, position)?;
        let d = usize::try_from(index % u64::from(base)).map_err(|_| invalid)?;
        let digit = table.get(d).ok_or(invalid)?;
        num = num * u128::from(base) + u128::from(*digit);
        den *= u128::from(base);
        index /= u64::from(base);
        position += 1;
    }
    Ok(truncate_ratio(num, den))
}

/// Halton point with Fisher–Yates digit permutations, in dimension `out.len()`.
///
/// Coordinate `j` uses the `j`-th prime and `dimension_seed(seed, j)`.
///
/// # Usage
///
/// Fill a caller slice of 1 through 54 `f32` or `f64` coordinates in `[0, 1)`.
/// Keep `seed` fixed across the zero-based `u64` indices of a sequence.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"out"` for an empty slice or more
/// than 54 coordinates. The output is unchanged on error.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::permuted::permuted_halton_point;
/// let mut point = [0.0_f32; 2];
/// permuted_halton_point(7, 1, &mut point).unwrap();
/// assert!(point.iter().all(|x| (0.0..1.0).contains(x)));
/// ```
///
/// # See also
///
/// [`permuted_radical_inverse`] for one base; [`scrambled_halton_point`] for affine
/// digit permutations in up to 1000 dimensions.
///
/// # References
///
/// - Method: `docs/methods/permuted.md#permuted_halton_point`.
pub fn permuted_halton_point<T: Float>(n: u64, seed: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), 54)?;
    for (j, (slot, &base)) in out.iter_mut().zip(PRIMES.iter()).enumerate() {
        *slot = permuted_radical_inverse(n, base, dimension_seed(seed, j))?;
    }
    Ok(())
}

#[cfg(test)]
mod uniform_tests {
    use super::{PRIMES, permutation};

    #[test]
    fn every_digit_position_is_a_bijection() {
        for &base in PRIMES.iter().take(54) {
            for seed in [0, 1, 1 << 63] {
                let (mut den, mut position) = (1_u128, 0);
                while den < (1_u128 << 64) {
                    let mut table = permutation(base, seed, position).unwrap();
                    let digits = table.get_mut(..usize::try_from(base).unwrap()).unwrap();
                    digits.sort_unstable();
                    assert!(digits.iter().copied().eq(0..u8::try_from(base).unwrap()));
                    den *= u128::from(base);
                    position += 1;
                }
            }
        }
    }
}
