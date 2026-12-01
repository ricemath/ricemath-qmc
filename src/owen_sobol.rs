//! Sobol points with nested uniform scrambling in base 2.
//!
//! Status: planned. Row `OWEN-SCRAMBLED-SOBOL` writes this module and its test file
//! `tests/owen_sobol.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet. The row needs the rows `SOBOL-OWN-DIRECTION-NUMBERS`
//! and `OWEN-SCRAMBLING-BASE-2`.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn owen_sobol_point<T: Float>(n: u64, seed: u64, out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/owen_sobol.yaml` | `owen_sobol_point` | `points.tsv owen_sobol_point` |
//!
//! Method (design points Q7 and Q8 of `PLAN.md`; the fixture rows are exact). Input check:
//! `crate::error::check_out_len(out.len(), crate::halton::MAX_DIMENSION)`. Then compute the
//! Sobol point of index `n` with `crate::sobol::sobol_point_u64` into a local
//! `[u64; MAX_DIMENSION]` array (no allocation), and set
//! `out[j] = crate::exact::unit_from_fixed(crate::owen::owen_scramble_u64(x_j,
//! crate::hash::dimension_seed(seed, j)))`.
//!
//! The nested scrambling keeps the net property: the first `2^m` scrambled points of
//! coordinates `0 .. s-1` are a `(t, m, s)`-net with the `t` of the unscrambled points.
