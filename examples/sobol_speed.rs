//! Run with `cargo run --release --example sobol_speed` to compare one million points.
use core::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

use ricemath_qmc::sobol::sobol_point;
use ricemath_qmc::sobol_table::SobolTable;
use ricemath_qmc::{sobol_point_with, sobol_points_with};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    const COUNT: usize = 1_000_000;
    let table = SobolTable::<16>::new(16)?;
    let mut point = [0.0_f64; 16];
    let mut output = io::stdout().lock();
    for cached in [false, true] {
        let began = Instant::now();
        for n in 0..1_000_000_u64 {
            if cached {
                sobol_point_with(&table, n, black_box(&mut point))?;
            } else {
                sobol_point(n, black_box(&mut point))?;
            }
            black_box(point);
        }
        let rate = 1_000_000.0 / began.elapsed().as_secs_f64();
        writeln!(
            output,
            "{}: {rate:.0} points/s",
            if cached { "table" } else { "old" }
        )?;
    }
    let mut batch = vec![0.0_f64; COUNT * 16];
    let began = Instant::now();
    sobol_points_with(&table, 0, COUNT, black_box(&mut batch))?;
    black_box(&batch);
    writeln!(
        output,
        "batch: {:.0} points/s",
        1_000_000.0 / began.elapsed().as_secs_f64()
    )?;
    Ok(())
}
