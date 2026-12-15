//! Timing of the batch discrepancy functions against a loop over the scalar functions.
//!
//! Run it as `cargo bench --offline --bench batch`, and again with `--features simd`.
//! Each line is `function | elements | loop ns | batch ns | kernel`, in ns per element.
use core::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

use ricemath_qmc::{
    BatchError, Error, batch_kernel, centered_discrepancy_squared,
    centered_discrepancy_squared_batch, l2_star_discrepancy_squared,
    l2_star_discrepancy_squared_batch, mixture_discrepancy_squared,
    mixture_discrepancy_squared_batch, wrap_around_discrepancy_squared,
    wrap_around_discrepancy_squared_batch,
};

type Scalar = fn(&[f64], usize) -> Result<f64, Error>;
type Batch = fn(&[&[f64]], &[usize], &mut [Result<f64, Error>]) -> Result<(), BatchError>;

const SIZES: [usize; 3] = [64, 1_000, 100_000];
const POINTS: usize = 8;
const DIM: usize = 2;
const ROUNDS: usize = 5;

/// Coordinates in `[0, 1)` from a fixed integer generator.
fn coordinates(count: usize) -> Vec<f64> {
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f64::from(u32::try_from(state >> 40).unwrap_or(0)) / 16_777_216.0
        })
        .collect()
}

/// Best time of several rounds, in ns per element.
fn best(elements: usize, mut work: impl FnMut()) -> f64 {
    let repeats = (2_000_000 / elements).max(1);
    let mut least = f64::MAX;
    for _ in 0..ROUNDS {
        let start = Instant::now();
        for _ in 0..repeats {
            work();
        }
        let ns = start.elapsed().as_secs_f64() * 1e9;
        least = least.min(ns / f64::from(u32::try_from(repeats * elements).unwrap_or(u32::MAX)));
    }
    least
}

fn main() {
    let functions: [(&str, Scalar, Batch); 4] = [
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
    ];
    for (name, scalar, batch) in functions {
        for elements in SIZES {
            let data = coordinates(elements * POINTS * DIM);
            let sets: Vec<&[f64]> = data.chunks(POINTS * DIM).collect();
            let dims = vec![DIM; elements];
            let mut out = vec![Ok(0.0); elements];
            let looped = best(elements, || {
                for (set, slot) in black_box(&sets).iter().zip(out.iter_mut()) {
                    *slot = scalar(set, DIM);
                }
                black_box(&out);
            });
            let batched = best(elements, || {
                let _ = batch(black_box(&sets), &dims, &mut out);
                black_box(&out);
            });
            let line = format!(
                "{name} | {elements} | {looped:.1} | {batched:.1} | {}\n",
                batch_kernel()
            );
            let _ = io::stdout().write_all(line.as_bytes());
        }
    }
}
