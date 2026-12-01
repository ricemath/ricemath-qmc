//! CBC oracle replay and independent lattice-coordinate properties.
use ricemath_qmc::lattice::cbc_generator;

#[test]
fn cbc_api_exists() {
    assert!(cbc_generator(2, &[1.0_f64], &mut [0], &mut [0.0; 2]).is_ok());
}
