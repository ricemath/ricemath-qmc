//! Scrambled Sobol fixture replays (routes O and X) and route P properties.

mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&common::Case) -> Vec<f64> = common::Case::shift_of::<f64>;
const _: fn(&common::Case) -> u64 = common::Case::a;
type IntegerReplay = fn(&common::Case) -> Result<Vec<u128>, ricemath_qmc::Error>;
const _: fn(&str, IntegerReplay) -> common::Report = common::replay_integers::<IntegerReplay>;
const _: fn(&[f64], u64) -> bool = common::stratified;
type DiscrepancyReplay = fn(&[f64], usize) -> Result<f64, ricemath_qmc::Error>;
const _: fn(&str, DiscrepancyReplay) -> common::Report =
    common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&common::Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use ricemath_qmc::Error;
use ricemath_qmc::hash::dimension_seed;
use ricemath_qmc::owen::owen_scramble_u64;
use ricemath_qmc::owen_sobol::owen_sobol_point;
use ricemath_qmc::radical::unit_from_u64;
use ricemath_qmc::sobol::sobol_point_u64;

#[test]
fn owen_sobol_point_replays_the_fixtures() {
    let r = common::replay_points::<f64, _>("owen_sobol_point", |c| {
        let mut out = c.out::<f64>();
        owen_sobol_point(c.n, c.b(), &mut out)?;
        Ok(out)
    });
    assert_eq!((r.rows, r.error_rows), (1142, 2));
    let r = common::replay_points::<f32, _>("owen_sobol_point", |c| {
        let mut out = c.out::<f32>();
        owen_sobol_point(c.n, c.b(), &mut out)?;
        Ok(out)
    });
    assert_eq!((r.rows, r.error_rows), (1142, 2));
}

/// `y * 2^64` truncated to an integer, for `y` in `[0, 1)`, read from the bits of `y`.
fn fixed_point(y: f64) -> u64 {
    let bits = y.to_bits();
    let exponent = bits >> 52;
    let mantissa = (bits & ((1 << 52) - 1)) | (1 << 52);
    // y = mantissa * 2^(exponent - 1075), so y * 2^64 = mantissa * 2^(exponent - 1011).
    // Zero and every y below 2^-64 shift out to 0; y < 1 shifts left by at most 11.
    if exponent >= 1011 {
        mantissa << (exponent - 1011)
    } else {
        u32::try_from(1011 - exponent)
            .ok()
            .and_then(|shift| mantissa.checked_shr(shift))
            .unwrap_or(0)
    }
}

/// Route P: the first 2^m points of 3 coordinates stay a (1, m, 3)-net.
#[test]
fn scrambling_keeps_the_net_property() {
    for m in 1_u32..=10 {
        let mut points = Vec::new();
        for n in 0..1_u64 << m {
            let mut out = [0.0_f64; 3];
            owen_sobol_point(n, 5, &mut out).unwrap();
            points.extend(out.map(fixed_point));
        }
        // t = 1 for s = 3; a net of 2^m points needs t <= m.
        assert!(common::is_net_base2(&points, 3, m, 1), "m {m}");
    }
}

/// Route P: each coordinate is the Sobol coordinate scrambled with its own seed.
#[test]
fn coordinates_use_their_own_seed() {
    for n in [0_u64, 1, 2, 1023, 1 << 40, u64::MAX] {
        for seed in [0, 5, u64::MAX] {
            let mut x = [0_u64; 6];
            sobol_point_u64(n, &mut x).unwrap();
            let mut double = [0.0_f64; 6];
            let mut single = [0.0_f32; 6];
            owen_sobol_point(n, seed, &mut double).unwrap();
            owen_sobol_point(n, seed, &mut single).unwrap();
            for (j, &x_j) in x.iter().enumerate() {
                let bits = owen_scramble_u64(x_j, dimension_seed(seed, j));
                assert_eq!(double[j].to_bits(), unit_from_u64::<f64>(bits).to_bits());
                assert_eq!(single[j].to_bits(), unit_from_u64::<f32>(bits).to_bits());
            }
        }
    }
}

/// Route P: the seed selects the point set.
#[test]
fn two_seeds_give_different_points() {
    for n in [0_u64, 1, 77] {
        let mut a = [0.0_f64; 4];
        let mut b = [0.0_f64; 4];
        owen_sobol_point(n, 1, &mut a).unwrap();
        owen_sobol_point(n, 2, &mut b).unwrap();
        assert_ne!(a.map(f64::to_bits), b.map(f64::to_bits), "n {n}");
    }
}

#[test]
fn bad_dimension_is_rejected_and_the_limit_is_accepted() {
    for len in [0, 1001] {
        let mut out = vec![2.0_f64; len];
        let got = owen_sobol_point(1, 5, &mut out);
        assert!(
            matches!(got, Err(Error::InvalidInput { name: "out", .. })),
            "len {len}: {got:?}"
        );
        assert!(out.iter().all(|y| y.to_bits() == 2.0_f64.to_bits()));
    }
    let mut out = vec![2.0_f64; 1000];
    owen_sobol_point(u64::MAX, u64::MAX, &mut out).unwrap();
    assert!(out.iter().all(|y| (0.0..1.0).contains(y)));
}
