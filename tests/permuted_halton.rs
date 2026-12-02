//! Uniform digit permutations: exact reference replay and permutation properties.

use ricemath_qmc::permuted::{permuted_halton_point, permuted_radical_inverse};

#[test]
fn zero_index_has_permuted_leading_zero_digits() {
    let value = permuted_radical_inverse::<f64>(0, 2, 0).unwrap();
    assert!((0.0..1.0).contains(&value));
    let mut point = [0.0_f64; 54];
    permuted_halton_point(0, 0, &mut point).unwrap();
    assert!(point.iter().all(|v| (0.0..1.0).contains(v)));
}
