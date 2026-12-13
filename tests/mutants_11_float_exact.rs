//! Boundary checks next to the equivalent mutants listed in `docs/mutants/11-float-exact.md`.

use ricemath_qmc::Float;

#[test]
fn f32_narrowing_keeps_exact_values_at_the_normal_boundary() {
    // 2^-126 is the least normal f32 (bits 0x0080_0000); 2^-149 is the least subnormal.
    assert_eq!(
        <f32 as Float>::from_f64(2f64.powi(-126)).to_bits(),
        0x0080_0000
    );
    assert_eq!(<f32 as Float>::from_f64(2f64.powi(-149)).to_bits(), 1);
    assert_eq!(
        <f32 as Float>::from_f64(-2f64.powi(-126)).to_bits(),
        0x8080_0000
    );
}
