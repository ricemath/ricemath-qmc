//! Tests that fix boundary behaviour of the discrepancy, batch and permuted functions.

use ricemath_qmc::discrepancy::star_discrepancy_2d;
use ricemath_qmc::{halton_points, scrambled_radical_inverse, MAX_DIMENSION};

/// One point at `(7/8, 1/2)`: the largest gap is `7/8`, from the open box at `(7/8, 1)`.
/// That box holds no point, because the x test is strict.
#[test]
fn star_2d_single_point_x_strict() {
    let d = star_discrepancy_2d(&[0.875_f64, 0.5], &mut [0.0; 2]).unwrap();
    assert_eq!(d, 0.875);
}

/// The same with the coordinates swapped: the y test is strict and both tests must hold.
#[test]
fn star_2d_single_point_y_strict() {
    let d = star_discrepancy_2d(&[0.5_f64, 0.875], &mut [0.0; 2]).unwrap();
    assert_eq!(d, 0.875);
}

/// Three points, `(0, 0)` and `(7/8, 7/8)` twice. The largest gap is `7/8 - 1/3`, from the
/// open box at `(1, 7/8)` that holds one point. It needs the open count divided by `n`.
#[test]
fn star_2d_open_count_is_divided_by_n() {
    let points = [0.0_f64, 0.0, 0.875, 0.875, 0.875, 0.875];
    let d = star_discrepancy_2d(&points, &mut [0.0; 6]).unwrap();
    assert!((d - (0.875 - 1.0 / 3.0)).abs() < 1e-12, "got {d}");
}

/// A dimension equal to the maximum is accepted.
#[test]
fn halton_points_accepts_maximum_dimension() {
    let mut out = vec![0.0_f64; MAX_DIMENSION];
    assert!(halton_points(0, MAX_DIMENSION, &mut out).is_ok());
    assert_eq!(out[0], 0.0);
    let mut over = vec![0.0_f64; MAX_DIMENSION + 1];
    assert!(halton_points(0, MAX_DIMENSION + 1, &mut over).is_err());
}

/// In base 2 the result is a fraction with denominator 2^64. A result below 2^-12 is exact
/// in `f64`, so a 65th digit would show as a bit below 2^-64. Seeds are searched for such
/// results: the first 13 permuted digits must be 0.
#[test]
fn scrambled_base_2_has_64_digits() {
    let scale = 18_446_744_073_709_551_616.0_f64; // 2^64
    let mut small = 0_u32;
    for seed in 0..300_000_u64 {
        let r = scrambled_radical_inverse::<f64>(0, 2, seed).unwrap();
        assert_eq!((r * scale).fract(), 0.0, "seed {seed}");
        if r < 1.0 / 4096.0 {
            small += 1;
        }
    }
    assert!(small > 0, "no seed gave a small result");
}
