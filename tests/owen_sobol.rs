//! Scrambled Sobol fixture replays (routes O and X) and route P properties.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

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

/// Route P: the first 2^m points of 3 coordinates stay a (1, m, 3)-net.
#[test]
fn scrambling_keeps_the_net_property() {
    for m in 1_u32..=10 {
        let mut points = Vec::new();
        for n in 0..1_u64 << m {
            let mut out = [0.0_f64; 3];
            owen_sobol_point(n, 5, &mut out).unwrap();
            // Exact for the leading 53 bits, which is enough for m <= 10.
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "y is in [0, 1), so y * 2^64 is in the range of u64"
            )]
            points.extend(out.map(|y| (y * 18_446_744_073_709_551_616.0) as u64));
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
