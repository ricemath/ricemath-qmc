//! Concurrent fixture calls and shared Sobol table reads preserve codes, bits, and details.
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
        macro_rules! fields {
            () => {{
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
            }};
        }
        fields!()
    }
    fn run(r: &Row, cases: &[Row], sets: &[Row]) -> (i32, Vec<u64>, RmQmcErrorDetail) {
        let (n, a, b) = (number(r, "n"), number(r, "a"), number(r, "b"));
        let dim = usize::try_from(number(r, "dim")).unwrap();
        let scalar = r["function"] == "l2_star_discrepancy_squared";
        let mut out = vec![f64::from_bits(0x7ff8_a5a5_a5a5_a5a5); if scalar { 1 } else { dim }];
        let mut d = detail();
        macro_rules! invoke {
            ($c:ident, ($($arg:expr),*), ($($length:expr),*)) => {{
                // SAFETY: input slices are live, and output and detail are exclusive per call.
                unsafe { $c($($arg,)* out.as_mut_ptr(), $($length,)* &raw mut d) }
            }};
        }
        let code = match r["function"] {
            "halton_point" => invoke! { rm_qmc_halton_point, (n), (out.len()) },
            "scrambled_halton_point" => {
                invoke! { rm_qmc_scrambled_halton_point, (n, b), (out.len()) }
            }
            "lattice_point" => {
                let case = cases.iter().find(|c| c["case"] == r["case"]).unwrap();
                let g: Vec<u64> = case["generator"]
                    .split(',')
                    .map(|v| v.parse::<u64>().unwrap())
                    .collect();
                invoke! { rm_qmc_lattice_point, (n, a, g.as_ptr(), g.len()), (out.len()) }
            }
            "l2_star_discrepancy_squared" => {
                let p: Vec<f64> = sets
                    .iter()
                    .filter(|p| p["set"] == r["set"])
                    .flat_map(|p| p["point"].split(',').map(|v| v.parse::<f64>().unwrap()))
                    .collect();
                invoke! { rm_qmc_l2_star_discrepancy_squared, (p.as_ptr(), p.len(), dim), () }
            }
            _ => panic!("unexpected call: {r:?}"),
        };
        (code, out.into_iter().map(f64::to_bits).collect(), d)
    }
    fn sobol(table: &RmQmcSobolTable, n: u64) -> (i32, Vec<u64>, RmQmcErrorDetail) {
        let mut out = [f64::from_bits(0x7ff8_a5a5_a5a5_a5a5); 8];
        let mut d = detail();
        // SAFETY: table is initialized and immutable; output and detail are local.
        let code =
            unsafe { rm_qmc_sobol_point_with(table, n, out.as_mut_ptr(), out.len(), &raw mut d) };
        (code, out.into_iter().map(f64::to_bits).collect(), d)
    }
    macro_rules! concurrent {
        ($count:expr, $run:expr) => {{
            let run = &$run;
            let baseline: Vec<_> = (0..$count).map(run).collect();
            assert!(baseline.iter().any(|r| r.0 != 0));
            std::thread::scope(|scope| {
                for thread in 0..4 {
                    let baseline = &baseline;
                    scope.spawn(move || {
                        for round in 0..3 {
                            for offset in 0..baseline.len() {
                                let i =
                                    (offset + thread * baseline.len() / 4 + round) % baseline.len();
                                assert_eq!(
                                    run(i),
                                    baseline[i],
                                    "thread {thread}, round {round}, call {i}"
                                );
                            }
                        }
                    });
                }
            });
        }};
    }
    #[test]
    fn threads() {
        let cases = rows(include_str!("../../tests/fixtures/cases.tsv"));
        let sets = rows(include_str!("../../tests/fixtures/sets.tsv"));
        let mut calls = rows(include_str!("../../tests/fixtures/points.tsv"));
        calls.retain(|r| {
            matches!(
                r["function"],
                "halton_point" | "scrambled_halton_point" | "lattice_point"
            ) && matches!(r["j"], "0" | "-")
        });
        calls.extend(
            rows(include_str!("../../tests/fixtures/discrepancy.tsv"))
                .into_iter()
                .filter(|r| r["function"] == "l2_star_discrepancy_squared"),
        );
        let mut table = Box::<RmQmcSobolTable>::new_uninit();
        let mut d = detail();
        // SAFETY: allocation is aligned exclusive table storage, separate from detail.
        let code = unsafe { rm_qmc_sobol_table_init(8, table.as_mut_ptr(), &raw mut d) };
        assert_eq!(code, 0);
        // SAFETY: successful initialization wrote the entire table.
        let table = unsafe { table.assume_init() };
        concurrent! { calls.len() + 256, |i| if i < calls.len() { run(&calls[i], &cases, &sets) } else { sobol(&table, u64::try_from(i - calls.len()).unwrap()) } }
        eprintln!(
            "{} fixture calls and 256 shared-table calls per round; 4 threads, 3 rounds",
            calls.len()
        );
    }
}
