//! Caller-owned, reusable Sobol directions, without allocation.
use crate::{Error, MAX_DIMENSION};
#[path = "generated/sobol.rs"]
#[rustfmt::skip]
mod generated;
pub(crate) use generated::SOBOL;
/// Direction vectors for up to `D` coordinates, of which `dim` are active.
///
/// A const-generic array gives the caller control over storage size without allocation
/// or a borrowed buffer's lifetime. Use `SobolTable::<16>::new(16)` for sixteen dimensions.
/// Construction derives the directions once. The table stores their cumulative XORs
/// `w_k = v_0 ^ ... ^ v_k`, a Gray-code basis that permits one XOR per coordinate on
/// each increment while preserving the natural index order of the original functions.
/// The crate's own polynomial parameters are used, with no Joe-Kuo data.
/// The active dimension `dim` is in the range `1..=min(D, 1000)`.
#[derive(Debug)]
pub struct SobolTable<const D: usize> {
    pub(crate) directions: [[u64; 64]; D],
    pub(crate) dim: usize,
}
impl<const D: usize> SobolTable<D> {
    /// Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol
    /// points and want to save time.
    ///
    /// Derive the first `dim` coordinates once in caller-owned storage.
    ///
    /// # Usage
    ///
    /// Use to derive directions once for repeated calls to [`crate::sobol_point_with`],
    /// [`crate::sobol_point_u64_with`] or [`crate::sobol_points_with`]. Use [`crate::sobol_point`]
    /// for a point without a reusable table.
    /// `dim` is the active coordinate count, from 1 through `min(D, 1000)`.
    /// `D` is the compile-time storage capacity; unused capacity still occupies storage.
    /// Zero active dimensions are invalid. Later point calls may select a nonempty prefix;
    /// batches always use the full active dimension, not the capacity.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidInput`] `"dim"` for zero, above [`MAX_DIMENSION`],
    /// or above the array capacity `D`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_qmc::sobol_table::SobolTable;
    /// use ricemath_qmc::sobol_point_with;
    /// let table = SobolTable::<4>::new(2).unwrap();
    /// let mut point = [0.0_f64; 2];
    /// sobol_point_with(&table, 0, &mut point).unwrap();
    /// assert_eq!(point, [0.0, 0.0]);
    /// ```
    ///
    /// # How it fits
    ///
    /// Make the table once. Then call [`sobol_point_with`](crate::sobol_point_with),
    /// [`sobol_point_u64_with`](crate::sobol_point_u64_with) or
    /// [`sobol_points_with`](crate::sobol_points_with) many times. For background, see [Sobol
    /// sequence](https://en.wikipedia.org/wiki/Sobol_sequence).
    ///
    /// # See also
    ///
    /// - [`sobol_point_with`](crate::sobol_point_with): one float point from the table.
    /// - [`sobol_point_u64_with`](crate::sobol_point_u64_with): one fixed-point point.
    /// - [`sobol_points_with`](crate::sobol_points_with): consecutive float points.
    ///
    /// The accepted `dim` range is `1..=min(D, 1000)`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/sobol.md#sobol_table_new`.
    pub fn new(dim: usize) -> Result<Self, Error> {
        if dim == 0 || dim > MAX_DIMENSION || dim > D {
            return Err(Error::InvalidInput {
                name: "dim",
                reason: "must be 1 to the maximum dimension and fit the capacity",
            });
        }
        let mut directions = [[0; 64]; D];
        for (j, row) in directions.iter_mut().take(dim).enumerate() {
            let mut prefix = 0;
            for (slot, value) in row.iter_mut().zip(crate::sobol::direction_numbers(j)) {
                prefix ^= value;
                *slot = prefix;
            }
        }
        Ok(Self { directions, dim })
    }
}
