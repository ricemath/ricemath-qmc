//! Concurrent fixture calls and immutable Sobol table reads have independent outputs and details.
#[cfg(test)]
mod tests {
    use ricemath_qmc_capi::*;
    use std::collections::BTreeMap;
    type Row = BTreeMap<&'static str, &'static str>;
    fn rows(text: &'static str) -> Vec<Row> {
        let mut lines = text.lines().filter(|s| !s.starts_with('#'));
        let names: Vec<_> = lines.next().unwrap().split('\t').collect();
        lines
            .map(|s| names.iter().copied().zip(s.split('\t')).collect())
            .collect()
    }
    fn number(r: &Row, key: &str) -> u64 {
        r.get(key)
            .filter(|v| **v != "-")
            .map_or(0, |v| v.parse::<u64>().unwrap())
    }
    fn detail() -> RmQmcErrorDetail {
        RmQmcErrorDetail {
            code: 91,
            set: 91,
            expected: 91,
            found: 91,
            index: 91,
            expected_value: 91.0,
            found_value: 91.0,
            field: [91; 32],
            reason: [91; 128],
        }
    }
    #[derive(Debug)]
    struct Call {
        row: Row,
        generator: Vec<u64>,
        points: Vec<f64>,
    }
    impl Call {
        fn run(&self) -> (i32, Vec<u64>, RmQmcErrorDetail) {
            let r = &self.row;
            let (n, a, b) = (number(r, "n"), number(r, "a"), number(r, "b"));
            let dim = usize::try_from(number(r, "dim")).unwrap();
            let mut out = vec![
                f64::from_bits(0x7ff8_a5a5_a5a5_a5a5);
                if self.points.is_empty() { dim } else { 1 }
            ];
            let mut d = detail();
            macro_rules! invoke {
            ($c:ident, $($arg:expr),*) => {{
                // SAFETY: all input slices are live; output and detail are exclusive per call.
                unsafe { $c($($arg,)* out.as_mut_ptr(), out.len(), &raw mut d) }
            }};
        }
            let code = match r["function"] {
                "halton_point" => invoke! { rm_qmc_halton_point, n },
                "scrambled_halton_point" => invoke! { rm_qmc_scrambled_halton_point, n, b },
                "lattice_point" => {
                    invoke! { rm_qmc_lattice_point, n, a, self.generator.as_ptr(), self.generator.len() }
                }
                "l2_star_discrepancy_squared" => {
                    // SAFETY: input is readable and the scalar output and detail are exclusive.
                    unsafe {
                        rm_qmc_l2_star_discrepancy_squared(
                            self.points.as_ptr(),
                            self.points.len(),
                            dim,
                            out.as_mut_ptr(),
                            &raw mut d,
                        )
                    }
                }
                _ => panic!("unexpected call"),
            };
            (code, out.into_iter().map(f64::to_bits).collect(), d)
        }
    }
    fn sobol(table: &RmQmcSobolTable, n: u64) -> (i32, Vec<u64>, RmQmcErrorDetail) {
        let mut out = [f64::from_bits(0x7ff8_a5a5_a5a5_a5a5); 8];
        let mut d = detail();
        // SAFETY: table is initialized and shared immutably; output and detail are local.
        let code =
            unsafe { rm_qmc_sobol_point_with(table, n, out.as_mut_ptr(), out.len(), &raw mut d) };
        (code, out.into_iter().map(f64::to_bits).collect(), d)
    }
    #[test]
    fn threads() {
        let cases = rows(include_str!("../../tests/fixtures/cases.tsv"));
        let sets = rows(include_str!("../../tests/fixtures/sets.tsv"));
        let mut calls = Vec::new();
        for r in rows(include_str!("../../tests/fixtures/points.tsv"))
            .into_iter()
            .filter(|r| {
                matches!(
                    r["function"],
                    "halton_point" | "scrambled_halton_point" | "lattice_point"
                ) && matches!(r["j"], "0" | "-")
            })
        {
            let generator =
                cases
                    .iter()
                    .find(|c| c["case"] == r["case"])
                    .map_or_else(Vec::new, |c| {
                        c["generator"]
                            .split(',')
                            .map(|v| v.parse::<u64>().unwrap())
                            .collect()
                    });
            calls.push(Call {
                row: r,
                generator,
                points: Vec::new(),
            });
        }
        for r in rows(include_str!("../../tests/fixtures/discrepancy.tsv"))
            .into_iter()
            .filter(|r| r["function"] == "l2_star_discrepancy_squared")
        {
            let points = sets
                .iter()
                .filter(|p| p["set"] == r["set"])
                .flat_map(|p| p["point"].split(',').map(|v| v.parse::<f64>().unwrap()))
                .collect();
            calls.push(Call {
                row: r,
                generator: Vec::new(),
                points,
            });
        }
        let baseline: Vec<_> = calls.iter().map(Call::run).collect();
        assert!(baseline.iter().any(|r| r.0 != 0));
        let mut table = Box::<RmQmcSobolTable>::new_uninit();
        let mut d = detail();
        // SAFETY: the allocation holds exclusive aligned table storage, separate from detail.
        assert_eq!(
            unsafe { rm_qmc_sobol_table_init(8, table.as_mut_ptr(), &raw mut d) },
            0
        );
        // SAFETY: successful initialization wrote the table.
        let table = unsafe { table.assume_init() };
        let sobol_baseline: Vec<_> = (0..256).map(|n| sobol(&table, n)).collect();
        std::thread::scope(|scope| {
            for thread in 0..4 {
                let (calls, baseline, table, sobol_baseline) =
                    (&calls, &baseline, &table, &sobol_baseline);
                scope.spawn(move || {
                    for round in 0..3 {
                        for offset in 0..calls.len() {
                            let i = (offset + thread * calls.len() / 4 + round) % calls.len();
                            assert_eq!(
                                calls[i].run(),
                                baseline[i],
                                "thread {thread} round {round}: {:?}",
                                calls[i]
                            );
                        }
                        for offset in 0..256 {
                            let i = (offset + thread * 64 + round) % 256;
                            assert_eq!(sobol(table, u64::try_from(i).unwrap()), sobol_baseline[i]);
                        }
                    }
                });
            }
        });
        eprintln!(
            "{} fixture calls and 256 shared-table calls per round; 4 threads, 3 rounds",
            calls.len()
        );
    }
}
