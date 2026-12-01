//! Rank-1 lattice rules: the points `frac(n g / N)`, the Korobov generating vector, and the
//! random shift.
//!
//! Status: planned. Row `RANK-1-LATTICE-AND-KOROBOV` writes this module and its test file
//! `tests/lattice.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn lattice_point<T: Float>(n: u64, n_points: u64, generator: &[u64], out: &mut [T]) -> Result<(), Error>
//! pub fn korobov_generator(a: u64, n_points: u64, out: &mut [u64]) -> Result<(), Error>
//! pub fn shifted_lattice_point<T: Float>(n: u64, n_points: u64, generator: &[u64], shift: &[T], out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/lattice.yaml` | `lattice_point` | `points.tsv lattice_point` |
//! | `spec/korobov.yaml` | `korobov_generator` | `integers.tsv korobov_generator` |
//! | `spec/shifted_lattice.yaml` | `shifted_lattice_point` | `points.tsv shifted_lattice_point` |
//!
//! Method (design point Q6 of `PLAN.md`; the fixture rows are exact, so follow it exactly).
//! Write `N` for `n_points`. All products are formed in `u128`, so nothing overflows.
//!
//! `lattice_point`: input checks in this order: `N >= 1`, else
//! `Error::InvalidInput { name: "n_points", .. }`; `out.len() >= 1`, else `InvalidInput`
//! `"out"`; `generator.len() == out.len()`, else
//! `Error::LengthMismatch { name: "generator", expected: out.len(), got: generator.len() }`.
//! Then `out[j] = truncate_ratio(((n mod N) * (g_j mod N)) mod N, N)` with
//! `crate::exact::truncate_ratio`. Any `n` is allowed: the point set has period `N`.
//!
//! `korobov_generator(a, N, out)`: `N >= 1`, else `InvalidInput` `"n_points"`. Then
//! `out[j] = a^j mod N` for `j = 0 .. out.len()-1` (`out[0] = 1 mod N`), each step one
//! multiplication modulo `N` in `u128`. An empty `out` is allowed.
//!
//! `shifted_lattice_point`: the checks of `lattice_point`, then
//! `shift.len() == out.len()` (else `LengthMismatch { name: "shift", .. }`), then each
//! `shift[j]` is finite and `0 <= shift[j] < 1` (else `InvalidInput` `"shift"`; `-0.0` is
//! 0). The shift is first made a 64-bit fixed-point value
//! `D_j = floor(shift[j] * 2^64)` (exact: `(shift[j].to_f64() * 2^64) as u64`; the bits of
//! a shift below `2^-64` are dropped). With `r_j = ((n mod N) * (g_j mod N)) mod N` and
//! `M = N * 2^64` (fits in `u128`): `num = (r_j * 2^64 + D_j * N) mod M`, formed without
//! overflow as `a = r_j * 2^64`, `b = D_j * N` (both below `M`), `num = a + b` when
//! `a < M - b`, else `a - (M - b)`. Then `out[j] = truncate_ratio(num, M)`: the exact value
//! of `frac(n g_j / N + D_j / 2^64)`, truncated.
