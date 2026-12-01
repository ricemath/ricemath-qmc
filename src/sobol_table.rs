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
#[derive(Debug)]
pub struct SobolTable<const D: usize> {
    pub(crate) directions: [[u64; 64]; D],
    pub(crate) dim: usize,
}
impl<const D: usize> SobolTable<D> {
    /// Derive the first `dim` coordinates once in caller-owned storage.
    ///
    /// # Errors
    /// Returns [`Error::InvalidInput`] `"dim"` for zero, above [`MAX_DIMENSION`],
    /// or above the array capacity `D`.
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
/// XOR the directions selected by the index bits in the supplied basis.
pub(crate) fn coordinate(n: u64, directions: &[u64; 64]) -> u64 {
    directions.iter().enumerate().fold(
        0,
        |x, (bit, v)| {
            if n & (1_u64 << bit) != 0 { x ^ v } else { x }
        },
    )
}
