//! `sobol_point_u64` and `sobol_point` against every fixture row (routes O, X and P; see
//! `tests/common/mod.rs`).

mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&common::Case) -> u64 = common::Case::a;
const _: fn(&common::Case) -> u64 = common::Case::b;
const _: fn(&common::Case) -> Vec<f64> = common::Case::out::<f64>;
const _: fn(&common::Case) -> Vec<f64> = common::Case::shift_of::<f64>;
const _: fn(&[f64], u64) -> bool = common::stratified;
const _: fn(&[u64], usize, u32, u32) -> bool = common::is_net_base2;
type PointReplay = fn(&common::Case) -> Result<Vec<f64>, Error>;
type IntegerReplay = fn(&common::Case) -> Result<Vec<u128>, Error>;
type DiscrepancyReplay = fn(&[f64], usize) -> Result<f64, Error>;
const _: fn(&str, PointReplay) -> common::Report = common::replay_points::<f64, PointReplay>;
const _: fn(&str, IntegerReplay) -> common::Report = common::replay_integers::<IntegerReplay>;
const _: fn(&str, DiscrepancyReplay) -> common::Report =
    common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&common::Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use ricemath_qmc::Error;
use ricemath_qmc::radical::{unit_from_u64, van_der_corput};
use ricemath_qmc::sobol::{sobol_point, sobol_point_u64};

fn sobol_rows<T: ricemath_qmc::Float>() -> common::Report {
    common::replay_points::<T, _>("sobol_point", |c| {
        let mut out = c.out::<T>();
        sobol_point(c.n, &mut out)?;
        Ok(out)
    })
}

#[test]
fn sobol_point_u64_replays_the_fixtures() {
    let r = common::replay_integers("sobol_point_u64", |c| {
        let mut out = vec![0_u64; c.dim];
        sobol_point_u64(c.n, &mut out)?;
        Ok(out.into_iter().map(u128::from).collect())
    });
    assert_eq!((r.rows, r.error_rows), (3242, 2));
}

#[test]
fn sobol_point_replays_the_fixtures() {
    let r = sobol_rows::<f64>();
    assert_eq!((r.rows, r.error_rows), (3242, 2));
    let r = sobol_rows::<f32>();
    assert_eq!((r.rows, r.error_rows), (3242, 2));
}

/// Route P: the first `2^m` points in `s` coordinates are a `(t, m, s)`-net in base 2.
/// Degrees of coordinates 1, 2 and 3 are 1, 2 and 3, so `t` is 0, 1 and 3.
#[test]
fn the_first_points_are_a_net() {
    let cases = [(2_usize, 0_u32), (3, 1), (4, 3)];
    for (s, t) in cases {
        for m in t..=10 {
            let mut points = Vec::with_capacity(s << m);
            for n in 0..(1_u64 << m) {
                let mut out = [0_u64; 4];
                sobol_point_u64(n, &mut out[..s]).unwrap();
                points.extend_from_slice(&out[..s]);
            }
            assert!(
                common::is_net_base2(&points, s, m, t),
                "not a ({t}, {m}, {s})-net"
            );
        }
    }
}

/// Route P: coordinate 0 is the van der Corput sequence.
#[test]
fn coordinate_zero_is_van_der_corput() {
    for n in [0, 1, 2, 3, 12345, u64::MAX] {
        let mut out = [0.0_f64; 3];
        sobol_point(n, &mut out).unwrap();
        assert_eq!(
            out[0].to_bits(),
            van_der_corput::<f64>(n).to_bits(),
            "n {n}"
        );
    }
}

/// Route P: each `f32` coordinate is `unit_from_u64` of the fixed-point coordinate.
#[test]
fn f32_matches_unit_from_u64() {
    for n in [0, 1, 7, 12345, u64::MAX] {
        let mut bits = [0_u64; 7];
        sobol_point_u64(n, &mut bits).unwrap();
        let mut point = [0.0_f32; 7];
        sobol_point(n, &mut point).unwrap();
        for (j, (&x, &y)) in bits.iter().zip(&point).enumerate() {
            assert_eq!(
                y.to_bits(),
                unit_from_u64::<f32>(x).to_bits(),
                "n {n} j {j}"
            );
        }
    }
}

/// A dimension of 0 or 1001 is `Error::InvalidInput` `"out"`, and `out` is unchanged.
#[test]
fn a_bad_dimension_changes_nothing() {
    let mut big = vec![0x1111_u64; 1001];
    let err = sobol_point_u64(3, &mut big).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "out", .. }));
    assert!(big.iter().all(|&v| v == 0x1111));
    let mut empty = [0_u64; 0];
    let err = sobol_point_u64(3, &mut empty).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "out", .. }));

    let mut big_f = vec![0.25_f64; 1001];
    let err = sobol_point(3, &mut big_f).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "out", .. }));
    assert!(big_f.iter().all(|&v| v.to_bits() == 0.25_f64.to_bits()));
    let mut empty_f = [0.25_f32; 0];
    let err = sobol_point(3, &mut empty_f).unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "out", .. }));
}
