//! Many Halton points into one caller slice, and Hammersley points.
//!
//! Status: planned. Row `HAMMERSLEY-AND-BATCH-FILL` writes this module and its test file
//! `tests/batch.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn halton_points<T: Float>(start: u64, dim: usize, out: &mut [T]) -> Result<(), Error>
//! pub fn hammersley_point<T: Float>(i: u64, n_points: u64, out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/halton_points.yaml` | `halton_points` | `points.tsv halton_points` |
//! | `spec/hammersley.yaml` | `hammersley_point` | `points.tsv hammersley_point` |
//!
//! Method (design points Q2 and Q4 of `PLAN.md`; the fixture rows are exact).
//!
//! `halton_points(start, dim, out)`: input checks in this order: `1 <= dim <=
//! crate::halton::MAX_DIMENSION`, else `Error::InvalidInput { name: "dim", .. }`;
//! `out.len()` is a multiple of `dim`, else `InvalidInput` `"out"`; with
//! `rows = out.len() / dim`, `start + rows - 1` must not overflow `u64` when `rows > 0`
//! (else `InvalidInput` `"start"`). Then row `r` (the slice `out[r * dim .. (r + 1) * dim]`)
//! is the Halton point of index `start + r` (`crate::halton::halton_point`). An empty `out`
//! is allowed. `out` is not changed when a check fails.
//!
//! `hammersley_point(i, N, out)`: input checks in this order: `crate::error::check_out_len(
//! out.len(), crate::halton::MAX_DIMENSION)`; `N >= 1` (else `InvalidInput`
//! `"n_points"`); `i < N` (else `InvalidInput` `"i"`). Then
//! `out[0] = crate::exact::truncate_ratio(i, N)` and, for `j >= 1`, `out[j]` = the radical
//! inverse of `i` in base `PRIMES[j - 1]` (`crate::radical::digits_reversed`, then
//! `truncate_ratio`): the first coordinate is `i / N`, the others are the Halton point of
//! index `i` in dimension `out.len() - 1`.
