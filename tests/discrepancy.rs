//! The squares of the L2-star discrepancy and of the centered L2 discrepancy against every
//! fixture row (routes O, X and P; see `tests/common/mod.rs`).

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


use ricemath_qmc::Error;
use ricemath_qmc::discrepancy::{centered_discrepancy_squared, l2_star_discrepancy_squared};

/// Routes O, X and P for every `l2_star_discrepancy_squared` row (12 rows, 12 with route X).
#[test]
fn l2_star_discrepancy_squared_replays_the_fixtures() {
    let r = common::replay_discrepancy::<f64, _>(
        "l2_star_discrepancy_squared",
        l2_star_discrepancy_squared::<f64>,
    );
    assert_eq!((r.rows, r.x_rows), (12, 12));
    let r = common::replay_discrepancy::<f32, _>(
        "l2_star_discrepancy_squared",
        l2_star_discrepancy_squared::<f32>,
    );
    assert_eq!((r.rows, r.x_rows), (12, 12));
}

/// Routes O, X and P for every `centered_discrepancy_squared` row (12 rows, 12 with route X).
#[test]
fn centered_discrepancy_squared_replays_the_fixtures() {
    let r = common::replay_discrepancy::<f64, _>(
        "centered_discrepancy_squared",
        centered_discrepancy_squared::<f64>,
    );
    assert_eq!((r.rows, r.x_rows), (12, 12));
    let r = common::replay_discrepancy::<f32, _>(
        "centered_discrepancy_squared",
        centered_discrepancy_squared::<f32>,
    );
    assert_eq!((r.rows, r.x_rows), (12, 12));
}

/// Route P: reflecting coordinate 0 of every point of `h64_d5` (`x -> 1 - x`) does not
/// change the centered L2 square, within `1e-13`.
#[test]
fn centered_square_is_unchanged_by_reflecting_coordinate_0() {
    let sets = common::point_sets::<f64>();
    let (points, dim) = &sets["h64_d5"];
    let y = centered_discrepancy_squared(points, *dim).unwrap();
    let mut reflected = points.clone();
    for point in reflected.chunks_mut(*dim) {
        point[0] = 1.0 - point[0];
    }
    let z = centered_discrepancy_squared(&reflected, *dim).unwrap();
    let gap = (y - z).abs();
    assert!(gap <= 1e-13, "{y} vs {z}, gap {gap}");
}

/// Route P: the L2-star square of the 8 midpoints `(2i + 1) / 16` in dimension 1 is
/// `1 / 768` (the midpoint rule with `n` points has square `1 / (12 n^2)`), within `1e-15`.
#[test]
fn l2_star_square_of_the_eight_midpoints_is_one_over_768() {
    let points: Vec<f64> = (0..8).map(|i: u8| f64::from(2 * i + 1) / 16.0).collect();
    let y = l2_star_discrepancy_squared(&points, 1).unwrap();
    let gap = (y - 1.0 / 768.0).abs();
    assert!(gap <= 1e-15, "{y} gap {gap}");
}

/// Route P: `dim = 0` is [`Error::InvalidInput`] `"dim"`; a coordinate `1.5` is
/// `"points"`. The replay helper checks the same names.
#[test]
fn dim_zero_and_a_coordinate_above_one_are_invalid() {
    for run in [
        l2_star_discrepancy_squared::<f64>,
        centered_discrepancy_squared::<f64>,
    ] {
        assert!(matches!(
            run(&[0.5], 0),
            Err(Error::InvalidInput { name: "dim", .. })
        ));
        assert!(matches!(
            run(&[1.5], 1),
            Err(Error::InvalidInput { name: "points", .. })
        ));
    }
}
