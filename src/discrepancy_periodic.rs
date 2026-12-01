//! The squares of the wrap-around L2 discrepancy and of the mixture discrepancy of a point
//! set.
//!
//! Status: planned. Row `WRAP-AROUND-AND-MIXTURE-DISCREPANCY` writes this module and its
//! test file `tests/discrepancy_periodic.rs`, and sets `status: implemented` in the spec
//! files named below. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn wrap_around_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error>
//! pub fn mixture_discrepancy_squared<T: Float>(points: &[T], dim: usize) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/wrap_around_discrepancy.yaml` | `wrap_around_discrepancy_squared` | `discrepancy.tsv wrap_around_discrepancy_squared` |
//! | `spec/mixture_discrepancy.yaml` | `mixture_discrepancy_squared` | `discrepancy.tsv mixture_discrepancy_squared` |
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
//! wrap-around: t1 = -(4/3)^dim (repeated multiplication from 1, then the sign)
//!              s2 = sum over i in order, then over j in order, of (product over k of
//!                   (3/2 - d * (1 - d))), d = |x_ik - x_jk|
//!              result = (t1 - 0) + s2 / (n * n)
//! mixture:     t1 = (19/12)^dim (repeated multiplication from 1)
//!              s1 = sum over i of (product over k of (5/3 - u * (1/4) - u * u * (1/4))),
//!                   u = |x_ik - 1/2|
//!              s2 = sum over i, then j, of (product over k of (15/8 - |a - 1/2| * (1/4)
//!                   - |b - 1/2| * (1/4) - d * (3/4) + d * d * (1/2))), a = x_ik, b = x_jk,
//!                   d = |a - b| (evaluated from the left)
//!              result = (t1 - 2 * s1 / n) + s2 / (n * n)
//! ```
//!
//! The double sum is the full sum over all ordered pairs `(i, j)`. The work is
//! `n * n * dim` products: the function has no limit on `n`, its doc says so.
