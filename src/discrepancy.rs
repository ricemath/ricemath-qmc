//! The squares of the L2-star discrepancy (Warnock formula) and of the centered L2
//! discrepancy of a point set.
//!
//! Status: planned. Row `L2-STAR-AND-CENTERED-DISCREPANCY` writes this module and its test
//! file `tests/discrepancy.rs`, and sets `status: implemented` in the spec files named
//! below. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn l2_star_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error>
//! pub fn centered_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/l2_star_discrepancy.yaml` | `l2_star_discrepancy_squared` | `discrepancy.tsv l2_star_discrepancy_squared` |
//! | `spec/centered_discrepancy.yaml` | `centered_discrepancy_squared` | `discrepancy.tsv centered_discrepancy_squared` |
//!
//! `points` holds `n` points of dimension `dim`, point `i` in `points[i * dim .. (i + 1) *
//! dim]`. Input checks in this order (write a private helper in this file):
//! `dim >= 1`, else `Error::InvalidInput { name: "dim", .. }`; `points.len()` is at least
//! `dim` and a multiple of `dim`, else `InvalidInput` `"points"`; each coordinate is not NaN
//! and `0 <= x <= 1`, else `InvalidInput` `"points"`.
//!
//! Method (design point Q9 of `PLAN.md`; the tolerance factors of the fixture rows were
//! measured for this order of operations, so keep it). All arithmetic in `T`; `n` is
//! `T::from_u64(n as u64)`; constants are `T::from_f64` of the `f64` value.
//!
//! ```text
//! t1 = c^dim       (repeated multiplication from 1: c = 1/3 for L2-star, 13/12 centered)
//! c1 = (1/2)^(dim-1) for L2-star (repeated multiplication from 1), 2 for centered
//! s1 = sum over i in order of (product over k in order of f(x_ik))
//! s2 = sum over i in order, then over j in order, of (product over k of g(x_ik, x_jk))
//! result = (t1 - c1 * s1 / n) + s2 / (n * n)
//! ```
//!
//! L2-star: `f(x) = 1 - x * x`, `g(a, b) = 1 - max(a, b)`.
//! Centered: with `u = |x - 1/2|`: `f(x) = 1 + u * (1/2) - u * u * (1/2)`;
//! `g(a, b) = 1 + |a - 1/2| * (1/2) + |b - 1/2| * (1/2) - |a - b| * (1/2)`
//! (evaluated from the left). The double sum is the full sum over all ordered pairs
//! `(i, j)`, not the half sum. The work is `n * n * dim` products: the function has no
//! limit on `n`, its doc says so.
