//! Boundary tests at the places of the mutation run of row 9 (discrepancy, float, lattice,
//! permuted, periodic discrepancy, exact). Every surviving mutant there is equivalent (see
//! `docs/mutants/9-discrepancy-float.md`); these tests pin the boundary values that the
//! equivalence argument relies on. Reference values are exact: powers of two and small
//! rationals.

use ricemath_qmc::discrepancy::{star_discrepancy_1d, star_discrepancy_2d};
use ricemath_qmc::lattice::cbc_generator;
use ricemath_qmc::{
    Float, scrambled_radical_inverse, shifted_lattice_point, wrap_around_discrepancy_squared,
};

#[test]
fn star_1d_unsorted_ties_and_zero_gap() {
    // Sorted: 1/4, 1/4, 3/4, 3/4. Midpoints 1/8, 3/8, 5/8, 7/8: every gap is 1/8.
    let d = star_discrepancy_1d(&[0.75_f64, 0.25, 0.75, 0.25], &mut [0.0; 4]).unwrap();
    assert_eq!(d, 0.25);
    // A point exactly at the midpoint: the gap is exactly 0, the result 1/(2n).
    assert_eq!(star_discrepancy_1d(&[0.5_f64], &mut [0.0; 1]).unwrap(), 0.5);
    // Reverse order input sorts to the same result.
    let d = star_discrepancy_1d(&[0.875_f32, 0.625, 0.375, 0.125], &mut [0.0; 4]).unwrap();
    assert_eq!(d, 0.125);
}

#[test]
fn star_2d_ties_and_unit_boundary() {
    // Equal points: the closed box [0, 1/2]^2 holds both, so 1 - 1/4.
    let d = star_discrepancy_2d(&[0.5_f64, 0.5, 0.5, 0.5], &mut [0.0; 4]).unwrap();
    assert_eq!(d, 0.75);
    // y exactly 1: the open box [0, 1)^2 holds no point, so the gap is 1.
    let d = star_discrepancy_2d(&[0.5_f64, 1.0], &mut [0.0; 2]).unwrap();
    assert_eq!(d, 1.0);
    // x exactly 1 and y exactly 1.
    let d = star_discrepancy_2d(&[1.0_f32, 1.0], &mut [0.0; 2]).unwrap();
    assert_eq!(d, 1.0);
    // Signed zero and zero are one x boundary: the open box [0, 1) x [0, 1/2) is empty
    // and the closed box [0, 0] x [0, 1] holds both points, so the result is 1.
    let d = star_discrepancy_2d(&[-0.0_f64, 0.5, 0.0, 1.0], &mut [0.0; 4]).unwrap();
    assert_eq!(d.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn wrap_around_single_point_sign() {
    // 3/2 - 4/3 = 1/6 for one point in one dimension; the result is positive.
    let y = wrap_around_discrepancy_squared(&[0.25_f64], 1).unwrap();
    assert!((y - 1.0 / 6.0).abs() <= 4.0 * f64::EPSILON);
    assert!(y.is_sign_positive());
}

#[test]
fn float_conversions_at_boundaries() {
    // Integers whose top bit is exactly at the fraction width convert exactly.
    assert_eq!(f64::from_u64(1 << 52), 2.0_f64.powi(52));
    assert_eq!(f32::from_u64(1 << 23), 2.0_f32.powi(23));
    assert_eq!(f64::from_u64((1 << 53) - 1), 2.0_f64.powi(53) - 1.0);
    // Narrowing keeps the sign bit and the magnitude.
    assert_eq!(f32::from_f64(-1.5).to_bits(), (-1.5_f32).to_bits());
    assert_eq!(f32::from_f64(-0.0).to_bits(), (-0.0_f32).to_bits());
    assert_eq!(
        f32::from_f64(-f64::MAX).to_bits(),
        f32::NEG_INFINITY.to_bits()
    );
    assert_eq!(f32::from_f64(f64::MAX).to_bits(), f32::INFINITY.to_bits());
    assert!(f32::from_f64(f64::NAN).is_nan());
    // The smallest positive f32 (2^-149) narrows exactly.
    assert_eq!(f32::from_f64(2.0_f64.powi(-149)).to_bits(), 1);
}

#[test]
fn shifted_lattice_at_exponent_boundaries() {
    let mut out = [0.0_f64];
    // shift 2^-12 has the biased exponent 1011, where the shift amount is 0.
    shifted_lattice_point(0, 1, &[1], &[2.0_f64.powi(-12)], &mut out).unwrap();
    assert_eq!(out[0], 2.0_f64.powi(-12));
    // 1/4 + 1/2 = 3/4.
    shifted_lattice_point(1, 4, &[1], &[0.5_f64], &mut out).unwrap();
    assert_eq!(out[0], 0.75);
    // 3/4 + 1/2 wraps to 1/4.
    shifted_lattice_point(3, 4, &[1], &[0.5_f64], &mut out).unwrap();
    assert_eq!(out[0], 0.25);
}

#[test]
fn cbc_components_are_in_the_lower_half() {
    for n in [2_u64, 7, 31, 64] {
        let mut vector = [0_u64; 3];
        let mut work = vec![0.0_f64; usize::try_from(n).unwrap()];
        cbc_generator(n, &[1.0, 0.5, 0.25], &mut vector, &mut work).unwrap();
        assert_eq!(vector[0], 1);
        for &z in &vector {
            assert!((1..=n.max(2) / 2).contains(&z), "n={n} z={z}");
        }
    }
}

#[test]
fn scrambled_base_two_is_a_digit_permutation() {
    // In base 2 the multiplier is 1, so the first three digits of n = 0..8 are a
    // permutation of the eight 3-digit values.
    for seed in [0_u64, 1, 0xdead_beef] {
        let mut seen = [false; 8];
        for n in 0..8 {
            let y: f64 = scrambled_radical_inverse(n, 2, seed).unwrap();
            assert!((0.0..1.0).contains(&y));
            // The count of k in 1..8 with k/8 <= y is the first three digits.
            let top = (1..8_u32).filter(|&k| f64::from(k) / 8.0 <= y).count();
            assert!(!seen[top]);
            seen[top] = true;
        }
    }
}
