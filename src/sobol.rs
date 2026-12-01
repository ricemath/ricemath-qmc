//! Sobol points in base 2 with the direction numbers of this crate (NOT the direction
//! numbers of Joe and Kuo).
//!
//! Status: planned. Row `SOBOL-OWN-DIRECTION-NUMBERS` writes this module and its test file
//! `tests/sobol.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn sobol_point_u64(n: u64, out: &mut [u64]) -> Result<(), Error>
//! pub fn sobol_point<T: Float>(n: u64, out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/sobol_u64.yaml` | `sobol_point_u64` | `integers.tsv sobol_point_u64` |
//! | `spec/sobol.yaml` | `sobol_point` | `points.tsv sobol_point` |
//!
//! Method (design point Q8 of `PLAN.md`; the fixture rows are exact, so follow it exactly).
//!
//! Input check of both functions: `crate::error::check_out_len(out.len(),
//! crate::halton::MAX_DIMENSION)` (dimension 1 to 1000).
//!
//! The direction numbers of coordinate `j`: integers `m_1 .. m_64` (`m_k` odd, `m_k < 2^k`)
//! and `v_k = m_k << (64 - k)`.
//! - Coordinate 0: `m_k = 1` for every `k` (the van der Corput sequence).
//! - Coordinate `j >= 1`: `(s, p, init) = crate::sobol_table::SOBOL[j - 1]` (generated
//!   table: the degree `s`, the primitive polynomial `p` with bit `i` = the coefficient of
//!   `x^i`, and `init[0 .. s]` = `m_1 .. m_s`). For `k = s + 1 .. 64`:
//!   `m_k = m_(k-s) ^ (m_(k-s) << s) ^ XOR over i = 1 .. s-1 with bit (s - i) of p set of
//!   (m_(k-i) << i)`. Use `u64` for `m_k` (`m_64 < 2^64`).
//!
//! `sobol_point_u64(n, out)`: `out[j]` = the XOR of `v_k` over the bits `k - 1` of `n`
//! that are set (`k = 1` for the lowest bit of `n`). This is the natural order of the
//! index (not the Gray-code order). Compute the 64 direction numbers of a coordinate into
//! a local `[u64; 64]` array (no allocation).
//!
//! `sobol_point(n, out)`: the same check; `out[j]` =
//! `crate::exact::unit_from_fixed(x_j)`, with `x_j` the value of `sobol_point_u64` (compute
//! one coordinate at a time; do not allocate).
//!
//! The first `2^m` points of coordinates `0 .. s-1` are a `(t, m, s)`-net in base 2 with
//! `t = sum over j = 1 .. s-1 of (degree of coordinate j - 1)` (route P).
