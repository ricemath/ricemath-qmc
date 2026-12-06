//! Scrambled and leaped Halton points against every fixture row (routes O and P; see
//! `tests/common/mod.rs`).

mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&common::Case) -> Vec<f64> = common::Case::shift_of::<f64>;
type IntegerReplay = fn(&common::Case) -> Result<Vec<u128>, ricemath_qmc::Error>;
const _: fn(&str, IntegerReplay) -> common::Report = common::replay_integers::<IntegerReplay>;
const _: fn(&[u64], usize, u32, u32) -> bool = common::is_net_base2;
type DiscrepancyReplay = fn(&[f64], usize) -> Result<f64, ricemath_qmc::Error>;
const _: fn(&str, DiscrepancyReplay) -> common::Report =
    common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&common::Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use ricemath_qmc::Float;
use ricemath_qmc::permuted::{
    leaped_halton_point, scrambled_halton_point, scrambled_radical_inverse,
};

fn scrambled_radical_inverse_rows<T: Float>() -> common::Report {
    common::replay_points::<T, _>("scrambled_radical_inverse", |c| {
        Ok(vec![scrambled_radical_inverse::<T>(
            c.n,
            u32::try_from(c.a()).unwrap(),
            c.b(),
        )?])
    })
}

fn scrambled_halton_rows<T: Float>() -> common::Report {
    common::replay_points::<T, _>("scrambled_halton_point", |c| {
        let mut out = c.out::<T>();
        scrambled_halton_point(c.n, c.b(), &mut out)?;
        Ok(out)
    })
}

fn leaped_halton_rows<T: Float>() -> common::Report {
    common::replay_points::<T, _>("leaped_halton_point", |c| {
        let mut out = c.out::<T>();
        leaped_halton_point(c.n, c.a(), &mut out)?;
        Ok(out)
    })
}

#[test]
fn scrambled_radical_inverse_replays_the_fixtures() {
    let r = scrambled_radical_inverse_rows::<f64>();
    assert_eq!((r.rows, r.error_rows), (364, 4));
    let r = scrambled_radical_inverse_rows::<f32>();
    assert_eq!((r.rows, r.error_rows), (364, 4));
}

#[test]
fn scrambled_halton_point_replays_the_fixtures() {
    let r = scrambled_halton_rows::<f64>();
    assert_eq!((r.rows, r.error_rows), (1282, 2));
    let r = scrambled_halton_rows::<f32>();
    assert_eq!((r.rows, r.error_rows), (1282, 2));
}

#[test]
fn leaped_halton_point_replays_the_fixtures() {
    let r = leaped_halton_rows::<f64>();
    assert_eq!((r.rows, r.error_rows), (192, 3));
    let r = leaped_halton_rows::<f32>();
    assert_eq!((r.rows, r.error_rows), (192, 3));
}

/// Route P: for base 3 seed 99, and base 5 seed 7, the first `b^5` values are stratified.
#[test]
fn the_first_power_of_the_base_is_stratified() {
    for (base, seed) in [(3_u32, 99_u64), (5, 7)] {
        let count = u64::from(base).pow(5);
        let values: Vec<f64> = (0..count)
            .map(|n| scrambled_radical_inverse::<f64>(n, base, seed).unwrap())
            .collect();
        assert!(
            common::stratified(&values, count),
            "base {base} seed {seed}"
        );
    }
}

/// Route P: seeds 1 and 2 do not give the same scrambled value.
#[test]
fn two_seeds_give_different_values() {
    let a = scrambled_radical_inverse::<f64>(5, 3, 1).unwrap();
    let b = scrambled_radical_inverse::<f64>(5, 3, 2).unwrap();
    assert_ne!(a, b);
}

/// Route P: `leaped_halton_point(n, leap)` is the Halton point of index `n * leap`
/// (dimension 5).
#[test]
fn a_leap_is_the_halton_point_of_the_product() {
    for n in [0_u64, 1, 2, 100, 12345] {
        for leap in [1_u64, 409] {
            let mut leaped = [0.0_f64; 5];
            let mut plain = [0.0_f64; 5];
            leaped_halton_point(n, leap, &mut leaped).unwrap();
            ricemath_qmc::halton::halton_point(n * leap, &mut plain).unwrap();
            assert_eq!(leaped, plain, "n {n} leap {leap}");
        }
    }
}

/// Route P: a failed input check does not change `out` (leap 0, filled with 0.25).
#[test]
fn a_failed_leap_check_changes_nothing() {
    let mut out = [0.25_f64; 4];
    assert!(leaped_halton_point(5, 0, &mut out).is_err());
    assert_eq!(out, [0.25; 4]);
}
