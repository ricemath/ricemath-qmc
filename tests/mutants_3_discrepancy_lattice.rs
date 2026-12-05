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
        Err(Error::InvalidInput {
            name: "generator",
            ..
        })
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

/// Given the affine base-2 map, every result is in its declared unit interval.
#[test]
fn affine_scramble_stays_in_unit_interval() {
    for seed in 0..8 {
        for n in [0, 1, u64::MAX] {
            let value = ricemath_qmc::scrambled_radical_inverse::<f64>(n, 2, seed).unwrap();
            assert!((0.0..1.0).contains(&value));
        }
    }
}

/// Given independent binary digit permutations, choose the input in the first
/// half of each successive stratum; after 64 choices its exact output is zero.
#[test]
fn permuted_base_two_can_represent_zero_exactly() {
    use ricemath_qmc::permuted::permuted_radical_inverse;
    for seed in 0..8 {
        let mut n = 0_u64;
        let mut boundary = 0.5;
        for bit in 0..64 {
            if permuted_radical_inverse::<f64>(n, 2, seed).unwrap() >= boundary {
                n ^= 1_u64 << bit;
            }
            boundary *= 0.5;
        }
        assert_eq!(permuted_radical_inverse::<f64>(n, 2, seed).unwrap(), 0.0);
        assert_eq!(permuted_radical_inverse::<f32>(n, 2, seed).unwrap(), 0.0);
    }
}

/// Given equal signed zeros in two work slots, the comparator leaves their bits
/// in input order; treating equality as Less swaps the observable workspace bits.
#[test]
fn star_work_preserves_two_equal_zero_bits() {
    let mut work = [1.0_f64; 2];
    assert_eq!(star_discrepancy_1d(&[-0.0, 0.0], &mut work).unwrap(), 1.0);
    assert_eq!(
        work.map(f64::to_bits),
        [(-0.0_f64).to_bits(), 0.0_f64.to_bits()]
    );
}

/// Given a CBC candidate exactly on the tolerance boundary, strict improvement
/// keeps the earlier generator; the small dyadic weight makes that tie observable.
#[test]
fn cbc_keeps_earlier_candidate_at_tolerance_boundary() {
    use ricemath_qmc::lattice::cbc_generator;
    let weights = [1161.0_f64 / f64::from_bits((1023 + 56) << 52), 1.0];
    let mut vector = [0; 2];
    let mut work = [0.0; 13];
    cbc_generator(13, &weights, &mut vector, &mut work).unwrap();
    assert_eq!(vector, [1, 1]);
}

/// Given a lattice coordinate and shift summing exactly to one, modulo one
/// returns positive zero rather than the unreduced numerator at the boundary.
#[test]
fn shifted_lattice_exact_wrap_returns_zero() {
    let mut out = [1.0_f64];
    ricemath_qmc::shifted_lattice_point(1, 2, &[1], &[0.5], &mut out).unwrap();
    assert_eq!(out.map(f64::to_bits), [0.0_f64.to_bits()]);
}
