//! Scrambled Halton points (a random affine permutation of each digit) and leaped Halton
//! points.
//!
//! Status: planned. Row `SCRAMBLED-AND-LEAPED-HALTON` writes this module and its test file
//! `tests/permuted.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn scrambled_radical_inverse<T: Float>(n: u64, base: u32, seed: u64) -> Result<T, Error>
//! pub fn scrambled_halton_point<T: Float>(n: u64, seed: u64, out: &mut [T]) -> Result<(), Error>
//! pub fn leaped_halton_point<T: Float>(n: u64, leap: u64, out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/scrambled_halton.yaml` | `scrambled_radical_inverse`, `scrambled_halton_point` | `points.tsv scrambled_halton_point` |
//! | `spec/leaped_halton.yaml` | `leaped_halton_point` | `points.tsv leaped_halton_point` |
//!
//! Method (design point Q5 of `PLAN.md`; the fixture rows are exact, so follow it exactly).
//!
//! `scrambled_radical_inverse(n, b, seed)`:
//! 1. Input check: `b` must be one of the primes of `crate::primes::PRIMES` (2 to 7919;
//!    `binary_search`), else `Error::InvalidInput { name: "base", .. }`.
//! 2. `J` = the smallest integer with `b^J >= 2^64` (a loop in `u128`). So every `u64` index
//!    has at most `J` digits, and the digits above the last digit of `n` are 0.
//! 3. For each digit position `i = 0 .. J-1` (`i = 0` is the lowest digit of `n`, whose
//!    weight in the result is `1/b`): `d = n mod b`, `n = n / b`;
//!    `h = mix64(seed ^ mix64(i))` (`crate::hash::mix64`);
//!    `a = 1 + h mod (b - 1)` for `b > 2`, `a = 1` for `b = 2`; `c = (h >> 32) mod b`;
//!    the permuted digit is `(a * d + c) mod b` (a bijection of the digits, because `b` is a
//!    prime and `0 < a < b`); `num = num * b + permuted digit`.
//! 4. `den = b^J` (`den < b * 2^64`, so `num` and `den` fit in `u128`). The result is
//!    `crate::exact::truncate_ratio(num, den)`.
//!
//! `scrambled_halton_point(n, seed, out)`: check `out.len()` with
//! `crate::error::check_out_len(out.len(), crate::halton::MAX_DIMENSION)`; then `out[j]` =
//! `scrambled_radical_inverse(n, PRIMES[j], crate::hash::dimension_seed(seed, j))`.
//!
//! `leaped_halton_point(n, leap, out)`: input checks in this order: `out.len()` as above;
//! `leap >= 1`, else `InvalidInput { name: "leap", .. }`; `n * leap` must not overflow `u64`
//! (`checked_mul`), else `InvalidInput { name: "n", .. }`. Then `out` is the Halton point
//! of index `n * leap` (`crate::halton::halton_point`). The leap of Kocis and Whiten is
//! usually a prime that is not a base of the point; the function does not require it.
