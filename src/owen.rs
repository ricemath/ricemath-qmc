//! Nested uniform scrambling (the scrambling of Owen) in base 2, by a hash of the leading
//! bits.
//!
//! Row `OWEN-SCRAMBLING-BASE-2`; replay and property tests are in `tests/owen.rs`.
//! The spec files below hold the formulas, input rules, citations and validation routes.
//!
//! Signatures:
//!
//! ```text
//! pub fn owen_scramble_u64(x: u64, seed: u64) -> u64
//! pub fn owen_van_der_corput<T: Float>(n: u64, seed: u64) -> T
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/owen_scramble.yaml` | `owen_scramble_u64` | `integers.tsv owen_scramble_u64` |
//! | `spec/owen_van_der_corput.yaml` | `owen_van_der_corput` | `points.tsv owen_van_der_corput` |
//!
//! Method (design point Q7 of `PLAN.md`; the fixture rows are exact, so follow it exactly).
//! `x` is a 64-bit fixed-point value `x / 2^64`; bit `j` counts from the top (`j = 0` is the
//! bit of weight `1/2`, the bit `63 - j` of the integer).
//!
//! `owen_scramble_u64(x, seed)`: `y = x`; for `j = 0 .. 63`:
//! `prefix = x >> (64 - j)` for `j > 0` and `0` for `j = 0` (the `j` leading bits of the
//! INPUT `x`); `key = prefix | (1 << j)` (the bit `1 << j` marks the length of the prefix);
//! `flip = mix64(seed ^ mix64(key)) >> 63` (`crate::hash::mix64`); `y ^= flip << (63 - j)`.
//! Return `y`. Each node of the binary tree of the leading bits gets its own flip bit, so
//! this is a nested uniform scrambling of all 64 bits, and it is a bijection of `u64`.
//!
//! `owen_van_der_corput(n, seed)`:
//! `crate::exact::unit_from_fixed(owen_scramble_u64(n.reverse_bits(), seed))`.

use crate::float::Float;

/// Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2
/// number in whole-number form.
///
/// Scrambles the 64 bits of the fixed-point value `x / 2^64` using the input prefixes.
///
/// For each bit `j` from the top, the flip is
/// `mix64(seed ^ mix64(prefix | (1 << j))) >> 63`, where `prefix` is the `j` leading
/// bits of the original input. The resulting nested scrambling is a bijection of `u64`.
/// This crate's scrambling rule is not the hash of any other library and is not a
/// cryptographic hash.
///
/// # Usage
///
/// Use this to scramble an existing base-2 fixed-point coordinate; use
/// [`crate::owen_van_der_corput`] to start from a sequence index instead.
/// Every `u64` input and seed is valid. `x` represents the dimensionless fraction
/// `x / 2^64` in the range `[0, 1)`, and the output uses the same representation, not an integer
/// point index. Use [`crate::unit_from_u64`] for conversion to `f32` or `f64`;
/// keep the seed fixed across points. This is not a cryptographic generator.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::owen_scramble_u64;
/// // Distinct inputs stay distinct under the same seed.
/// assert_ne!(owen_scramble_u64(0, 5), owen_scramble_u64(1, 5));
/// ```
///
/// # How it fits
///
/// Use [`unit_from_u64`](crate::unit_from_u64) to turn the result into a float.
/// [`owen_van_der_corput`] and [`owen_sobol_point`](crate::owen_sobol_point) call it. For
/// background, see [random seed](https://en.wikipedia.org/wiki/Random_seed).
///
/// # See also
///
/// - [`crate::unit_from_u64`]: truncated floating-point conversion.
/// - [`crate::owen_van_der_corput`]: scrambling after index bit reversal.
/// - [`crate::dimension_seed`]: separate coordinate seeds.
///
/// # References
///
/// - Method: `docs/methods/owen.md#owen_scramble_u64`.
/// - `owen1995` (see-also), locator missing, read: none.
#[must_use]
pub fn owen_scramble_u64(x: u64, seed: u64) -> u64 {
    let mut y = x;
    for j in 0..64 {
        let prefix = if j == 0 { 0 } else { x >> (64 - j) };
        let key = prefix | (1_u64 << j);
        let flip = crate::hash::mix64(seed ^ crate::hash::mix64(key)) >> 63;
        y ^= flip << (63 - j);
    }
    y
}

/// Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one
/// dimension when you want many even copies that differ.
///
/// The scrambled base-2 van der Corput sequence at index `n`, truncated to `T`.
///
/// Reverse the bits of `n`, apply [`owen_scramble_u64`] with `seed`, and truncate the
/// exact fraction over `2^64`. The result is in `[0, 1)` for every index and seed.
/// This crate's scrambling rule is not the hash of any other library and is not a
/// cryptographic hash.
///
/// # Usage
///
/// Use this for a one-dimensional scrambled base-2 sequence; use
/// [`crate::van_der_corput`] for the unscrambled sequence or
/// [`crate::owen_sobol_point`] for multidimensional points.
/// `n` is any zero-based `u64` index and `seed` is any `u64` scrambling key.
/// The dimensionless result is in `[0, 1)` for `f32` and `f64`, using truncation.
/// Keep one seed across the sequence; do not assume index zero yields zero.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::owen_van_der_corput;
/// // Even the largest index stays in the unit interval after truncation.
/// let value = owen_van_der_corput::<f32>(u64::MAX, 77);
/// assert!((0.0..1.0).contains(&value));
/// ```
///
/// # How it fits
///
/// It is [`van_der_corput`](crate::van_der_corput) plus [`owen_scramble_u64`]. For many dimensions,
/// use [`owen_sobol_point`](crate::owen_sobol_point). For background, see [van der Corput
/// sequence](https://en.wikipedia.org/wiki/Van_der_Corput_sequence).
///
/// # See also
///
/// - [`crate::van_der_corput`]: the unscrambled sequence.
/// - [`crate::owen_scramble_u64`]: fixed-point input and output.
/// - [`crate::owen_sobol_point`]: multidimensional scrambling.
///
/// # References
///
/// - Method: `docs/methods/owen.md#owen_van_der_corput`.
/// - `owen1995` (see-also), locator missing, read: none.
#[must_use]
pub fn owen_van_der_corput<T: Float>(n: u64, seed: u64) -> T {
    crate::exact::unit_from_fixed(owen_scramble_u64(n.reverse_bits(), seed))
}
