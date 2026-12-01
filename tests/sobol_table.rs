//! Reusable Sobol tables: fixture replay, equivalence and batch boundaries.
mod common;

// Keep the shared helper module usable without adding a lint-baseline exception.
const _: fn(&common::Case) -> u64 = common::Case::a;
const _: fn(&common::Case) -> u64 = common::Case::b;
const _: fn(&common::Case) -> Vec<f64> = common::Case::shift_of::<f64>;
const _: fn(&[f64], u64) -> bool = common::stratified;
const _: fn(&[u64], usize, u32, u32) -> bool = common::is_net_base2;
type Discrepancy = fn(&[f64], usize) -> Result<f64, Error>;
const _: fn(&str, Discrepancy) -> common::Report = common::replay_discrepancy::<f64, Discrepancy>;

use ricemath_qmc::sobol::{sobol_point, sobol_point_u64};
use ricemath_qmc::sobol_table::SobolTable;
use ricemath_qmc::{
    Error, MAX_DIMENSION, mix64, sobol_point_u64_with, sobol_point_with, sobol_points_with,
};

#[test]
fn fixture_inputs_match_all_paths() -> Result<(), Error> {
    std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(|| {
            let table = SobolTable::<MAX_DIMENSION>::new(MAX_DIMENSION)?;
            let integers = common::replay_integers("sobol_point_u64", |c| {
                let mut out = vec![0; c.dim];
                sobol_point_u64_with(&table, c.n, &mut out)?;
                Ok(out.into_iter().map(u128::from).collect())
            });
            assert_eq!((integers.rows, integers.error_rows), (3242, 2));
            for report in [replay::<f32>(&table), replay::<f64>(&table)] {
                assert_eq!((report.rows, report.error_rows), (3242, 2));
            }
            Ok(())
        })
        .unwrap()
        .join()
        .unwrap()
}

fn replay<T: ricemath_qmc::Float>(table: &SobolTable<MAX_DIMENSION>) -> common::Report {
    common::replay_points::<T, _>("sobol_point", |c| {
        let _ = (&c.case, &c.generator);
        let mut out = c.out::<T>();
        sobol_point_with(table, c.n, &mut out)?;
        let mut batch = c.out::<T>();
        if (1..=MAX_DIMENSION).contains(&c.dim) {
            // A smaller active table gives a single batch row of the fixture dimension.
            let active = SobolTable::<MAX_DIMENSION>::new(c.dim)?;
            sobol_points_with(&active, c.n, 1, &mut batch)?;
            assert!(
                out.iter()
                    .zip(batch)
                    .all(|(x, y)| x.to_f64().to_bits() == y.to_f64().to_bits())
            );
        }
        Ok(out)
    })
}

#[test]
fn random_indices_match_legacy_and_batch() -> Result<(), Error> {
    let table = SobolTable::<16>::new(16)?;
    for seed in 0..100_000 {
        let n = mix64(seed);
        let dim = usize::try_from(n % 16 + 1).map_err(|_| Error::InvalidInput {
            name: "dim",
            reason: "conversion",
        })?;
        let mut old = vec![0; dim];
        let mut new = old.clone();
        sobol_point_u64(n, &mut old)?;
        sobol_point_u64_with(&table, n, &mut new)?;
        assert_eq!(old, new);
        let mut old_f = vec![0.0_f64; dim];
        let mut new_f = old_f.clone();
        sobol_point(n, &mut old_f)?;
        sobol_point_with(&table, n, &mut new_f)?;
        assert!(
            old_f
                .iter()
                .zip(new_f)
                .all(|(x, y)| x.to_bits() == y.to_bits())
        );
        let start = n.min(u64::MAX - 1);
        let mut batch = [0.0_f64; 32];
        sobol_points_with(&table, start, 2, &mut batch)?;
        for (index, row) in (start..=start + 1).zip(batch.chunks_exact(16)) {
            let mut point = [0.0_f64; 16];
            sobol_point_with(&table, index, &mut point)?;
            assert!(
                row.iter()
                    .zip(point)
                    .all(|(x, y)| x.to_bits() == y.to_bits())
            );
        }
    }
    Ok(())
}

#[test]
fn consecutive_batches_match_points() -> Result<(), Error> {
    let table = SobolTable::<16>::new(16)?;
    for start in [0, (1 << 63) - 32768, u64::MAX - 65535] {
        let mut batch = vec![0.0_f64; 16 * 65536];
        sobol_points_with(&table, start, 65536, &mut batch)?;
        for (offset, row) in batch.chunks_exact(16).enumerate() {
            let mut point = [0.0_f64; 16];
            sobol_point_with(&table, start + u64::try_from(offset).unwrap(), &mut point)?;
            assert!(
                row.iter()
                    .zip(point)
                    .all(|(x, y)| x.to_bits() == y.to_bits())
            );
        }
    }
    Ok(())
}

#[test]
fn invalid_inputs_leave_output_unchanged() -> Result<(), Error> {
    for dim in [0, MAX_DIMENSION + 1, 17] {
        assert!(matches!(
            SobolTable::<16>::new(dim),
            Err(Error::InvalidInput { name: "dim", .. })
        ));
    }
    let table = SobolTable::<16>::new(3)?;
    let mut out = [0.25_f64; 6];
    assert!(matches!(
        sobol_points_with(&table, u64::MAX, 2, &mut out),
        Err(Error::InvalidInput { name: "start", .. })
    ));
    assert!(matches!(
        sobol_points_with(&table, 0, usize::MAX, &mut out),
        Err(Error::InvalidInput { name: "count", .. })
    ));
    assert!(matches!(
        sobol_points_with(&table, 0, 1, &mut out),
        Err(Error::LengthMismatch { name: "out", .. })
    ));
    assert!(matches!(
        sobol_point_with(&table, 0, &mut out),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(out.iter().all(|x| x.to_bits() == 0.25_f64.to_bits()));
    sobol_points_with::<f64, 16>(&table, u64::MAX, 0, &mut [])?;
    assert!(sobol_point_u64_with(&table, 0, &mut []).is_err());
    Ok(())
}
