//! `radical_inverse`, `radical_inverse_exact`, `van_der_corput` and `unit_from_u64` against
//! every fixture row (routes O, X and P; see `tests/common/mod.rs`).

mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&common::Case) -> u64 = common::Case::a;
const _: fn(&common::Case) -> u64 = common::Case::b;
const _: fn(&common::Case) -> Vec<f64> = common::Case::out::<f64>;
const _: fn(&common::Case) -> Vec<f64> = common::Case::shift_of::<f64>;
const _: fn(&[f64], u64) -> bool = common::stratified;
const _: fn(&[u64], usize, u32, u32) -> bool = common::is_net_base2;
type PointReplay = fn(&common::Case) -> Result<Vec<f64>, ricemath_qmc::Error>;
type IntegerReplay = fn(&common::Case) -> Result<Vec<u128>, ricemath_qmc::Error>;
type DiscrepancyReplay = fn(&[f64], usize) -> Result<f64, ricemath_qmc::Error>;
const _: fn(&str, PointReplay) -> common::Report = common::replay_points::<f64, PointReplay>;
const _: fn(&str, IntegerReplay) -> common::Report = common::replay_integers::<IntegerReplay>;
const _: fn(&str, DiscrepancyReplay) -> common::Report =
    common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&common::Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use ricemath_qmc::Float;
use ricemath_qmc::radical::{
    radical_inverse, radical_inverse_exact, unit_from_u64, van_der_corput,
};

fn base(c: &common::Case) -> u32 {
    u32::try_from(c.a()).unwrap()
}

fn radical_inverse_rows<T: Float>() -> common::Report {
    common::replay_points::<T, _>("radical_inverse", |c| {
        Ok(vec![radical_inverse::<T>(c.n, base(c))?])
    })
}

#[test]
fn radical_inverse_replays_the_fixtures() {
    let r = radical_inverse_rows::<f64>();
    assert_eq!((r.rows, r.error_rows, r.x_rows), (302, 2, 300));
    let r = radical_inverse_rows::<f32>();
    assert_eq!((r.rows, r.error_rows, r.x_rows), (302, 2, 300));
}

#[test]
fn radical_inverse_exact_replays_the_fixtures() {
    let r = common::replay_integers("radical_inverse_exact", |c| {
        let (num, den) = radical_inverse_exact(c.n, base(c))?;
        Ok(vec![num, den])
    });
    assert_eq!((r.rows, r.error_rows), (602, 2));
}

#[test]
fn van_der_corput_replays_the_fixtures() {
    let r = common::replay_points::<f64, _>("van_der_corput", |c| Ok(vec![van_der_corput(c.n)]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (30, 0, 20));
    let r = common::replay_points::<f32, _>("van_der_corput", |c| Ok(vec![van_der_corput(c.n)]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (30, 0, 20));
}

#[test]
fn unit_from_u64_replays_the_fixtures() {
    let r = common::replay_points::<f64, _>("unit_from_u64", |c| Ok(vec![unit_from_u64(c.n)]));
    assert_eq!((r.rows, r.error_rows), (13, 0));
    let r = common::replay_points::<f32, _>("unit_from_u64", |c| Ok(vec![unit_from_u64(c.n)]));
    assert_eq!((r.rows, r.error_rows), (13, 0));
}

const SAMPLE: [u64; 10] = [
    0,
    1,
    2,
    3,
    1000,
    12345,
    1 << 40,
    (1 << 53) + 1,
    u64::MAX - 1,
    u64::MAX,
];

/// Route P: the radical inverse in base 2 is the van der Corput sequence, for both types.
#[test]
fn base_2_is_van_der_corput() {
    for n in SAMPLE {
        assert_eq!(radical_inverse::<f64>(n, 2), Ok(van_der_corput::<f64>(n)));
        assert_eq!(radical_inverse::<f32>(n, 2), Ok(van_der_corput::<f32>(n)));
        assert_eq!(
            van_der_corput::<f64>(n),
            unit_from_u64::<f64>(n.reverse_bits())
        );
    }
}

/// Route P: the fraction has `num < den`, `den` is the power `b^k` with `k` the number of
/// digits of `n`, and the float is in `[0, 1)`. (The fixture rows fix the truncation of the
/// fraction bit for bit.)
#[test]
fn the_fraction_has_the_stated_form() {
    for b in [2_u32, 3, 7, 10, 7919, u32::MAX] {
        for n in SAMPLE {
            let (num, den) = radical_inverse_exact(n, b).unwrap();
            assert!(num < den);
            let (mut k, mut m) = (0, n);
            while m > 0 {
                m /= u64::from(b);
                k += 1;
            }
            assert_eq!(den, u128::from(b).pow(k), "n {n} b {b}");
            let y = radical_inverse::<f64>(n, b).unwrap();
            assert!((0.0..1.0).contains(&y));
        }
    }
}

/// Route P: the first `b^m` indices give one value in each interval of length `b^-m`.
#[test]
fn the_first_indices_are_stratified() {
    for (b, m) in [(2_u32, 10_u32), (3, 6), (5, 4), (7919, 1)] {
        let count = u64::from(b).pow(m);
        for v in [
            (0..count)
                .map(|n| radical_inverse::<f64>(n, b).unwrap())
                .collect::<Vec<_>>(),
            (0..count)
                .map(|n| f64::from(radical_inverse::<f32>(n, b).unwrap()))
                .collect(),
        ] {
            assert!(common::stratified(&v, count), "b {b} m {m}");
        }
    }
}

/// The hard cases of `PLAN.md`: the largest index gives a value below 1 in both types
/// (rounding to nearest would give 1 in `f32`).
#[test]
fn the_largest_index_stays_below_1() {
    assert_eq!(van_der_corput::<f32>(u64::MAX), 1.0 - f32::EPSILON / 2.0);
    assert_eq!(van_der_corput::<f64>(u64::MAX), 1.0 - f64::EPSILON / 2.0);
    assert_eq!(
        unit_from_u64::<f32>(u64::MAX - (1 << 39)),
        1.0 - f32::EPSILON / 2.0
    );
    let near = f32::from_f64(f64::from_u64(u64::MAX) / 18_446_744_073_709_552_000.0);
    assert_eq!(near, 1.0, "rounding to nearest gives 1 here");
}
