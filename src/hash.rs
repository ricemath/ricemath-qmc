//! The 64-bit hash of the scrambled point sets, and the seed of each coordinate.
//!
//! Design point Q3 (`PLAN.md`). The scrambling functions take a caller seed and use no
//! random number generator: each random choice is a bit field of [`mix64`] of a key that the
//! design point states. So a scrambled point is fixed bit for bit by its seed, on every
//! platform. [`mix64`] is not a cryptographic hash.

/// Turns a whole number into a very different whole number. Use it to make a good key from a simple
/// key such as 1, 2 or 3.
///
/// The 64-bit mixer: the output step of `SplitMix64`.
///
/// ```text
/// z = x + 0x9E3779B97F4A7C15                      (mod 2^64)
/// z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9        (mod 2^64)
/// z = (z ^ (z >> 27)) * 0x94D049BB133111EB        (mod 2^64)
/// mix64(x) = z ^ (z >> 31)
/// ```
///
/// The function is a bijection of `u64`: its domain and range are every `u64` value.
///
/// # Usage
///
/// Use this for deterministic mixing of any `u64` key; use
/// [`crate::dimension_seed`] to derive seeds for separate coordinates.
/// Input and output are integer bit patterns, not unit-interval floats.
/// This function has no evolving generator state: repeat keys give repeat
/// outputs. It is not a cryptographic hash.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::mix64;
/// assert_ne!(mix64(0), mix64(1));
/// assert_eq!(mix64(7), mix64(7));
/// ```
///
/// # How it fits
///
/// [`dimension_seed`] and [`owen_scramble_u64`](crate::owen_scramble_u64) use it to make their
/// choices. For background, see [hash function](https://en.wikipedia.org/wiki/Hash_function).
///
/// # See also
///
/// - [`crate::dimension_seed`]: coordinate-specific seeds.
/// - [`crate::owen_scramble_u64`]: nested scrambling of fixed-point coordinates.
///
/// # References
///
/// - Method: `docs/methods/hash.md#mix64`.
/// - `steele2014` (constants), locator missing, read: none.
/// - Gap: constants not traced to a source that was read; Steele, Lea and Flood (2014) not read.
#[must_use]
pub fn mix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Makes a separate key for each dimension from one main key. Use it so that each number of a point
/// gets its own scramble.
///
/// The seed of coordinate `j` of a scrambled point with the caller seed `seed`:
/// `mix64(seed ^ mix64(j + 1))` (the addition modulo `2^64`).
///
/// Two coordinates of one point, and the same coordinate of two seeds, get unrelated seeds.
///
/// # Usage
///
/// Use this to derive a reproducible seed per coordinate; use [`crate::mix64`]
/// when no coordinate index is involved. `seed` accepts every `u64`; `j` is a
/// zero-based coordinate index accepting every `usize`, with no dimension check.
/// The result is a `u64` seed, not a sample in `[0, 1)`. Keep the caller seed
/// fixed across points to use the same coordinate scrambling.
///
/// # Examples
///
/// ```
/// use ricemath_qmc::{dimension_seed, mix64};
/// assert_eq!(dimension_seed(5, 0), mix64(5 ^ mix64(1)));
/// ```
///
/// # How it fits
///
/// Built on [`mix64`]. [`scrambled_halton_point`](crate::scrambled_halton_point) and
/// [`owen_sobol_point`](crate::owen_sobol_point) call it for you. For background, see [random
/// seed](https://en.wikipedia.org/wiki/Random_seed).
///
/// # See also
///
/// - [`crate::mix64`]: the underlying integer mixer.
/// - [`crate::owen_sobol_point`]: a point using one derived seed per coordinate.
///
/// # References
///
/// - Method: `docs/methods/hash.md#dimension_seed`.
#[must_use]
pub fn dimension_seed(seed: u64, j: usize) -> u64 {
    mix64(seed ^ mix64((j as u64).wrapping_add(1)))
}

#[cfg(test)]
mod tests {
    use super::{dimension_seed, mix64};

    #[test]
    fn mix64_is_not_the_identity_and_depends_on_each_bit() {
        assert_ne!(mix64(0), 0);
        for bit in 0..64 {
            assert_ne!(mix64(1 << bit), mix64(0));
        }
        assert_ne!(dimension_seed(1, 0), dimension_seed(1, 1));
        assert_ne!(dimension_seed(1, 0), dimension_seed(2, 0));
    }
}
