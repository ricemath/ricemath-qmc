//! Sobol points in base 2 with the direction numbers of this crate.
//!
//! Design point Q8 (`PLAN.md`). Coordinate 0 is the van der Corput sequence. Each later
//! coordinate uses the next primitive polynomial over GF(2) and the initial numbers in the
//! generated table. The direction numbers are this crate's own and NOT those of Joe and
//! Kuo, so the points differ from other libraries except in coordinate 0. Index `n` is the
//! natural order (not Gray code). The first `2^m` points of the first `s` coordinates are
//! a `(t, m, s)`-net in base 2.
#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::{Error, check_out_len};
use crate::exact::unit_from_fixed;
use crate::float::Float;
use crate::halton::MAX_DIMENSION;

/// Direction numbers `v_1 .. v_64` of coordinate `j` (0-based).
///
/// `v_k = m_k << (64 - k)`, with `m_k` odd and below `2^k`. Coordinate 0 has `m_k = 1`.
/// Coordinate `j >= 1` reads `(s, p, init)` from the generated table (`init[0 .. s]` is
/// `m_1 .. m_s`) and, for `k = s + 1 .. 64`,
/// `m_k = m_(k-s) ^ (m_(k-s) << s) ^` the XOR of `m_(k-i) << i` over every `i` in
/// `1 .. s-1` whose bit `s - i` of `p` is set.
pub(crate) fn direction_numbers(j: usize) -> [u64; 64] {
    let mut m = [0_u64; 64];
    if j == 0 {
        m.fill(1);
    } else {
        let (degree, poly, init) = crate::sobol_table::SOBOL[j - 1];
        let s = usize::from(degree);
        for (index, &init_k) in init.iter().take(s).enumerate() {
            m[index] = u64::from(init_k);
        }
        for k in (s + 1)..=64 {
            let earlier = m[k - s - 1];
            // `m_(k-s) < 2^(k-s)`, so `m_(k-s) << s` stays below `2^k` and fits in `u64`.
            let mut value = earlier ^ (earlier << s);
            for i in 1..s {
                if (u32::from(poly) >> (s - i)) & 1 == 1 {
                    value ^= m[k - i - 1] << i;
                }
            }
            debug_assert_eq!(value & 1, 1);
            debug_assert!(k == 64 || value < (1_u64 << k));
            m[k - 1] = value;
        }
    }
    let mut v = [0_u64; 64];
    for (index, v_k) in v.iter_mut().enumerate() {
        *v_k = m[index] << (63 - index);
    }
    v
}

/// The fixed-point coordinate `j` of index `n`: XOR of `v_k` over the set bits of `n`.
fn coordinate(n: u64, j: usize) -> u64 {
    let v = direction_numbers(j);
    let mut x = 0_u64;
    let mut bits = n;
    let mut k = 0;
    while bits != 0 {
        if bits & 1 == 1 {
            x ^= v[k];
        }
        bits >>= 1;
        k += 1;
    }
    x
}

/// The Sobol point of index `n` as 64-bit fixed-point values (`x_j / 2^64`).
///
/// `out[j]` is the XOR of the direction numbers `v_k` of coordinate `j` over the bits of
/// `n` that are set (`k = 1` is the lowest bit). The direction numbers are this crate's
/// own (design point Q8) and NOT those of Joe and Kuo, so the points differ from other
/// libraries except in coordinate 0, which is the van der Corput sequence. The points are
/// in the natural order of `n`, not the Gray-code order.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// `out` is not changed then.
///
/// # Example
///
/// ```
/// use ricemath_qmc::sobol::sobol_point_u64;
/// let mut p = [0_u64; 1];
/// sobol_point_u64(1, &mut p).unwrap();
/// // Coordinate 0 of index 1 is the fraction 0.5.
/// assert_eq!(p[0], 1 << 63);
/// ```
pub fn sobol_point_u64(n: u64, out: &mut [u64]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    for (j, slot) in out.iter_mut().enumerate() {
        *slot = coordinate(n, j);
    }
    Ok(())
}

/// The Sobol point of index `n`, truncated to `T`.
///
/// Each coordinate is the fraction `x_j / 2^64` of [`sobol_point_u64`], truncated to the
/// largest value of `T` that is not above that fraction, so every coordinate is in
/// `[0, 1)`. The direction numbers are this crate's own and NOT those of Joe and Kuo, so
/// the points differ from other libraries except in coordinate 0 (the van der Corput
/// sequence). The points are in the natural order of `n`, not the Gray-code order.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// `out` is not changed then.
///
/// # Example
///
/// ```
/// use ricemath_qmc::sobol::sobol_point;
/// let mut p = [0.0_f64; 1];
/// sobol_point(1, &mut p).unwrap();
/// assert_eq!(p[0], 0.5);
/// ```
pub fn sobol_point<T: Float>(n: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    for (j, slot) in out.iter_mut().enumerate() {
        *slot = unit_from_fixed(coordinate(n, j));
    }
    Ok(())
}

/// A Sobol point from a reusable table, in the same natural order as [`sobol_point_u64`].
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an empty output or a dimension above the table's
/// active dimension. The output is unchanged on error; a shorter output selects a prefix.
pub fn sobol_point_u64_with<const D: usize>(
    table: &crate::sobol_table::SobolTable<D>,
    n: u64,
    out: &mut [u64],
) -> Result<(), Error> {
    check_out_len(out.len(), table.dim)?;
    for (slot, directions) in out.iter_mut().zip(&table.directions) {
        *slot = crate::sobol_table::coordinate(n, directions);
    }
    Ok(())
}

/// A table-based Sobol point, truncated to `T`, with the results of [`sobol_point`].
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an empty output or a dimension above the table's
/// active dimension, before changing the output. Shorter outputs select a prefix.
pub fn sobol_point_with<T: Float, const D: usize>(
    table: &crate::sobol_table::SobolTable<D>,
    n: u64,
    out: &mut [T],
) -> Result<(), Error> {
    check_out_len(out.len(), table.dim)?;
    for (slot, directions) in out.iter_mut().zip(&table.directions) {
        *slot = unit_from_fixed(crate::sobol_table::coordinate(n, directions));
    }
    Ok(())
}

/// Consecutive natural-order points `start..start + count`, in rows of the table dimension.
///
/// Uses a Gray-code recurrence in a cumulative direction basis: incrementing the index
/// flips one basis vector per coordinate. This preserves the existing natural-order API.
/// The first point is evaluated once; subsequent points cost one XOR per coordinate.
/// An empty batch is valid, including at `u64::MAX`.
///
/// # Errors
/// Checks `count * dim` overflow (`"count"`), exact output length ([`Error::LengthMismatch`]
/// `"out"`), then last-index overflow ([`Error::InvalidInput`] `"start"`). Errors leave
/// the output unchanged.
pub fn sobol_points_with<T: Float, const D: usize>(
    table: &crate::sobol_table::SobolTable<D>,
    start: u64,
    count: usize,
    out: &mut [T],
) -> Result<(), Error> {
    let expected = count.checked_mul(table.dim).ok_or(Error::InvalidInput {
        name: "count",
        reason: "count times dimension must fit in usize",
    })?;
    if out.len() != expected {
        return Err(Error::LengthMismatch {
            name: "out",
            expected,
            got: out.len(),
        });
    }
    if count == 0 {
        return Ok(());
    }
    let offset = u64::try_from(count - 1).map_err(|_| Error::InvalidInput {
        name: "start",
        reason: "the last index must fit in u64",
    })?;
    start.checked_add(offset).ok_or(Error::InvalidInput {
        name: "start",
        reason: "the last index must fit in u64",
    })?;
    let mut state = [0_u64; D];
    for (slot, directions) in state.iter_mut().zip(&table.directions).take(table.dim) {
        *slot = crate::sobol_table::coordinate(start, directions);
    }
    let mut n = start;
    for (row_number, row) in out.chunks_exact_mut(table.dim).enumerate() {
        if row_number != 0 {
            let bit = n.trailing_ones() as usize;
            for (slot, directions) in state.iter_mut().zip(&table.directions).take(table.dim) {
                if let Some(direction) = directions.get(bit) {
                    *slot ^= direction;
                }
            }
            n += 1;
        }
        for (slot, value) in row.iter_mut().zip(&state) {
            *slot = unit_from_fixed(*value);
        }
    }
    Ok(())
}
