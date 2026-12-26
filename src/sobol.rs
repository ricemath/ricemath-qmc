//! Sobol points in base 2 with the direction numbers of this crate.
//!
//! Design point Q8 (`PLAN.md`). Coordinate 0 is the van der Corput sequence. Each later
//! coordinate uses the next primitive polynomial over GF(2) and the initial numbers in the
//! generated table. The direction numbers are this crate's own and NOT those of Joe and
//! Kuo, so the points differ from other libraries except in coordinate 0. Index `n` is the
//! natural order (not Gray code). The first `2^m` points of the first `s` coordinates are
//! a `(t, m, s)`-net in base 2.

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
    debug_assert!(j < MAX_DIMENSION);
    let mut m = [0_u64; 64];
    if j == 0 {
        m.fill(1);
    } else {
        // Every caller validates the dimension before requesting directions.
        let Some(&(degree, poly, init)) = crate::sobol_table::SOBOL.get(j - 1) else {
            return m;
        };
        let s = usize::from(degree);
        for (slot, &init_k) in m.iter_mut().zip(init.iter()).take(s) {
            *slot = u64::from(init_k);
        }
        for k in (s + 1)..=64 {
            // The generated degree is 1..=13; all recurrence indices are below k <= 64.
            let earlier = m.get(k - s - 1).copied().unwrap_or_default();
            // `m_(k-s) < 2^(k-s)`, so `m_(k-s) << s` stays below `2^k` and fits in `u64`.
            let mut value = earlier ^ (earlier << s);
            for i in 1..s {
                if (u32::from(poly) >> (s - i)) & 1 == 1 {
                    value ^= m.get(k - i - 1).copied().unwrap_or_default() << i;
                }
            }
            debug_assert_eq!(value & 1, 1);
            debug_assert!(k == 64 || value < (1_u64 << k));
            if let Some(slot) = m.get_mut(k - 1) {
                *slot = value;
            }
        }
    }
    let mut v = [0_u64; 64];
    for (index, (v_k, m_k)) in v.iter_mut().zip(m).enumerate() {
        *v_k = m_k << (63 - index);
    }
    v
}

/// XOR the directions selected by the index bits in the supplied basis.
fn coordinate(n: u64, directions: &[u64; 64]) -> u64 {
    let mut x = 0;
    let mut bits = n;
    while bits != 0 {
        // Nonzero bits have a trailing-zero count in 0..64.
        x ^= directions
            .get(bits.trailing_zeros() as usize)
            .copied()
            .unwrap_or_default();
        bits &= bits - 1;
    }
    x
}

/// Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.
///
/// The Sobol point of index `n` as 64-bit fixed-point values (`x_j / 2^64`).
///
/// `out[j]` is the XOR of the direction numbers `v_k` of coordinate `j` over the bits of
/// `n` that are set (`k = 1` is the lowest bit). The direction numbers are this crate's
/// own (design point Q8) and NOT those of Joe and Kuo, so the points differ from other
/// libraries except in coordinate 0, which is the van der Corput sequence. The points are
/// in the natural order of `n`, not the Gray-code order.
///
/// # Usage
///
/// Use to retain all 64 fixed-point bits per coordinate; use [`sobol_point`] for floats
/// or [`sobol_point_u64_with`] to reuse precomputed directions across calls.
/// `n` is any zero-based `u64` index in natural order; `out.len()` is 1 through 1000.
/// Each output integer is a numerator in units of `2^-64`, not a unitless float; the
/// fraction it represents is in the range `[0, 1)`.
/// Index zero gives the origin. Do not substitute a Gray-code index when comparing calls;
/// these direction numbers differ from other libraries and are not tuned in high dimension.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::sobol_point_u64;
/// let mut p = [0_u64; 1];
/// sobol_point_u64(1, &mut p).unwrap();
/// // Coordinate 0 of index 1 is the fraction 0.5.
/// assert_eq!(p[0], 1 << 63);
/// ```
///
/// # How it fits
///
/// Use [`sobol_point`] to get floats and [`sobol_point_u64_with`] to reuse a table.
/// [`unit_from_u64`](crate::unit_from_u64) converts each number to a float. For background, see
/// [Sobol sequence](https://en.wikipedia.org/wiki/Sobol_sequence).
///
/// # See also
///
/// - [`sobol_point`]: float coordinates.
/// - [`sobol_point_u64_with`]: reusable directions.
/// - [`unit_from_u64`](crate::unit_from_u64): fixed-point conversion.
///
/// # References
///
/// - Method: `docs/methods/sobol.md#sobol_point_u64`.
/// - `sobol1967` (algorithm), locator missing, read: none.
/// - `bratley1988` (algorithm), locator missing, read: none.
/// - Gap: formula and recurrence are published in works that nobody read; no full derivation written.
pub fn sobol_point_u64(n: u64, out: &mut [u64]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    for (j, slot) in out.iter_mut().enumerate() {
        *slot = coordinate(n, &direction_numbers(j));
    }
    Ok(())
}

/// Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to
/// 1000 settings.
///
/// The Sobol point of index `n`, truncated to `T`.
///
/// Each coordinate is the fraction `x_j / 2^64` of [`sobol_point_u64`], truncated to the
/// largest value of `T` that is not above that fraction, so every coordinate is in
/// `[0, 1)`. The direction numbers are this crate's own and NOT those of Joe and Kuo, so
/// the points differ from other libraries except in coordinate 0 (the van der Corput
/// sequence). The points are in the natural order of `n`, not the Gray-code order.
///
/// # Usage
///
/// Use for unitless Sobol coordinates in `[0, 1)`; use [`sobol_point_u64`] for all 64 bits
/// or [`sobol_point_with`] to reuse precomputed directions.
/// `n` is any zero-based `u64` index in natural order; `out.len()` is 1 through 1000.
/// Choose the slice's `f64` type for more precision than `f32`; both truncate downward.
/// Index zero gives the origin. Do not expect Gray-code order or another library's points;
/// this crate's direction numbers are not tuned in high dimension.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"out"` when `out.len()` is 0 or above [`MAX_DIMENSION`].
/// `out` is not changed then.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::sobol_point;
/// let mut p = [0.0_f64; 1];
/// sobol_point(1, &mut p).unwrap();
/// assert_eq!(p[0], 0.5);
/// ```
///
/// # How it fits
///
/// Use [`sobol_point_with`] or [`sobol_points_with`] to save time,
/// [`owen_sobol_point`](crate::owen_sobol_point) to scramble and [`sobol_point_u64`] for the exact
/// bits. For background, see [Sobol sequence](https://en.wikipedia.org/wiki/Sobol_sequence).
///
/// # See also
///
/// - [`sobol_point_u64`]: fixed-point coordinates.
/// - [`sobol_point_with`]: reusable directions.
/// - [`owen_sobol_point`](crate::owen_sobol_point): nested scrambling.
///
/// # References
///
/// - Same method as `sobol_point_u64`.
/// - Gap: same as `sobol_point_u64`, which is a gap.
pub fn sobol_point<T: Float>(n: u64, out: &mut [T]) -> Result<(), Error> {
    check_out_len(out.len(), MAX_DIMENSION)?;
    for (j, slot) in out.iter_mut().enumerate() {
        *slot = unit_from_fixed(coordinate(n, &direction_numbers(j)));
    }
    Ok(())
}

/// Interlace the bits of `parts` from the top and keep the top 64 bits.
///
/// Bit `b` (0 = most significant) of part `i` goes to bit `alpha * b + i` of the result,
/// where `alpha` is the number of parts in use: the first `components` of `parts`.
fn interlace(parts: &[u64; 4], components: usize) -> u64 {
    (0..64_u32)
        .flat_map(|b| {
            parts
                .iter()
                .take(components)
                .map(move |part| (part >> (63 - b)) & 1)
        })
        .take(64)
        .fold(0, |value, bit| (value << 1) | bit)
}

/// The number of components of `alpha`, after the checks of both interlaced functions.
fn check_interlaced(alpha: u32, len: usize) -> Result<usize, Error> {
    let components = match alpha {
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        _ => {
            return Err(Error::InvalidInput {
                name: "alpha",
                reason: "the interlacing factor must be 1 to 4",
            });
        }
    };
    check_out_len(len, MAX_DIMENSION / components)?;
    Ok(components)
}

/// Output coordinate `j` of the interlaced point, from `components` Sobol coordinates.
fn interlaced_coordinate(n: u64, j: usize, components: usize) -> u64 {
    let mut parts = [0_u64; 4];
    for (i, part) in parts.iter_mut().take(components).enumerate() {
        *part = coordinate(n, &direction_numbers(j * components + i));
    }
    interlace(&parts, components)
}

/// The digit-interlaced Sobol point of index `n` as 64-bit fixed-point values.
///
/// Output coordinate `j` takes the Sobol coordinates `j * alpha` to
/// `j * alpha + alpha - 1` of point `n` ([`sobol_point_u64`], design point Q8) and
/// interlaces their bits from the top: bit `b` (0 = most significant) of component `i`
/// goes to bit `alpha * b + i`. The top 64 bits are kept. `alpha = 1` gives the Sobol
/// point itself.
///
/// For `alpha = 2`, output coordinate 0 puts one point of the first `2^(2m)` points in each
/// of `2^(2m)` equal intervals (tested for `m = 1..4`), because Sobol coordinates 0 and 1
/// form a `(0, 2m, 2)`-net. This property is NOT claimed for the other output coordinates,
/// nor is any higher-order convergence rate claimed.
///
/// # Usage
///
/// Use for higher-order digital nets by digit interlacing; use [`interlaced_sobol_point`]
/// for floats. `alpha` is 1 to 4 and `out.len() * alpha` is at most [`MAX_DIMENSION`].
/// Each output is a numerator in units of `2^-64`.
///
/// # Errors
///
/// Checked in this order; `out` is not changed on an error.
/// - [`Error::InvalidInput`] `"alpha"` when `alpha` is 0 or above 4.
/// - [`Error::InvalidInput`] `"out"` when `out` is empty or `out.len() * alpha` is above
///   [`MAX_DIMENSION`].
///
/// # Examples
///
/// ```
/// use ricemath_qmc::sobol::interlaced_sobol_point_u64;
/// let mut p = [0_u64; 1];
/// interlaced_sobol_point_u64(1, 2, &mut p).unwrap();
/// // Both components of index 1 are 0.5: the two top bits are set.
/// assert_eq!(p[0], 3 << 62);
/// ```
///
/// # See also
///
/// - [`interlaced_sobol_point`]: float coordinates.
/// - [`sobol_point_u64`]: no interlacing.
///
/// Each value is a numerator in units of `2^-64`; the fraction it represents is in the
/// range `[0, 1)`.
///
/// # References
///
/// - Method: `docs/methods/sobol.md#interlaced_sobol_point_u64`.
pub fn interlaced_sobol_point_u64(n: u64, alpha: u32, out: &mut [u64]) -> Result<(), Error> {
    let components = check_interlaced(alpha, out.len())?;
    for (j, slot) in out.iter_mut().enumerate() {
        *slot = interlaced_coordinate(n, j, components);
    }
    Ok(())
}

/// The digit-interlaced Sobol point of index `n`, truncated to `T`.
///
/// Each coordinate is [`unit_from_u64`](crate::unit_from_u64) of the value of
/// [`interlaced_sobol_point_u64`], so it is in `[0, 1)`. As there, the interval property
/// of `alpha = 2` holds for output coordinate 0 only and is not claimed for the others.
///
/// # Usage
///
/// Use for unitless interlaced coordinates; use [`interlaced_sobol_point_u64`] for all
/// 64 bits. `alpha` is 1 to 4 and `out.len() * alpha` is at most [`MAX_DIMENSION`].
///
/// # Errors
///
/// Checked in this order; `out` is not changed on an error.
/// - [`Error::InvalidInput`] `"alpha"` when `alpha` is 0 or above 4.
/// - [`Error::InvalidInput`] `"out"` when `out` is empty or `out.len() * alpha` is above
///   [`MAX_DIMENSION`].
///
/// # Examples
///
/// ```
/// use ricemath_qmc::sobol::interlaced_sobol_point;
/// let mut p = [0.0_f64; 1];
/// interlaced_sobol_point(1, 2, &mut p).unwrap();
/// assert_eq!(p[0], 0.75);
/// ```
///
/// # See also
///
/// - [`interlaced_sobol_point_u64`]: fixed-point coordinates.
/// - [`sobol_point`]: no interlacing.
///
/// Both float types are accepted; `f32` keeps fewer bits of each coordinate than `f64`.
///
/// # References
///
/// - Same method as `interlaced_sobol_point_u64`.
pub fn interlaced_sobol_point<T: Float>(n: u64, alpha: u32, out: &mut [T]) -> Result<(), Error> {
    let components = check_interlaced(alpha, out.len())?;
    for (j, slot) in out.iter_mut().enumerate() {
        *slot = unit_from_fixed(interlaced_coordinate(n, j, components));
    }
    Ok(())
}

/// Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it
/// when you want bits and speed.
///
/// A Sobol point from a reusable table, in the same natural order as [`sobol_point_u64`].
///
/// # Usage
///
/// Use for repeated fixed-point evaluations with one [`crate::sobol_table::SobolTable`];
/// use [`sobol_point_u64`] for a single call without a table or [`sobol_point_with`] for floats.
/// `n` is any zero-based `u64` index in natural order; index zero gives the origin.
/// `out.len()` must be from 1 through the table's active dimension (at most 1000).
/// A shorter slice selects the first coordinates, not a smaller table capacity.
/// Each output is a numerator in units of `2^-64`; do not use it as an unscaled float.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an empty output or a dimension above the table's
/// active dimension. The output is unchanged on error; a shorter output selects a prefix.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::{sobol_point_u64_with, sobol_point_u64};
/// use ricemath_qmc::sobol_table::SobolTable;
/// let table = SobolTable::<2>::new(2).unwrap();
/// let mut cached = [0_u64; 2];
/// let mut direct = [0_u64; 2];
/// sobol_point_u64_with(&table, 5, &mut cached).unwrap();
/// sobol_point_u64(5, &mut direct).unwrap();
/// assert_eq!(cached, direct);
/// ```
///
/// # How it fits
///
/// Make the table with [`SobolTable::new`](crate::sobol_table::SobolTable::new). Use
/// [`sobol_point_with`] for floats. For background, see [Sobol
/// sequence](https://en.wikipedia.org/wiki/Sobol_sequence).
///
/// # See also
///
/// - [`sobol_point_u64`]: no reusable table.
/// - [`sobol_point_with`]: float coordinates.
/// - [`sobol_points_with`]: consecutive float points.
///
/// Each value is a numerator in units of `2^-64`; the fraction it represents is in the
/// range `[0, 1)`.
///
/// # References
///
/// - Method: `docs/methods/sobol.md#sobol_point_u64_with`.
pub fn sobol_point_u64_with<const D: usize>(
    table: &crate::sobol_table::SobolTable<D>,
    n: u64,
    out: &mut [u64],
) -> Result<(), Error> {
    check_out_len(out.len(), table.dim)?;
    for (slot, directions) in out.iter_mut().zip(&table.directions) {
        *slot = coordinate(n ^ (n >> 1), directions);
    }
    Ok(())
}

/// Fills one Sobol point as floats, with a table that you made before. Use it when you make many
/// points and want to save time.
///
/// A table-based Sobol point, truncated to `T`, with the results of [`sobol_point`].
///
/// # Usage
///
/// Use for repeated float points with one [`crate::sobol_table::SobolTable`]; use
/// [`sobol_point`] without a table or [`sobol_points_with`] for consecutive points.
/// `n` is any zero-based `u64` index in natural order; index zero gives the origin.
/// `out.len()` is from 1 through the table's active dimension (at most 1000).
/// A shorter slice selects a coordinate prefix; an empty slice is invalid.
/// Coordinates are unitless in `[0, 1)`; choose `f64` for more precision than `f32`.
/// Both types truncate downward, rather than round to nearest.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an empty output or a dimension above the table's
/// active dimension, before changing the output. Shorter outputs select a prefix.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::{sobol_point_with, sobol_point};
/// use ricemath_qmc::sobol_table::SobolTable;
/// let table = SobolTable::<2>::new(2).unwrap();
/// let mut cached = [0.0_f64; 2];
/// let mut direct = [0.0_f64; 2];
/// sobol_point_with(&table, 5, &mut cached).unwrap();
/// sobol_point(5, &mut direct).unwrap();
/// assert_eq!(cached, direct);
/// ```
///
/// # How it fits
///
/// Make the table with [`SobolTable::new`](crate::sobol_table::SobolTable::new). Use
/// [`sobol_points_with`] for a block and [`sobol_point_u64_with`] for fixed-point numbers. For
/// background, see [Sobol sequence](https://en.wikipedia.org/wiki/Sobol_sequence).
///
/// # See also
///
/// - [`sobol_point`]: no reusable table.
/// - [`sobol_point_u64_with`]: fixed-point coordinates.
/// - [`sobol_points_with`]: consecutive float points.
///
/// # References
///
/// - Same method as `sobol_point_u64_with`.
pub fn sobol_point_with<T: Float, const D: usize>(
    table: &crate::sobol_table::SobolTable<D>,
    n: u64,
    out: &mut [T],
) -> Result<(), Error> {
    check_out_len(out.len(), table.dim)?;
    for (slot, directions) in out.iter_mut().zip(&table.directions) {
        *slot = unit_from_fixed(coordinate(n ^ (n >> 1), directions));
    }
    Ok(())
}

/// Fills a block of Sobol points in a row, with a table that you made before. Use it when you need
/// many points at one time.
///
/// Consecutive natural-order points `start..start + count`, in rows of the table dimension.
///
/// Uses a Gray-code recurrence in a cumulative direction basis: incrementing the index
/// flips one basis vector per coordinate. This preserves the existing natural-order API.
/// The first point is evaluated once; subsequent points cost one XOR per coordinate.
/// An empty batch is valid, including at `u64::MAX`.
///
/// # Usage
///
/// Use to fill consecutive points while reusing a [`crate::sobol_table::SobolTable`];
/// use [`sobol_point_with`] for one index or a prefix of the active coordinates.
/// `start` is a zero-based `u64` index and `count` is the number of points, not coordinates.
/// `out.len()` must equal `count * dim`, where `dim` is the table's active dimension.
/// Rows contain all `dim` coordinates in natural index order; the last index must fit `u64`.
/// Coordinates are unitless in `[0, 1)`, truncated to the slice's `f32` or `f64` type.
/// A zero count needs an empty slice and is valid even at `start = u64::MAX`.
///
/// # Errors
///
/// Checks these conditions in order; errors leave `out` unchanged.
/// - [`Error::InvalidInput`] `"count"` if `count * dim` overflows `usize`.
/// - [`Error::LengthMismatch`] `"out"` if the slice length is not `count * dim`.
/// - [`Error::InvalidInput`] `"start"` if the last index `start + count - 1` cannot
///   fit in `u64` (including when `count - 1` cannot fit).
///
/// # Examples
///
/// ```
/// use ricemath_qmc::{sobol_points_with, sobol_point_with};
/// use ricemath_qmc::sobol_table::SobolTable;
/// let table = SobolTable::<2>::new(2).unwrap();
/// let mut points = [0.0_f64; 8]; // Four rows, two coordinates per row.
/// sobol_points_with(&table, 3, 4, &mut points).unwrap();
/// for (index, row) in (3..7).zip(points.chunks_exact(2)) {
///     let mut single = [0.0_f64; 2];
///     sobol_point_with(&table, index, &mut single).unwrap();
///     assert_eq!(row, single);
/// }
/// ```
///
/// # How it fits
///
/// Make the table with [`SobolTable::new`](crate::sobol_table::SobolTable::new). Use
/// [`sobol_point_with`] for one point. The block layout fits
/// [`l2_star_discrepancy_squared`](crate::l2_star_discrepancy_squared). For background, see [Sobol
/// sequence](https://en.wikipedia.org/wiki/Sobol_sequence).
///
/// # See also
///
/// - [`sobol_point_with`]: one index or coordinate prefix.
/// - [`sobol_point_u64_with`]: one fixed-point point.
/// - [`sobol_point`]: no reusable table.
///
/// # References
///
/// - Method: `docs/methods/sobol.md#sobol_points_with`.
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
        *slot = coordinate(start ^ (start >> 1), directions);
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
