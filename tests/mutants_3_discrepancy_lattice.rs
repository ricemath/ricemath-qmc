//! Regression tests for discrepancy sorting and lattice boundary mutations.

use ricemath_qmc::{
    Error, MAX_DIMENSION,
    discrepancy::{star_discrepancy_1d, star_discrepancy_2d},
    lattice::lattice_criterion,
};

/// Given repeated dyadic coordinates, sorting must preserve their ordered multiset.
#[test]
fn star_work_sorts_repeated_coordinates() {
    let points: Vec<f64> = (0..257)
        .map(|i| f64::from((i * 73 + 19) % 17) / 16.0)
        .collect();
    let mut expected = points.clone();
    expected.sort_by(f64::total_cmp);
    let mut work = vec![0.0; points.len()];
    let actual = star_discrepancy_1d(&points, &mut work).unwrap();
    assert_eq!(work, expected);
    assert!((0.0..=1.0).contains(&actual));
}

/// Given one centered point, the closed box of volume 1/4 gives a gap of 3/4.
#[test]
fn star_2d_equal_coordinate_work_is_sorted() {
    let points = [0.5_f64; 64];
    let mut work = [0.0; 64];
    assert_eq!(star_discrepancy_2d(&points, &mut work).unwrap(), 0.75);
    assert_eq!(work, points);
}

/// Given the dimension limit, equality is valid and one greater is rejected first.
#[test]
fn lattice_criterion_dimension_limit() {
    let generator = vec![1; MAX_DIMENSION];
    let weights = vec![0.0_f64; MAX_DIMENSION];
    assert_eq!(lattice_criterion(2, &generator, &weights).unwrap(), 0.0);
    let over = vec![1; MAX_DIMENSION + 1];
    assert!(matches!(
        lattice_criterion::<f64>(2, &over, &[]),
        Err(Error::InvalidInput { name: "generator", .. })
    ));
}

/// Given equivalent residues, adding a whole modulus leaves the criterion unchanged.
#[test]
fn lattice_criterion_reduces_generator_modulo_point_count() {
    // With N=2 and unit weight the two kernel values are 1 and -1/2,
    // so the criterion is 1/4; this value is exactly representable.
    for g in [1, 3, u64::MAX] {
        assert_eq!(lattice_criterion(2, &[g], &[1.0_f64]).unwrap(), 0.25);
        assert_eq!(lattice_criterion(2, &[g], &[1.0_f32]).unwrap(), 0.25);
    }
}
