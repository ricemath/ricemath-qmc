//! Batch Halton and Hammersley points through fixture routes O, X and P.
mod common;

// Reference the shared helper entry points that this consumer does not replay.
const _: fn(&common::Case) -> u64 = common::Case::b;
const _: fn(&common::Case) -> Vec<f64> = common::Case::shift_of::<f64>;
const _: fn(&[u64], usize, u32, u32) -> bool = common::is_net_base2;
type IntegerReplay = fn(&common::Case) -> Result<Vec<u128>, Error>;
type DiscrepancyReplay = fn(&[f64], usize) -> Result<f64, Error>;
const _: fn(&str, IntegerReplay) -> common::Report = common::replay_integers::<IntegerReplay>;
const _: fn(&str, DiscrepancyReplay) -> common::Report =
    common::replay_discrepancy::<f64, DiscrepancyReplay>;
const _: fn(&common::Case) = |c| {
    let _ = (&c.case, c.n, c.dim, &c.generator, &c.shift);
};

use ricemath_qmc::batch::{halton_points, hammersley_point};
use ricemath_qmc::halton::{MAX_DIMENSION, halton_point};
use ricemath_qmc::{Error, Float};

fn replay<T: Float>() {
    let r = common::replay_points::<T, _>("hammersley_point", |c| {
        let mut out = c.out::<T>();
        hammersley_point(c.n, c.a(), &mut out)?;
        Ok(out)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (94, 3, 39));
    let r = common::replay_points::<T, _>("halton_points", |c| {
        let mut out = vec![T::ZERO; usize::try_from(c.a()).unwrap()];
        halton_points(c.n, c.dim, &mut out)?;
        Ok(out)
    });
    assert_eq!((r.rows, r.error_rows), (52, 4));
}

#[test]
fn batch_replays_f64() {
    replay::<f64>();
}

#[test]
fn batch_replays_f32() {
    replay::<f32>();
}

fn properties<T: Float>() {
    let mut first = Vec::new();
    for i in 0..16 {
        let mut point = [T::ZERO; 3];
        hammersley_point(i, 16, &mut point).unwrap();
        first.push(point[0].to_f64());
        let mut tail = [T::ZERO; 2];
        halton_point(i, &mut tail).unwrap();
        assert_eq!(point[1..], tail);
        let mut one = [T::ZERO; 1];
        hammersley_point(i, 16, &mut one).unwrap();
        assert_eq!(one[0], point[0]);
    }
    assert!(common::stratified(&first, 16));

    let mut batch = [T::ZERO; 4 * 6];
    halton_points(100, 4, &mut batch).unwrap();
    for (r, row) in batch.chunks(4).enumerate() {
        let mut point = [T::ZERO; 4];
        halton_point(100 + u64::try_from(r).unwrap(), &mut point).unwrap();
        assert_eq!(row, point);
    }
    let mut empty: [T; 0] = [];
    assert_eq!(halton_points(u64::MAX, 4, &mut empty), Ok(()));
    let mut last = [T::ZERO; 2];
    halton_points(u64::MAX, 2, &mut last).unwrap();
    let mut expected = [T::ZERO; 2];
    halton_point(u64::MAX, &mut expected).unwrap();
    assert_eq!(last, expected);
}

#[test]
fn route_p_properties_for_both_types() {
    properties::<f64>();
    properties::<f32>();
}

fn invalid_name(result: Result<(), Error>, expected: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
}

#[test]
fn checks_are_ordered_and_preserve_output() {
    let mut out = [0.25_f64; 4];
    invalid_name(halton_points(u64::MAX, 0, &mut out), "dim");
    invalid_name(halton_points(u64::MAX, MAX_DIMENSION + 1, &mut out), "dim");
    invalid_name(halton_points(u64::MAX, 3, &mut out), "out");
    invalid_name(halton_points(u64::MAX, 2, &mut out), "start");
    assert_eq!(out, [0.25; 4]);
    let mut empty: [f32; 0] = [];
    invalid_name(halton_points(0, 0, &mut empty), "dim");
    invalid_name(hammersley_point(1, 0, &mut empty), "out");
    let mut big = vec![0.25_f32; MAX_DIMENSION + 1];
    invalid_name(hammersley_point(1, 0, &mut big), "out");
    assert!(big.iter().all(|&v| v.to_bits() == 0.25_f32.to_bits()));
    invalid_name(hammersley_point(1, 0, &mut out), "n_points");
    invalid_name(hammersley_point(1, 1, &mut out), "i");
    assert_eq!(out, [0.25; 4]);
}

// Given independent sets, batch lanes must retain scalar bits and scalar errors.
type Scalar<T> = fn(&[T], usize) -> Result<T, Error>;
type Batch<T> =
    fn(&[&[T]], &[usize], &mut [Result<T, Error>]) -> Result<(), ricemath_qmc::BatchError>;

fn batch_pairs<T: Float>() -> [(&'static str, Scalar<T>, Batch<T>); 4] {
    use ricemath_qmc::*;
    [
        (
            "l2_star_discrepancy_squared",
            l2_star_discrepancy_squared,
            l2_star_discrepancy_squared_batch,
        ),
        (
            "centered_discrepancy_squared",
            centered_discrepancy_squared,
            centered_discrepancy_squared_batch,
        ),
        (
            "wrap_around_discrepancy_squared",
            wrap_around_discrepancy_squared,
            wrap_around_discrepancy_squared_batch,
        ),
        (
            "mixture_discrepancy_squared",
            mixture_discrepancy_squared,
            mixture_discrepancy_squared_batch,
        ),
    ]
}

fn batch_checks<T: Float>() {
    assert_eq!(ricemath_qmc::batch_kernel(), "scalar");
    let sets = common::point_sets::<T>();
    for (name, scalar, batch) in batch_pairs::<T>() {
        // Independent O/X reference values and P bounds use the existing replay helpers.
        let report = common::replay_discrepancy::<T, _>(name, |points, dim| {
            let mut out = [Ok(T::ZERO)];
            batch(&[points], &[dim], &mut out).unwrap();
            out[0]
        });
        assert_eq!((report.rows, report.x_rows), (12, 12));
        for (points, dim) in sets.values() {
            for count in [0, 1, 63, 64, 65, 200] {
                let inputs = vec![points.as_slice(); count];
                let dims = vec![*dim; count];
                let mut out = vec![Ok(T::ZERO); count];
                batch(&inputs, &dims, &mut out).unwrap();
                let expected = scalar(points, *dim).map(|v| v.to_f64().to_bits());
                for lane in out {
                    assert_eq!(lane.map(|v| v.to_f64().to_bits()), expected);
                }
            }
        }
        // Mixed shapes and values catch lane swaps, repeated lanes and stale chunk tails.
        let inputs: Vec<_> = sets
            .values()
            .cycle()
            .take(200)
            .map(|(p, _)| p.as_slice())
            .collect();
        let dims: Vec<_> = sets.values().cycle().take(200).map(|(_, d)| *d).collect();
        let mut out = vec![Ok(T::ZERO); 200];
        batch(&inputs, &dims, &mut out).unwrap();
        for ((p, d), actual) in inputs.iter().zip(dims).zip(out) {
            assert_eq!(
                actual.map(|v| v.to_f64().to_bits()),
                scalar(p, d).map(|v| v.to_f64().to_bits())
            );
        }
        batch_errors(scalar, batch);
    }
}

fn batch_errors<T: Float>(scalar: Scalar<T>, batch: Batch<T>) {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5, 1.5] {
        let good = [T::HALF];
        let invalid = [T::from_f64(bad)];
        for index in [0, 63, 64, 65, 199] {
            let mut inputs = vec![good.as_slice(); 200];
            inputs[index] = &invalid;
            let mut out = vec![Ok(T::ZERO); 200];
            batch(&inputs, &[1; 200], &mut out).unwrap();
            for (input, actual) in inputs.iter().zip(out) {
                assert_eq!(
                    actual.map(|v| v.to_f64().to_bits()),
                    scalar(input, 1).map(|v| v.to_f64().to_bits())
                );
            }
        }
    }
    let good = [T::HALF];
    let inputs: [&[T]; 4] = [&good, &[], &good, &good];
    let dims = [1, 1, 0, 2];
    let mut out = [Ok(T::ZERO); 4];
    batch(&inputs, &dims, &mut out).unwrap();
    for ((input, dim), actual) in inputs.iter().zip(dims).zip(out) {
        assert_eq!(actual, scalar(input, dim));
    }
    // Given either wrong length, no output may be written, including when both fail.
    for count in [0, 1, 2, 63, 64, 65, 200] {
        let inputs = vec![good.as_slice(); count];
        for (dims_len, out_len, field) in [
            (count + 1, count, "dims"),
            (count, count + 1, "out"),
            (count + 1, count + 1, "dims"),
            (count.saturating_sub(1), count, "dims"),
            (count, count.saturating_sub(1), "out"),
        ] {
            let got = if field == "dims" { dims_len } else { out_len };
            if got == count {
                continue;
            }
            let mut out = vec![Ok(T::HALF); out_len];
            let original = out.clone();
            assert_eq!(
                batch(&inputs, &vec![1; dims_len], &mut out),
                Err(ricemath_qmc::BatchError::LengthMismatch {
                    name: field,
                    expected: count,
                    got
                })
            );
            assert_eq!(out, original);
        }
    }
}

#[test]
fn given_fixture_sets_when_batched_then_scalar_bits_f64() {
    batch_checks::<f64>();
}

#[test]
fn given_fixture_sets_when_batched_then_scalar_bits_f32() {
    batch_checks::<f32>();
}
