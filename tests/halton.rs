//! `halton_point` and `nth_prime` against every fixture row (routes O, X and P; see
//! `tests/common/mod.rs`).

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
use ricemath_qmc::halton::{MAX_DIMENSION, halton_point, nth_prime};
use ricemath_qmc::radical::{radical_inverse, van_der_corput};

fn halton_rows<T: Float>() -> common::Report {
    common::replay_points::<T, _>("halton_point", |c| {
        let mut out = c.out::<T>();
        halton_point(c.n, &mut out)?;
        Ok(out)
    })
}

#[test]
fn halton_point_replays_the_fixtures() {
    let r = halton_rows::<f64>();
    assert_eq!((r.rows, r.error_rows, r.x_rows), (4962, 2, 640));
    let r = halton_rows::<f32>();
    assert_eq!((r.rows, r.error_rows, r.x_rows), (4962, 2, 640));
}

#[test]
fn nth_prime_replays_the_fixtures() {
    let r = common::replay_integers("nth_prime", |c| {
        Ok(vec![u128::from(nth_prime(usize::try_from(c.n).unwrap())?)])
    });
    assert_eq!((r.rows, r.error_rows), (7, 1));
}

/// Route P: the bases are the first 1000 primes, in rising order (trial division).
#[test]
fn the_bases_are_the_first_primes() {
    let mut last = 1;
    for j in 0..MAX_DIMENSION {
        let p = nth_prime(j).unwrap();
        assert!(p > last);
        assert!((2..p).take_while(|d| d * d <= p).all(|d| p % d != 0), "{p}");
        // no prime is left out between two bases
        assert!(
            (last + 1..p).all(|q| (2..q).take_while(|d| d * d <= q).any(|d| q % d == 0)),
            "a prime below {p} is missing"
        );
        last = p;
    }
}

/// Route P: coordinate `j` is the radical inverse in base `nth_prime(j)`; coordinate 0 is the
/// van der Corput sequence; a shorter `out` gives the leading coordinates of a longer one.
#[test]
fn coordinates_are_radical_inverses() {
    for n in [0, 1, 2, 17, 12345, 1 << 50, u64::MAX] {
        let mut long = [0.0_f64; 40];
        halton_point(n, &mut long).unwrap();
        let mut short = [0.0_f64; 3];
        halton_point(n, &mut short).unwrap();
        assert_eq!(short, long[..3]);
        assert_eq!(long[0].to_bits(), van_der_corput::<f64>(n).to_bits());
        for (j, &v) in long.iter().enumerate() {
            assert_eq!(
                Ok(v),
                radical_inverse(n, nth_prime(j).unwrap()),
                "n {n} j {j}"
            );
        }
        let mut one = [0.0_f32; 1];
        halton_point(n, &mut one).unwrap();
        assert_eq!(one[0].to_bits(), van_der_corput::<f32>(n).to_bits());
    }
}

/// Route P: in each coordinate, the first `b^m` points are stratified.
#[test]
fn each_coordinate_is_stratified() {
    let count = 3_u64.pow(5) * 2;
    let pts: Vec<[f64; 3]> = (0..count)
        .map(|n| {
            let mut p = [0.0; 3];
            halton_point(n, &mut p).unwrap();
            p
        })
        .collect();
    let col = |j: usize, k: u64| {
        pts[..usize::try_from(k).unwrap()]
            .iter()
            .map(|p| p[j])
            .collect::<Vec<_>>()
    };
    assert!(common::stratified(&col(0, 256), 256));
    assert!(common::stratified(&col(1, 243), 243));
    assert!(common::stratified(&col(2, 125), 125));
}

/// The input check leaves `out` unchanged.
#[test]
fn a_bad_dimension_changes_nothing() {
    let mut big = vec![0.25_f64; MAX_DIMENSION + 1];
    assert!(halton_point(3, &mut big).is_err());
    assert!(big.iter().all(|&v| v.to_bits() == 0.25_f64.to_bits()));
    let mut empty: [f32; 0] = [];
    assert!(halton_point(3, &mut empty).is_err());
}
