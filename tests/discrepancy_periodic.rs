//! The squares of the wrap-around L2 and mixture discrepancies against every fixture row
//! (routes O, X and P; see `tests/common/mod.rs`).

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
const _: fn(&str, DiscrepancyReplay) -> common::Report = common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&common::Case) = |c| { let _ = (&c.case, &c.generator, &c.shift); };


use ricemath_qmc::discrepancy_periodic::{
    mixture_discrepancy_squared, wrap_around_discrepancy_squared,
};
use ricemath_qmc::{Error, Float};

#[test]
fn wrap_around_discrepancy_squared_replays_the_fixtures() {
    let r = common::replay_discrepancy::<f64, _>("wrap_around_discrepancy_squared", |p, d| {
        wrap_around_discrepancy_squared(p, d)
    });
    assert_eq!((r.rows, r.x_rows), (12, 12));
    let r = common::replay_discrepancy::<f32, _>("wrap_around_discrepancy_squared", |p, d| {
        wrap_around_discrepancy_squared(p, d)
    });
    assert_eq!((r.rows, r.x_rows), (12, 12));
}

#[test]
fn mixture_discrepancy_squared_replays_the_fixtures() {
    let r = common::replay_discrepancy::<f64, _>("mixture_discrepancy_squared", |p, d| {
        mixture_discrepancy_squared(p, d)
    });
    assert_eq!((r.rows, r.x_rows), (12, 12));
    let r = common::replay_discrepancy::<f32, _>("mixture_discrepancy_squared", |p, d| {
        mixture_discrepancy_squared(p, d)
    });
    assert_eq!((r.rows, r.x_rows), (12, 12));
}

/// Route P: a shift of every coordinate by `0.25` modulo 1 leaves the wrap-around value
/// unchanged. The values of `sets.tsv` make `v + 0.25` exact in `f64`.
#[test]
fn wrap_around_is_invariant_under_a_quarter_shift() {
    let sets = common::point_sets::<f64>();
    let (points, dim) = &sets["h64_d5"];
    let y = wrap_around_discrepancy_squared(points, *dim).unwrap();
    let shifted: Vec<f64> = points
        .iter()
        .map(|&v| {
            let s = v + 0.25;
            if s >= 1.0 { s - 1.0 } else { s }
        })
        .collect();
    let z = wrap_around_discrepancy_squared(&shifted, *dim).unwrap();
    assert!((y - z).abs() < 1e-12, "y={y:e} z={z:e}");
}

/// Route P: the reflection `x -> 1 - x` of coordinate 2 of every point leaves the mixture
/// value unchanged.
#[test]
fn mixture_is_invariant_under_reflection_of_coordinate_2() {
    let sets = common::point_sets::<f64>();
    let (points, dim) = &sets["h64_d5"];
    let y = mixture_discrepancy_squared(points, *dim).unwrap();
    let mut reflected = points.clone();
    for point in reflected.chunks_mut(*dim) {
        point[2] = 1.0 - point[2];
    }
    let z = mixture_discrepancy_squared(&reflected, *dim).unwrap();
    assert!((y - z).abs() < 1e-12, "y={y:e} z={z:e}");
}

fn rejects_dim_zero_and_nan<T: Float>(f: fn(&[T], usize) -> Result<T, Error>) {
    assert!(matches!(
        f(&[T::HALF], 0),
        Err(Error::InvalidInput { name: "dim", .. })
    ));
    assert!(matches!(
        f(&[T::from_f64(f64::NAN)], 1),
        Err(Error::InvalidInput { name: "points", .. })
    ));
}

/// Route P: `dim = 0` is `InvalidInput` `"dim"`; a NaN coordinate is `InvalidInput`
/// `"points"`.
#[test]
fn dim_zero_and_a_nan_coordinate_are_invalid_input() {
    rejects_dim_zero_and_nan::<f64>(wrap_around_discrepancy_squared);
    rejects_dim_zero_and_nan::<f64>(mixture_discrepancy_squared);
    rejects_dim_zero_and_nan::<f32>(wrap_around_discrepancy_squared);
    rejects_dim_zero_and_nan::<f32>(mixture_discrepancy_squared);
}

/// Route P: one point in dimension 1 has wrap-around square `-(4/3) + 3/2 = 1/6`.
#[test]
fn wrap_around_of_one_point_in_dimension_1_is_one_sixth() {
    for x in [0.0_f64, 0.25, 0.5, 1.0] {
        let y = wrap_around_discrepancy_squared(&[x], 1).unwrap();
        assert!((y - (1.0 / 6.0)).abs() < 1e-15, "x={x} y={y:e}");
    }
}
