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

/// Scrambles the 64 bits of the fixed-point value `x / 2^64` using the input prefixes.
///
/// For each bit `j` from the top, the flip is
/// `mix64(seed ^ mix64(prefix | (1 << j))) >> 63`, where `prefix` is the `j` leading
/// bits of the original input. The resulting nested scrambling is a bijection of `u64`.
/// This crate's scrambling rule is not the hash of any other library and is not a
/// cryptographic hash.
///
/// # Example
///
/// ```
/// use ricemath_qmc::owen::owen_scramble_u64;
/// // Distinct inputs stay distinct under the same seed.
/// assert_ne!(owen_scramble_u64(0, 5), owen_scramble_u64(1, 5));
/// ```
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

/// The scrambled base-2 van der Corput sequence at index `n`, truncated to `T`.
///
/// Reverse the bits of `n`, apply [`owen_scramble_u64`] with `seed`, and truncate the
/// exact fraction over `2^64`. The result is in `[0, 1)` for every index and seed.
/// This crate's scrambling rule is not the hash of any other library and is not a
/// cryptographic hash.
///
/// # Example
///
/// ```
/// use ricemath_qmc::owen::owen_van_der_corput;
/// // Even the largest index stays in the unit interval after truncation.
/// let value = owen_van_der_corput::<f32>(u64::MAX, 77);
/// assert!((0.0..1.0).contains(&value));
/// ```
#[must_use]
pub fn owen_van_der_corput<T: Float>(n: u64, seed: u64) -> T {
    crate::exact::unit_from_fixed(owen_scramble_u64(n.reverse_bits(), seed))
}
