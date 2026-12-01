//! Sobol points with nested uniform scrambling in base 2.
//!
//! Row `OWEN-SCRAMBLED-SOBOL`; replay and property tests are in `tests/owen_sobol.rs`.
//! The spec file below holds the formula, the input rules, the citations and the routes.
//!
//! Signature:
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

use crate::error::{Error, check_out_len};
use crate::float::Float;
use crate::halton::MAX_DIMENSION;

/// The Sobol point of index `n` with nested uniform scrambling of each coordinate.
///
/// Coordinate `j` of the Sobol point of [`sobol_point_u64`](crate::sobol::sobol_point_u64)
/// (the direction numbers of this crate, NOT those of Joe and Kuo) is scrambled with
/// [`owen_scramble_u64`](crate::owen::owen_scramble_u64) and then truncated to `T`, so
/// every coordinate is in `[0, 1)`. The seed of coordinate `j` is
/// [`dimension_seed`](crate::hash::dimension_seed)`(seed, j)`, so the point is fixed bit
/// for bit by `n`, `seed` and `out.len()`.
///
/// The scrambling keeps the net property: the first `2^m` scrambled points of the first
/// `s` coordinates are a `(t, m, s)`-net in base 2 with the `t` of the unscrambled points.
///
/// The function uses a stack array of [`MAX_DIMENSION`] `u64` values (8000 bytes) and
/// does not allocate. It is not a cryptographic generator.
///
/// # Usage
///
/// Use this for multidimensional Sobol points with nested scrambling; use
/// [`crate::sobol_point`] for unscrambled points. `n` is any zero-based `u64`
/// index, `seed` is any `u64` key, and `out.len()` is the dimension (`1..=1000`).
/// Coordinates are dimensionless in `[0, 1)` for `f32` and `f64`.
/// Keep the seed fixed across points. These direction numbers are the crate's
/// own, with high-dimensional quality not tuned; they are not Joe-Kuo numbers.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::owen_sobol_point;
/// let mut p = [0.0_f64; 3];
/// owen_sobol_point(1, 5, &mut p).unwrap();
/// // Every coordinate is in the half-open unit interval.
/// assert!(p.iter().all(|y| (0.0..1.0).contains(y)));
/// ```
///
/// # See also
///
/// - [`sobol_point`](crate::sobol_point): the unscrambled point.
/// - [`owen_van_der_corput`](crate::owen_van_der_corput): a one-dimensional scrambled sequence.
/// - [`scrambled_halton_point`](crate::scrambled_halton_point): affine scrambling in prime bases.
pub fn owen_sobol_point<T: Float>(n: u64, seed: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    let mut buffer = [0_u64; MAX_DIMENSION];
    // The check above gives `out.len() <= MAX_DIMENSION`.
    let (x, _) = buffer.split_at_mut(out.len());
    crate::sobol::sobol_point_u64(n, x)?;
    for (j, (slot, &x_j)) in out.iter_mut().zip(x.iter()).enumerate() {
        let scrambled = crate::owen::owen_scramble_u64(x_j, crate::hash::dimension_seed(seed, j));
        *slot = crate::exact::unit_from_fixed(scrambled);
    }
    Ok(())
}
