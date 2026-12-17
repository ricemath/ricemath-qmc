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

use ricemath_qmc::{
    BatchError, batch_kernel, centered_discrepancy_squared_batch,
    l2_star_discrepancy_squared_batch, mixture_discrepancy_squared_batch,
    wrap_around_discrepancy_squared_batch,
};
type Scalar<T> = fn(&[T], usize) -> Result<T, Error>;
type Batch<T> = fn(&[&[T]], &[usize], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn kernels<T: Float>() -> [(&'static str, Scalar<T>, Batch<T>); 4] {
    [
        (
            "l2_star_discrepancy_squared",
            ricemath_qmc::l2_star_discrepancy_squared,
            l2_star_discrepancy_squared_batch,
        ),
        (
            "centered_discrepancy_squared",
            ricemath_qmc::centered_discrepancy_squared,
            centered_discrepancy_squared_batch,
        ),
        (
            "wrap_around_discrepancy_squared",
            ricemath_qmc::wrap_around_discrepancy_squared,
            wrap_around_discrepancy_squared_batch,
        ),
        (
            "mixture_discrepancy_squared",
            ricemath_qmc::mixture_discrepancy_squared,
            mixture_discrepancy_squared_batch,
        ),
    ]
}

fn same_bits<T: Float>(actual: Result<T, Error>, expected: Result<T, Error>) {
    assert_eq!(
        actual.map(|x| x.to_f64().to_bits()),
        expected.map(|x| x.to_f64().to_bits())
    );
}

fn batch_fixture_routes<T: Float>() {
    for (name, scalar, batch) in kernels::<T>() {
        let report = common::replay_discrepancy::<T, _>(name, |points, dim| {
            let expected = scalar(points, dim);
            for count in [0, 1, 63, 64, 65, 200] {
                let mut out = vec![Ok(T::ZERO); count];
                batch(&vec![points; count], &vec![dim; count], &mut out).unwrap();
                for result in out {
                    same_bits(result, expected);
                }
            }
            expected
        });
        assert!(report.rows > 0 && report.x_rows > 0);
    }
}

#[test]
fn given_fixture_rows_when_batched_then_scalar_bits_and_routes_o_x_hold() {
    batch_fixture_routes::<f64>();
    batch_fixture_routes::<f32>();
}

fn batch_boundaries<T: Float>() {
    let point = [T::ZERO, T::HALF, T::ONE, T::from_f64(-0.0)];
    for (_, scalar, batch) in kernels::<T>() {
        for count in [0, 1, 63, 64, 65, 200] {
            let points = vec![point.as_slice(); count];
            let dims: Vec<_> = (0..count).map(|i| if i % 2 == 0 { 1 } else { 2 }).collect();
            let mut out = vec![Ok(T::ZERO); count];
            batch(&points, &dims, &mut out).unwrap();
            for (i, &dim) in dims.iter().enumerate() {
                same_bits(out[i], scalar(&point, dim));
            }
        }
        for bad in [T::from_f64(f64::NAN), T::from_f64(f64::INFINITY), -T::ONE] {
            let invalid = [bad];
            let mut points = vec![point.as_slice(); 200];
            points[64] = &invalid;
            let mut out = vec![Ok(T::ZERO); 200];
            batch(&points, &[1; 200], &mut out).unwrap();
            for (i, p) in points.iter().enumerate() {
                same_bits(out[i], scalar(p, 1));
            }
        }
        for (dims, output_len, field, expected, got) in [
            (vec![], 1, "dims", 1, 0),
            (vec![1, 1], 1, "dims", 1, 2),
            (vec![1], 0, "out", 1, 0),
            (vec![1], 2, "out", 1, 2),
            (vec![], 2, "dims", 1, 0),
        ] {
            let mut out = vec![Ok(T::HALF); output_len];
            assert_eq!(
                batch(&[&point], &dims, &mut out),
                Err(BatchError::LengthMismatch {
                    name: field,
                    expected,
                    got
                })
            );
            assert_eq!(out, vec![Ok(T::HALF); output_len]);
        }
    }
    for dim in [1, 2, 7, 20] {
        let sets: Vec<Vec<T>> = (0..17)
            .map(|lane| {
                (0..dim * 3)
                    .map(|k| {
                        T::from_f64(match (k + lane) % 11 {
                            0 => -0.0,
                            1 => 1.0,
                            2 => f64::from_bits(1),
                            3 => f64::from(f32::from_bits(1)),
                            _ => {
                                f64::from(u32::try_from((k * 31 + lane * 7) % 997).unwrap()) / 997.0
                            }
                        })
                    })
                    .collect()
            })
            .collect();
        let points: Vec<&[T]> = sets.iter().map(Vec::as_slice).collect();
        for (_, scalar, batch) in kernels::<T>() {
            for count in [3, 4, 5, 7, 8, 9, 17] {
                let mut out = vec![Ok(T::ZERO); count];
                batch(&points[..count], &vec![dim; count], &mut out).unwrap();
                for (result, p) in out.into_iter().zip(&points) {
                    same_bits(result, scalar(p, dim));
                }
            }
        }
    }
}

#[test]
fn given_lane_boundaries_and_bad_inputs_when_batched_then_lanes_are_independent() {
    #[cfg(not(all(
        feature = "simd",
        feature = "std",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )))]
    assert_eq!(batch_kernel(), "scalar");
    batch_boundaries::<f64>();
    batch_boundaries::<f32>();
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    {
        let forced = option_env!("RICEMATH_QMC_FORCE_SCALAR").is_some();
        let expected = if !forced && std::is_x86_feature_detected!("avx2") {
            "avx2"
        } else {
            "scalar"
        };
        assert_eq!(batch_kernel(), expected);
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    {
        let forced = option_env!("RICEMATH_QMC_FORCE_SCALAR").is_some();
        assert_eq!(batch_kernel(), if forced { "scalar" } else { "neon" });
    }
}

fn mixed_lane_validation<T: Float>() {
    let valid = [T::ZERO, T::HALF, T::ONE, T::from_f64(-0.0)];
    let nan = [T::from_f64(f64::NAN); 4];
    let infinity = [T::from_f64(f64::INFINITY); 4];
    let negative = [-T::ONE; 4];
    let above_one = [T::from_f64(1.5); 4];
    let short = [T::HALF; 3];
    let empty = [];
    for (_, scalar, batch) in kernels::<T>() {
        for (replacement, dim) in [
            (valid.as_slice(), 0),
            (valid.as_slice(), 1),
            (nan.as_slice(), 2),
            (infinity.as_slice(), 2),
            (negative.as_slice(), 2),
            (above_one.as_slice(), 2),
            (short.as_slice(), 2),
            (empty.as_slice(), 2),
        ] {
            // Move each exceptional lane through full vectors and the scalar tail.
            for position in 0..17 {
                let mut points = [valid.as_slice(); 17];
                let mut dims = [2; 17];
                points[position] = replacement;
                dims[position] = dim;
                let mut out = [Ok(T::ZERO); 17];
                batch(&points, &dims, &mut out).unwrap();
                for ((result, point), dim) in out.into_iter().zip(points).zip(dims) {
                    same_bits(result, scalar(point, dim));
                }
            }
        }
    }
}

#[test]
fn given_mixed_shapes_and_errors_when_batched_then_each_lane_matches_scalar() {
    mixed_lane_validation::<f32>();
    mixed_lane_validation::<f64>();
}
