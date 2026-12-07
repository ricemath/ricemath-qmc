//! SVERIF evidence: document completeness and sampled range/error contracts.
use ricemath_qmc::{Error, Float, halton_point, lattice_point, radical_inverse, unit_from_u64};
use std::fs;

#[test]
fn given_dod_when_report_read_then_every_statement_has_evidence() {
    let root = env!("CARGO_MANIFEST_DIR");
    let dod = fs::read_to_string(format!("{root}/docs/sverif/dod.md")).unwrap();
    let report = fs::read_to_string(format!("{root}/docs/sverif/report.md")).unwrap();
    for line in dod.lines().filter(|s| s.starts_with("| D")) {
        let id = line.split('|').nth(1).unwrap().trim();
        let prefix = format!("| {id} | ");
        let row = report
            .lines()
            .find(|s| s.starts_with(&prefix))
            .unwrap_or_else(|| panic!("missing {id}"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(matches!(cells[2], "yes" | "no" | "SKIPPED"), "{row}");
        assert!(!cells[3].is_empty(), "{row}");
    }
    let last: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(last.len(), 4);
    assert_eq!(last[0], "SVERIF:");
    assert!(matches!(last[1], "A" | "B" | "C" | "D" | "F"));
    assert_eq!(last[2].len(), 10);
    assert_eq!(last[3].len(), 40);
}

fn edges<T: Float>() {
    for b in [2, 3, u32::MAX] {
        for n in [0, 1, 1 << 32, 1 << 53, u64::MAX] {
            let y = radical_inverse::<T>(n, b).unwrap().to_f64();
            assert!((0.0..1.0).contains(&y));
        }
    }
    for b in [0, 1] {
        let error = radical_inverse::<T>(0, b).unwrap_err();
        assert!(matches!(error, Error::InvalidInput { name: "base", .. }));
        assert!(error.to_string().contains("base"));
    }
    for dim in [1, 1000] {
        halton_point(u64::MAX, &mut vec![T::ZERO; dim]).unwrap();
    }
    for dim in [0, 1001] {
        assert!(matches!(
            halton_point(0, &mut vec![T::ZERO; dim]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
    }
    let error = lattice_point(0, 1, &[], &mut [T::ZERO]).unwrap_err();
    assert!(matches!(
        error,
        Error::LengthMismatch {
            name: "generator",
            expected: 1,
            got: 0
        }
    ));
    assert!(error.to_string().contains("generator"));
}

#[test]
fn given_range_ends_when_called_then_values_and_error_fields_hold() {
    edges::<f32>();
    edges::<f64>();
    assert_eq!(
        unit_from_u64::<f32>(u64::MAX).to_bits(),
        1.0_f32.to_bits() - 1
    );
}

#[test]
fn given_fresh_indices_when_sequences_compared_then_first_coordinates_agree() {
    for n in 701..1701 {
        let mut halton = [0.0_f64];
        let mut sobol = [0.0_f64];
        halton_point(n, &mut halton).unwrap();
        ricemath_qmc::sobol_point(n, &mut sobol).unwrap();
        assert_eq!(halton[0], ricemath_qmc::van_der_corput(n));
        assert_eq!(sobol[0], halton[0]);
    }
}

#[test]
fn given_random_inputs_when_scrambled_then_sample_is_injective() {
    let outputs: std::collections::HashSet<_> = (0..65536)
        .map(|n| ricemath_qmc::owen_scramble_u64(ricemath_qmc::mix64(n), 39))
        .collect();
    assert_eq!(outputs.len(), 65536);
}

#[test]
fn given_followups_when_read_then_each_block_has_testable_criteria() {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/sverif/followups.md"
    ))
    .unwrap();
    let blocks: Vec<_> = text.split("KEY_TAIL: ").skip(1).collect();
    assert!((1..=6).contains(&blocks.len()));
    for (index, block) in blocks.iter().enumerate() {
        assert!(block.starts_with(&format!("SVERIF-FIX-{}-", index + 1)));
        for field in [
            "TITLE:",
            "SIZE: m",
            "DEPENDS_ON: none",
            "TEXT:",
            "CRITERIA:",
            "Pass when:",
        ] {
            assert!(block.contains(field), "missing {field}");
        }
        let criteria: Vec<_> = block
            .lines()
            .filter(|s| s.starts_with(|c: char| c.is_ascii_digit()))
            .collect();
        assert!((2..=6).contains(&criteria.len()));
        for line in criteria {
            assert!(line.contains("Given ") && line.contains("When ") && line.contains("Then "));
            assert!(line.contains("tests/"));
        }
    }
}

#[test]
fn given_fresh_table_when_read_then_provenance_and_all_specs_are_present() {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    for label in [
        "generator:",
        "version:",
        "date:",
        "Python:",
        "mpmath:",
        "numpy:",
        "scipy:",
    ] {
        assert!(
            text.lines()
                .filter(|line| line.starts_with('#'))
                .any(|line| line.contains(label)),
            "missing {label}"
        );
    }
    for entry in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let spec = fs::read_to_string(entry.unwrap().path()).unwrap();
        let functions = spec
            .lines()
            .find_map(|line| line.strip_prefix("functions: ["))
            .unwrap();
        for function in functions.trim_end_matches(']').split(',').map(str::trim) {
            for kind in ["f32", "f64"] {
                assert!(
                    text.lines()
                        .any(|line| line.starts_with(&format!("{function}\t{kind}\t"))),
                    "missing {function} {kind}"
                );
            }
        }
    }
}

fn fresh_replay<T: Float>() {
    use ricemath_qmc::{
        batch, discrepancy as disc, discrepancy_periodic as periodic, hash, lattice, owen,
        owen_sobol, permuted, radical, sobol, sobol_table::SobolTable,
    };
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let kind = if T::MANTISSA_DIGITS == 24 {
        "f32"
    } else {
        "f64"
    };
    let mut count = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 12);
        if r[1] != kind {
            continue;
        }
        count += 1;
        let n: u64 = r[2].parse().unwrap();
        let a: u64 = r[3].parse().unwrap();
        let b: u64 = r[4].parse().unwrap();
        let dim: usize = r[5].parse().unwrap();
        let parse = |s: &str| -> Vec<T> {
            if s == "-" {
                vec![]
            } else {
                s.split(',')
                    .map(|v| T::from_f64(v.parse().unwrap()))
                    .collect()
            }
        };
        let p = parse(r[6]);
        let w = parse(r[7]);
        let g: Vec<u64> = if r[6] == "-" {
            vec![]
        } else if matches!(
            r[0],
            "lattice_point"
                | "shifted_lattice_point"
                | "embedded_lattice_point"
                | "embedded_lattice_point_u64"
                | "lattice_criterion"
        ) {
            r[6].split(',').map(|v| v.parse().unwrap()).collect()
        } else {
            vec![]
        };
        let mut out = vec![T::ZERO; dim];
        let mut ints = vec![0_u64; dim];
        let mut integer_values: Option<Vec<u128>> = None;
        let table = SobolTable::<3>::new(dim).unwrap();
        match r[0] {
            "mix64" => integer_values = Some(vec![u128::from(hash::mix64(n))]),
            "dimension_seed" => {
                integer_values = Some(vec![u128::from(hash::dimension_seed(n, dim))])
            }
            "nth_prime" => {
                integer_values = Some(vec![u128::from(
                    ricemath_qmc::nth_prime(n as usize).unwrap(),
                )])
            }
            "radical_inverse_exact" => {
                let (num, den) = radical::radical_inverse_exact(n, a as u32).unwrap();
                integer_values = Some(vec![num, den]);
            }
            "unit_from_u64" => out = vec![unit_from_u64(n)],
            "van_der_corput" => out = vec![radical::van_der_corput(n)],
            "radical_inverse" => out = vec![radical_inverse(n, a as u32).unwrap()],
            "scrambled_radical_inverse" => {
                out = vec![permuted::scrambled_radical_inverse(n, a as u32, b).unwrap()]
            }
            "permuted_radical_inverse" => {
                out = vec![permuted::permuted_radical_inverse(n, a as u32, b).unwrap()]
            }
            "owen_scramble_u64" => {
                integer_values = Some(vec![u128::from(owen::owen_scramble_u64(n, a))])
            }
            "owen_van_der_corput" => out = vec![owen::owen_van_der_corput(n, a)],
            "halton_point" => halton_point(n, &mut out).unwrap(),
            "scrambled_halton_point" => permuted::scrambled_halton_point(n, a, &mut out).unwrap(),
            "permuted_halton_point" => permuted::permuted_halton_point(n, a, &mut out).unwrap(),
            "leaped_halton_point" => permuted::leaped_halton_point(n, a, &mut out).unwrap(),
            "hammersley_point" => batch::hammersley_point(n, a, &mut out).unwrap(),
            "halton_points" => {
                out.resize(dim * a as usize, T::ZERO);
                batch::halton_points(n, dim, &mut out).unwrap();
            }
            "sobol_point" => sobol::sobol_point(n, &mut out).unwrap(),
            "sobol_point_with" => sobol::sobol_point_with(&table, n, &mut out).unwrap(),
            "sobol_points_with" => {
                out.resize(dim * a as usize, T::ZERO);
                sobol::sobol_points_with(&table, n, a as usize, &mut out).unwrap();
            }
            "sobol_point_u64" => sobol::sobol_point_u64(n, &mut ints).unwrap(),
            "sobol_point_u64_with" => sobol::sobol_point_u64_with(&table, n, &mut ints).unwrap(),
            "owen_sobol_point" => owen_sobol::owen_sobol_point(n, a, &mut out).unwrap(),
            "digital_shift_sobol_point" => {
                owen_sobol::digital_shift_sobol_point(n, a, &mut out).unwrap()
            }
            "lms_sobol_point" => owen_sobol::lms_sobol_point(n, a, &mut out).unwrap(),
            "lms_sobol_point_u64" => owen_sobol::lms_sobol_point_u64(n, a, &mut ints).unwrap(),
            "interlaced_sobol_point" => {
                sobol::interlaced_sobol_point(n, a as u32, &mut out).unwrap()
            }
            "interlaced_sobol_point_u64" => {
                sobol::interlaced_sobol_point_u64(n, a as u32, &mut ints).unwrap()
            }
            "lattice_point" => lattice_point(n, a, &g, &mut out).unwrap(),
            "shifted_lattice_point" => {
                lattice::shifted_lattice_point(n, a, &g, &w, &mut out).unwrap()
            }
            "korobov_generator" => lattice::korobov_generator(n, a, &mut ints).unwrap(),
            "embedded_lattice_point" => {
                lattice::embedded_lattice_point(n, a as u32, &g, &mut out).unwrap()
            }
            "embedded_lattice_point_u64" => {
                lattice::embedded_lattice_point_u64(n, a as u32, &g, &mut ints).unwrap()
            }
            "lattice_criterion" => out = vec![lattice::lattice_criterion(a, &g, &w).unwrap()],
            "cbc_generator" => {
                let value =
                    lattice::cbc_generator(a, &w, &mut ints, &mut vec![T::ZERO; a as usize])
                        .unwrap();
                let expected: Vec<_> = r[8].split(',').collect();
                for (got, want) in ints.iter().zip(&expected) {
                    assert_eq!(*got, want.parse::<u64>().unwrap(), "{line}");
                }
                out = vec![value];
            }
            "l2_star_discrepancy_squared" => {
                out = vec![disc::l2_star_discrepancy_squared(&p, dim).unwrap()]
            }
            "centered_discrepancy_squared" => {
                out = vec![disc::centered_discrepancy_squared(&p, dim).unwrap()]
            }
            "wrap_around_discrepancy_squared" => {
                out = vec![periodic::wrap_around_discrepancy_squared(&p, dim).unwrap()]
            }
            "mixture_discrepancy_squared" => {
                out = vec![periodic::mixture_discrepancy_squared(&p, dim).unwrap()]
            }
            "weighted_l2_star_discrepancy_squared" => {
                out = vec![disc::weighted_l2_star_discrepancy_squared(&p, dim, &w).unwrap()]
            }
            "weighted_centered_discrepancy_squared" => {
                out = vec![disc::weighted_centered_discrepancy_squared(&p, dim, &w).unwrap()]
            }
            "symmetric_discrepancy_squared" => {
                out = vec![disc::symmetric_discrepancy_squared(&p, dim).unwrap()]
            }
            "unanchored_discrepancy_squared" => {
                out = vec![disc::unanchored_discrepancy_squared(&p, dim).unwrap()]
            }
            "star_discrepancy_1d" => {
                out = vec![disc::star_discrepancy_1d(&p, &mut vec![T::ZERO; p.len()]).unwrap()]
            }
            "star_discrepancy_2d" => {
                out = vec![disc::star_discrepancy_2d(&p, &mut vec![T::ZERO; p.len()]).unwrap()]
            }
            name => panic!("unhandled {name}"),
        }
        if r[0].contains("point_u64") || r[0] == "korobov_generator" {
            integer_values = Some(ints.into_iter().map(u128::from).collect());
        }
        if let Some(values) = integer_values {
            let expected: Vec<u128> = r[8].split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(values, expected, "{line}");
            if r[11] != "-" {
                assert_eq!(
                    values,
                    r[11]
                        .split(',')
                        .map(|v| v.parse::<u128>().unwrap())
                        .collect::<Vec<_>>(),
                    "X {line}"
                );
            }
        } else {
            let k: f64 = r[9].parse().unwrap();
            let scale: f64 = r[10].parse().unwrap();
            for column in [8, 11] {
                if r[column] == "-" {
                    continue;
                }
                let mut expected: Vec<f64> =
                    r[column].split(',').map(|v| v.parse().unwrap()).collect();
                if r[0] == "cbc_generator" {
                    expected = vec![*expected.last().unwrap()];
                }
                assert_eq!(out.len(), expected.len());
                for (got, want) in out.iter().zip(expected) {
                    if k == 0.0 {
                        assert_eq!(got.to_f64().to_bits(), want.to_bits(), "{column}: {line}");
                    } else {
                        assert!(
                            (got.to_f64() - want).abs() <= k * T::EPSILON.to_f64() * scale,
                            "{column}: got={got:?} {line}"
                        );
                    }
                    if k == 0.0 {
                        assert!((0.0..1.0).contains(&got.to_f64()));
                    }
                }
            }
        }
    }
    assert_eq!(count, 135);
}

#[test]
fn given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold() {
    fresh_replay::<f32>();
    fresh_replay::<f64>();
}
