//! Owen scrambling fixture replays (routes O and X) and route P properties.

mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&common::Case) -> u64 = common::Case::a;
const _: fn(&common::Case) -> Vec<f64> = common::Case::out::<f64>;
const _: fn(&common::Case) -> Vec<f64> = common::Case::shift_of::<f64>;
const _: fn(&[f64], u64) -> bool = common::stratified;
type DiscrepancyReplay = fn(&[f64], usize) -> Result<f64, ricemath_qmc::Error>;
const _: fn(&str, DiscrepancyReplay) -> common::Report =
    common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&common::Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use std::collections::HashSet;

use ricemath_qmc::owen::{owen_scramble_u64, owen_van_der_corput};
use ricemath_qmc::radical::unit_from_u64;

#[test]
fn owen_scramble_replays_the_fixtures() {
    let r = common::replay_integers("owen_scramble_u64", |c| {
        Ok(vec![u128::from(owen_scramble_u64(c.n, c.b()))])
    });
    assert_eq!((r.rows, r.error_rows), (36, 0));
}

#[test]
fn owen_van_der_corput_replays_the_fixtures() {
    let r = common::replay_points::<f64, _>("owen_van_der_corput", |c| {
        Ok(vec![owen_van_der_corput(c.n, c.b())])
    });
    assert_eq!((r.rows, r.error_rows), (90, 0));
    let r = common::replay_points::<f32, _>("owen_van_der_corput", |c| {
        Ok(vec![owen_van_der_corput(c.n, c.b())])
    });
    assert_eq!((r.rows, r.error_rows), (90, 0));
}

/// Route P: inputs differing in either low or high bits have distinct outputs.
#[test]
fn scrambling_is_a_bijection_on_samples() {
    let low: HashSet<_> = (0..4096).map(|x| owen_scramble_u64(x, 5)).collect();
    let high: HashSet<_> = (0..4096).map(|i| owen_scramble_u64(i << 52, 5)).collect();
    assert_eq!(low.len(), 4096);
    assert_eq!(high.len(), 4096);
}

/// Route P: a common prefix stays common and the first differing bit stays different.
#[test]
fn scrambling_is_nested() {
    for x in [0, 1, 1 << 63, 0x0123_4567_89AB_CDEF, u64::MAX] {
        for j in [1, 8, 33, 63] {
            let y = x ^ (1 << (63 - j));
            let a = owen_scramble_u64(x, 9);
            let b = owen_scramble_u64(y, 9);
            assert_eq!(a >> (64 - j), b >> (64 - j), "x {x} j {j}");
            assert_ne!((a >> (63 - j)) & 1, (b >> (63 - j)) & 1);
        }
    }
    // The empty input prefix also has one shared flip for the top bit.
    assert_ne!(
        owen_scramble_u64(0, 9) >> 63,
        owen_scramble_u64(1 << 63, 9) >> 63
    );
}

/// Route P: the first 2^m sequence values occupy each of the 2^m strata once.
///
/// `common::stratified` tolerates truncation at non-dyadic boundaries, so it is not
/// the right check for base 2; integer bins and the net check are exact.
#[test]
fn scrambled_sequence_is_stratified() {
    for seed in [0, 1, 77] {
        for m in [1_u32, 4, 10] {
            let count = 1_u64 << m;
            let mut bits = Vec::new();
            let mut strata = HashSet::new();
            for n in 0..count {
                let b = owen_scramble_u64(n.reverse_bits(), seed);
                assert_eq!(
                    owen_van_der_corput::<f64>(n, seed).to_bits(),
                    unit_from_u64::<f64>(b).to_bits()
                );
                strata.insert(b >> (64 - m));
                bits.push(b);
            }
            assert_eq!(strata.len(), 1_usize << m, "seed {seed} m {m}");
            assert!(common::is_net_base2(&bits, 1, m, 0), "seed {seed} m {m}");
        }
    }
}

/// Route P: sequence conversion truncates the scrambled reversed bits in both types.
#[test]
fn sequence_uses_the_fixed_point_conversion() {
    for n in [0_u64, 1, 2, 3, 1 << 32, (1 << 53) + 1, u64::MAX] {
        for seed in [0, 1, 77, u64::MAX] {
            let bits = owen_scramble_u64(n.reverse_bits(), seed);
            let single = owen_van_der_corput::<f32>(n, seed);
            let double = owen_van_der_corput::<f64>(n, seed);
            assert_eq!(single.to_bits(), unit_from_u64::<f32>(bits).to_bits());
            assert_eq!(double.to_bits(), unit_from_u64::<f64>(bits).to_bits());
            assert!((0.0..1.0).contains(&single));
            assert!((0.0..1.0).contains(&double));
        }
    }
}
