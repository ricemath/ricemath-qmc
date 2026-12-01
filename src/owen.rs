//! Nested uniform scrambling (the scrambling of Owen) in base 2, by a hash of the leading
//! bits.
//!
//! Status: planned. Row `OWEN-SCRAMBLING-BASE-2` writes this module and its test file
//! `tests/owen.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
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
