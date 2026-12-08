//! Boundary tests for the mutants of `docs/mutants/8-discrepancy-float.md`. The one mutant
//! that a test can kill is in `shifted_numerator` of `src/lattice.rs` (`exponent < 959` to
//! `<=`): a shift of exactly `2^-64` has the biased exponent 959 and is the smallest shift
//! that moves a lattice point. Every expected value is exact arithmetic on powers of two.

use ricemath_qmc::shifted_lattice_point;

/// `2^-k` as an f64, built from its IEEE encoding (biased exponent `1023 - k`).
fn f64_pow2_neg(k: u64) -> f64 {
    f64::from_bits((1023 - k) << 52)
}

/// `2^-k` as an f32, built from its IEEE encoding (biased exponent `127 - k`).
fn f32_pow2_neg(k: u32) -> f32 {
    f32::from_bits((127 - k) << 23)
}

#[test]
fn shift_of_two_to_minus_64_moves_the_point_f64() {
    // Point 0 of any rule is the origin; the shifted point is frac(0 + s) = s = 2^-64,
    // because floor(s * 2^64) = 1 keeps the whole shift.
    let mut out = [1.0_f64; 1];
    let s = f64_pow2_neg(64);
    assert_eq!(shifted_lattice_point(0, 2, &[1], &[s], &mut out), Ok(()));
    assert_eq!(out[0].to_bits(), s.to_bits());
    // Point 1 of the rule with n = 2, g = 1 is 1/2; the shifted point is 1/2 + 2^-64,
    // which truncates to 1/2 in f64 (53 bits).
    assert_eq!(shifted_lattice_point(1, 2, &[1], &[s], &mut out), Ok(()));
    assert_eq!(out[0], 0.5);
}

#[test]
fn shift_of_two_to_minus_64_moves_the_point_f32() {
    let mut out = [1.0_f32; 1];
    let s = f32_pow2_neg(64);
    assert_eq!(shifted_lattice_point(0, 3, &[1], &[s], &mut out), Ok(()));
    assert_eq!(out[0].to_bits(), s.to_bits());
}

#[test]
fn shift_below_two_to_minus_64_is_dropped() {
    // floor(2^-65 * 2^64) = 0: the numerator has no shift, so point 0 stays at 0.
    let mut out = [1.0_f64; 1];
    assert_eq!(
        shifted_lattice_point(0, 2, &[1], &[f64_pow2_neg(65)], &mut out),
        Ok(())
    );
    assert_eq!(out[0].to_bits(), 0.0_f64.to_bits());
    // The largest f64 below 2^-64 also truncates to a shift of 0.
    let below = f64::from_bits(f64_pow2_neg(64).to_bits() - 1);
    assert_eq!(
        shifted_lattice_point(0, 2, &[1], &[below], &mut out),
        Ok(())
    );
    assert_eq!(out[0].to_bits(), 0.0_f64.to_bits());
}
