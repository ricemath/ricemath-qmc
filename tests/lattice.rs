//! Rank-1 lattice points, the Korobov generating vector and the shifted lattice, against
//! every fixture row (routes O, X and P; see `tests/common/mod.rs`).

mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&[u64], usize, u32, u32) -> bool = common::is_net_base2;
type DiscrepancyReplay = fn(&[f64], usize) -> Result<f64, ricemath_qmc::Error>;
const _: fn(&str, DiscrepancyReplay) -> common::Report =
    common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&common::Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use ricemath_qmc::Float;
use ricemath_qmc::lattice::{korobov_generator, lattice_point, shifted_lattice_point};

fn lattice_rows<T: Float>() -> common::Report {
    common::replay_points::<T, _>("lattice_point", |c| {
        let mut out = c.out::<T>();
        lattice_point(c.n, c.a(), &c.generator, &mut out)?;
        Ok(out)
    })
}

fn shifted_rows<T: Float>() -> common::Report {
    common::replay_points::<T, _>("shifted_lattice_point", |c| {
        let mut out = c.out::<T>();
        shifted_lattice_point(c.n, c.a(), &c.generator, &c.shift_of::<T>(), &mut out)?;
        Ok(out)
    })
}

#[test]
fn lattice_point_replays_the_fixtures() {
    let r = lattice_rows::<f64>();
    assert_eq!((r.rows, r.error_rows), (124, 2));
    let r = lattice_rows::<f32>();
    assert_eq!((r.rows, r.error_rows), (124, 2));
}

#[test]
fn shifted_lattice_point_replays_the_fixtures() {
    let r = shifted_rows::<f64>();
    assert_eq!((r.rows, r.error_rows), (90, 3));
    let r = shifted_rows::<f32>();
    assert_eq!((r.rows, r.error_rows), (90, 3));
}

#[test]
fn korobov_generator_replays_the_fixtures() {
    let r = common::replay_integers("korobov_generator", |c| {
        let mut out = vec![0_u64; c.dim];
        korobov_generator(c.a(), c.b(), &mut out)?;
        Ok(out.into_iter().map(u128::from).collect())
    });
    assert_eq!((r.rows, r.error_rows), (24, 1));
}

/// One coordinate of the points `n = 0 .. 89` of the Fibonacci rule, as `f64`.
fn fibonacci_column<T: Float>(coord: usize) -> Vec<f64> {
    let generator = [1_u64, 55];
    (0..89)
        .map(|n| {
            let mut p = [T::ZERO; 2];
            lattice_point(n, 89, &generator, &mut p).unwrap();
            p[coord].to_f64()
        })
        .collect()
}

/// Route P: each coordinate of the Fibonacci rule `N = 89`, generator `[1, 55]`, puts the
/// points `n = 0 .. 89` one in each interval of length `1/89`.
#[test]
fn the_fibonacci_rule_is_stratified() {
    assert!(common::stratified(&fibonacci_column::<f64>(0), 89));
    assert!(common::stratified(&fibonacci_column::<f64>(1), 89));
    assert!(common::stratified(&fibonacci_column::<f32>(0), 89));
    assert!(common::stratified(&fibonacci_column::<f32>(1), 89));
}

/// Route P: `out[0] = 1` and each later entry is the previous one times `a`, modulo `N`.
#[test]
fn korobov_steps_multiply_modulo_n() {
    let mut out = [0_u64; 8];
    korobov_generator(76, 1021, &mut out).unwrap();
    assert_eq!(out[0], 1);
    for j in 0..7 {
        assert_eq!(out[j + 1], out[j] * 76 % 1021);
    }
}

/// Route P: a shift of 0 (and of `-0.0`) leaves the lattice point unchanged.
#[test]
fn a_zero_shift_matches_the_lattice_point() {
    let mut generator = [0_u64; 8];
    korobov_generator(76, 1021, &mut generator).unwrap();
    for n in [0_u64, 1, 500, u64::MAX] {
        let mut plain = [0.0_f64; 8];
        let mut shifted = [0.0_f64; 8];
        lattice_point(n, 1021, &generator, &mut plain).unwrap();
        shifted_lattice_point(n, 1021, &generator, &[0.0; 8], &mut shifted).unwrap();
        assert_eq!(plain, shifted, "n {n}");
        shifted_lattice_point(n, 1021, &generator, &[-0.0; 8], &mut shifted).unwrap();
        assert_eq!(plain, shifted, "n {n} shift -0");
    }
}

/// Route P: the point set has period `N` in the index.
#[test]
fn the_point_has_period_n() {
    let generator = [1_u64, 55];
    for n in [0_u64, 7, 88] {
        let mut a = [0.0_f64; 2];
        let mut b = [0.0_f64; 2];
        lattice_point(n, 89, &generator, &mut a).unwrap();
        lattice_point(n + 89, 89, &generator, &mut b).unwrap();
        assert_eq!(a, b, "n {n}");
    }
}

/// A failed check does not write `out`. The fixture rows name the error.
#[test]
fn a_failed_check_changes_nothing() {
    let generator = [1_u64, 55];
    let mut out = [0.25_f64; 2];
    assert!(lattice_point(3, 0, &generator, &mut out).is_err());
    assert_eq!(out, [0.25, 0.25]);
    let mut wide = [0.25_f64; 3];
    assert!(lattice_point(3, 89, &generator, &mut wide).is_err());
    assert_eq!(wide, [0.25; 3]);
    let mut empty: [f64; 0] = [];
    assert!(lattice_point(1, 89, &[], &mut empty).is_err());
    let mut g = [7_u64; 2];
    assert!(korobov_generator(5, 0, &mut g).is_err());
    assert_eq!(g, [7, 7]);
    assert!(korobov_generator(5, 1, &mut []).is_ok());
    assert!(shifted_lattice_point(1, 89, &generator, &[0.5], &mut out).is_err());
    assert_eq!(out, [0.25, 0.25]);
    for shift in [[1.0, 0.0], [-0.25, 0.5], [0.5, f64::NAN]] {
        out = [0.25, 0.25];
        assert!(shifted_lattice_point(1, 89, &generator, &shift, &mut out).is_err());
        assert_eq!(out, [0.25, 0.25]);
    }
}

/// Given power-of-two shifts, when quantized to 64 fractional bits, then only powers
/// at or above 2^-64 survive, including the normal and subnormal ranges of both types.
#[test]
fn power_of_two_shifts_truncate_at_the_fixed_point_boundary() {
    fn check<T: Float>() {
        for position in 1..=T::LEAST_POSITION {
            let shift = T::ONE.times_pow2_neg(position);
            let expected = if position <= 64 { shift } else { T::ZERO };
            let mut out = [T::ONE];
            shifted_lattice_point(0, 1, &[0], &[shift], &mut out).unwrap();
            assert_eq!(out[0], expected, "power -{position}");
        }
    }
    check::<f32>();
    check::<f64>();
}
