//! SVERIF evidence: document completeness and sampled range/error contracts.
use ricemath_qmc::{Error, Float, halton_point, lattice_point, radical_inverse, unit_from_u64};
use ricemath_qmc::{
    batch, discrepancy as disc, discrepancy_periodic as periodic, hash, lattice, owen, owen_sobol,
    permuted, radical, sobol, sobol_table::SobolTable,
};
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
                                    text.lines()struct FreshCall<'a, T> {
                    r: &'a [&'a str], line: &'a str, n: u64, a: u64, b: u64, dim: usize,
                    p: Vec<T>, w: Vec<T>, g: Vec<u64>, out: Vec<T>, ints: Vec<u64>, integer_values: Option<Vec<u128>>,
                }
                impl<'a, T: Float> FreshCall<'a, T> {
                fn new(r: &'a [&'a str], line: &'a str) -> Self {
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
                        let out = vec![T::ZERO; dim];
                        let ints = vec![0_u64; dim];
                        let integer_values: Option<Vec<u128>> = None;
                Self { r, line, n, a, b, dim, p, w, g, out, ints, integer_values }
                }
                fn call0(self) -> Self {
                let Self { r, line, n, a, b, dim, p, w, g, mut out, mut ints, mut integer_values } = self;
                match r[0] {
                "mix64" => integer_values = Some(vec![u128::from(hash::mix64(n))]),
                            "dimension_seed" => {
                                integer_values = Some(vec![u128::from(hash::dimension_seed(n, dim))]);
                            }
                            "nth_prime" => {
                                integer_values = Some(vec![u128::from(
                                    ricemath_qmc::nth_prime(usize::try_from(n).unwrap()).unwrap(),
                                )]);
                            }
                            "radical_inverse_exact" => {
                                let (num, den) = radical::radical_inverse_exact(n, u32::try_from(a).unwrap()).unwrap();
                                integer_values = Some(vec![num, den]);
                            }
                            "unit_from_u64" => out = vec![unit_from_u64(n)],
                            "van_der_corput" => out = vec![radical::van_der_corput(n)],
                            "radical_inverse" => out = vec![radical_inverse(n, u32::try_from(a).unwrap()).unwrap()],
                            "scrambled_radical_inverse" => {
                                out = vec![permuted::scrambled_radical_inverse(n, u32::try_from(a).unwrap(), b).unwrap()]
                            }
                            "permuted_radical_inverse" => {
                                out = vec![permuted::permuted_radical_inverse(n, u32::try_from(a).unwrap(), b).unwrap()]
                            }
                            "owen_scramble_u64" => {
                                integer_values = Some(vec![u128::from(owen::owen_scramble_u64(n, a))]);
                            }
                            "owen_van_der_corput" => out = vec![owen::owen_van_der_corput(n, a)],
                _ => return Self { r, line, n, a, b, dim, p, w, g, out, ints, integer_values }.call1(),
                }
                Self { r, line, n, a, b, dim, p, w, g, out, ints, integer_values }
                }
                fn call1(self) -> Self {
                let Self { r, line, n, a, b, dim, p, w, g, mut out, mut ints, mut integer_values } = self;
                let table = SobolTable::<3>::new(dim).unwrap();
                match r[0] {
                            "halton_point" => halton_point(n, &mut out).unwrap(),
                            "scrambled_halton_point" => permuted::scrambled_halton_point(n, a, &mut out).unwrap(),
                            "permuted_halton_point" => permuted::permuted_halton_point(n, a, &mut out).unwrap(),
                            "leaped_halton_point" => permuted::leaped_halton_point(n, a, &mut out).unwrap(),
                            "hammersley_point" => batch::hammersley_point(n, a, &mut out).unwrap(),
                            "halton_points" => {
                                out.resize(dim * usize::try_from(a).unwrap(), T::ZERO);
                                batch::halton_points(n, dim, &mut out).unwrap();
                            }
                            "sobol_point" => sobol::sobol_point(n, &mut out).unwrap(),
                            "sobol_point_with" => sobol::sobol_point_with(&table, n, &mut out).unwrap(),
                            "sobol_points_with" => {
                                out.resize(dim * usize::try_from(a).unwrap(), T::ZERO);
                                sobol::sobol_points_with(&table, n, usize::try_from(a).unwrap(), &mut out).unwrap();
                            }
                            "sobol_point_u64" => sobol::sobol_point_u64(n, &mut ints).unwrap(),
                            "sobol_point_u64_with" => sobol::sobol_point_u64_with(&table, n, &mut ints).unwrap(),
                            "owen_sobol_point" => owen_sobol::owen_sobol_point(n, a, &mut out).unwrap(),
                _ => return Self { r, line, n, a, b, dim, p, w, g, out, ints, integer_values }.call2(),
                }
                Self { r, line, n, a, b, dim, p, w, g, out, ints, integer_values }
                }
                fn call2(self) -> Self {
                let Self { r, line, n, a, b, dim, p, w, g, mut out, mut ints, mut integer_values } = self;
                match r[0] {
                            "digital_shift_sobol_point" => {
                                owen_sobol::digital_shift_sobol_point(n, a, &mut out).unwrap();
                            }
                            "lms_sobol_point" => owen_sobol::lms_sobol_point(n, a, &mut out).unwrap(),
                            "lms_sobol_point_u64" => owen_sobol::lms_sobol_point_u64(n, a, &mut ints).unwrap(),
                            "interlaced_sobol_point" => {
                                sobol::interlaced_sobol_point(n, u32::try_from(a).unwrap(), &mut out).unwrap();
                            }
                            "interlaced_sobol_point_u64" => {
                                sobol::interlaced_sobol_point_u64(n, u32::try_from(a).unwrap(), &mut ints).unwrap();
                            }
                            "lattice_point" => lattice_point(n, a, &g, &mut out).unwrap(),
                            "shifted_lattice_point" => {
                                lattice::shifted_lattice_point(n, a, &g, &w, &mut out).unwrap();
                            }
                            "korobov_generator" => lattice::korobov_generator(n, a, &mut ints).unwrap(),
                            "embedded_lattice_point" => {
                                lattice::embedded_lattice_point(n, u32::try_from(a).unwrap(), &g, &mut out).unwrap();
                            }
                            "embedded_lattice_point_u64" => {
                                lattice::embedded_lattice_point_u64(n, u32::try_from(a).unwrap(), &g, &mut ints).unwrap();
                            }
                            "lattice_criterion" => out = vec![lattice::lattice_criterion(a, &g, &w).unwrap()],
                            "cbc_generator" => {
                                let value =
                                    lattice::cbc_generator(a, &w, &mut ints, &mut vec![T::ZERO; usize::try_from(a).unwrap()])
                                        .unwrap();
                                let expected: Vec<_> = r[8].split(',').collect();
                                for (got, want) in ints.iter().zip(&expected) {
                                    assert_eq!(*got, want.parse::<u64>().unwrap(), "{line}");
                                }
                                out = vec![value];
                            }
                _ => return Self { r, line, n, a, b, dim, p, w, g, out, ints, integer_values }.call3(),
                }
                Self { r, line, n, a, b, dim, p, w, g, out, ints, integer_values }
                }
                fn call3(self) -> Self {
                let Self { r, line, n, a, b, dim, p, w, g, mut out, mut ints, mut integer_values } = self;
                match r[0] {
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
                _ => panic!("unhandled {}", r[0]),
                }
                Self { r, line, n, a, b, dim, p, w, g, out, ints, integer_values }
                }
                fn verify(self) {
                let Self { r, line, out, ints, mut integer_values, .. } = self;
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
                }
                fn fresh_replay<T: Float>() {
                    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/sverif/generated/fresh_points.tsv")).unwrap();
                    let kind = if T::MANTISSA_DIGITS == 24 { "f32" } else { "f64" };
                    let mut count = 0;
                    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
                        let r: Vec<_> = line.split('\t').collect();
                        assert_eq!(r.len(), 12);
                        if r[1] == kind { FreshCall::<T>::new(&r, line).call0().verify(); count += 1; }
                    }
                    assert_eq!(count, 90);
                }

                                        .any(|line| line.starts_with(&format!("{function}\t{kind}\t"))),
                                    "missing {function} {kind}"
                                );
            }
        }
    }
}

#[test]
fn given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold() {
    fresh_replay::<f32>();
    fresh_replay::<f64>();
}

#[test]
fn given_prior_tables_when_inputs_rounded_then_fresh_keys_do_not_overlap() {
    use std::collections::HashSet;
    let mut indices = HashSet::new();
    let mut primes = HashSet::new();
    let mut floats = HashSet::new();
    for folder in ["fixtures", "data"] {
        for entry in fs::read_dir(format!("{}/tests/{folder}", env!("CARGO_MANIFEST_DIR"))).unwrap()
        {
            let path = entry.unwrap().path();
            if path.extension().and_then(|v| v.to_str()) != Some("tsv") {
                continue;
            }
            let text = fs::read_to_string(path).unwrap();
            let mut lines = text
                .lines()
                .filter(|l| !l.starts_with('#') && !l.is_empty());
            let names: Vec<_> = lines.next().unwrap().split('\t').collect();
            for line in lines {
                let cells: Vec<_> = line.split('\t').collect();
                for (name, cell) in names.iter().zip(&cells) {
                    if matches!(*name, "n" | "i") {
                        indices.insert(cell.to_string());
                    }
                    if *name == "n" && cells[0] == "nth_prime" {
                        primes.insert(cell.to_string());
                    }
                    if matches!(*name, "point" | "points" | "weights" | "shift" | "x" | "g") {
                        for value in cell.split(',').filter_map(|v| v.parse::<f64>().ok()) {
                            floats.insert(("f64", value.to_bits()));
                            floats.insert((
                                "f32",
                                <f32 as Float>::from_f64(value).to_f64().to_bits(),
                            ));
                        }
                    }
                }
            }
        }
    }
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let mut keys = HashSet::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert!(keys.insert(r[..8].join("\t")), "duplicate fresh row {line}");
        if r[0] == "nth_prime" {
            assert!(!primes.contains(r[2]), "{line}");
        } else if r[0].contains("discrepancy")
            || matches!(r[0], "cbc_generator" | "lattice_criterion")
        {
            let column = if r[0].contains("discrepancy") { 6 } else { 7 };
            for value in r[column].split(',').map(|v| v.parse::<f64>().unwrap()) {
                let rounded = if r[1] == "f32" {
                    <f32 as Float>::from_f64(value).to_f64()
                } else {
                    value
                };
                assert_eq!(
                    rounded.to_bits(),
                    value.to_bits(),
                    "input was not represented: {line}"
                );
                assert!(
                    !floats.contains(&(r[1], rounded.to_bits())),
                    "rounded duplicate: {line}"
                );
            }
        } else {
            assert!(!indices.contains(r[2]), "old index: {line}");
        }
    }
}

fn first_error<V: core::fmt::Debug>(result: Result<V, Error>, field: &str) {
    match result.unwrap_err() {
        Error::InvalidInput { name, .. } | Error::LengthMismatch { name, .. } => {
            assert_eq!(name, field);
        }
        other => panic!("unexpected {other:?}"),
    }
}

// A matrix entry names the first observable error field for one public call.
macro_rules! errors {
    ($call:expr => $field:literal) => {
        first_error($call, $field);
    };
}

fn point_boundaries<T: Float>() {
    use ricemath_qmc::{batch, owen_sobol as os, permuted as per, sobol, sobol_table::SobolTable};
    type Point<T> = fn(u64, &mut [T]) -> Result<(), Error>;
    let functions: [(Point<T>, usize); 12] = [
        (halton_point, 1000),
        (|n, o| per::scrambled_halton_point(n, 71, o), 1000),
        (|n, o| per::leaped_halton_point(n, 1, o), 1000),
        (|n, o| per::permuted_halton_point(n, 71, o), 54),
        (sobol::sobol_point, 1000),
        (|n, o| os::owen_sobol_point(n, 71, o), 1000),
        (|n, o| os::digital_shift_sobol_point(n, 71, o), 1000),
        (|n, o| os::lms_sobol_point(n, 71, o), 1000),
        (|n, o| sobol::interlaced_sobol_point(n, 4, o), 250),
        (|n, o| batch::hammersley_point(n, u64::MAX, o), 1000),
        (|n, o| batch::halton_points(n, o.len(), o), 1000),
        (
            |n, o| sobol::sobol_point_with(&SobolTable::<1>::new(1).unwrap(), n, o),
            1,
        ),
    ];
    for (index, (function, max)) in functions.into_iter().enumerate() {
        for dim in [0, max + 1] {
            let mut out = vec![T::HALF; dim];
            first_error(
                function(0, &mut out),
                if max == 1 {
                    "out"
                } else if index == 10 {
                    "dim"
                } else {
                    "out"
                },
            );
            assert!(out.iter().all(|v| *v == T::HALF));
        }
        for dim in [1, max] {
            function(39, &mut vec![T::ZERO; dim]).unwrap();
        }
        for n in [
            0,
            1,
            (1 << 32) - 1,
            1 << 32,
            (1 << 53) - 1,
            1 << 53,
            u64::MAX - 1,
        ] {
            function(n, &mut [T::ZERO]).unwrap();
        }
    }
}

fn integer_and_batch_boundaries<T: Float>() {
    use ricemath_qmc::{batch, owen_sobol as os, permuted as per, sobol, sobol_table::SobolTable};
    type Point<T> = fn(u64, &mut [T]) -> Result<(), Error>;
    let integer_functions: [(Point<u64>, usize); 2] = [
        (sobol::sobol_point_u64, 1000),
        (|n, o| os::lms_sobol_point_u64(n, 71, o), 1000),
    ];
    for (function, max) in integer_functions {
        for dim in [0, max + 1] {
            errors! { function(0, &mut vec![0; dim]) => "out" }
        }
        for dim in [1, max] {
            function(u64::MAX, &mut vec![0; dim]).unwrap();
        }
    }
    for alpha in [0, 5] {
        errors! { sobol::interlaced_sobol_point::<T>(0, alpha, &mut []) => "alpha" }
        errors! { sobol::interlaced_sobol_point_u64(0, alpha, &mut []) => "alpha" }
    }
    for alpha in 1..=4 {
        sobol::interlaced_sobol_point::<T>(u64::MAX, alpha, &mut [T::ZERO]).unwrap();
        sobol::interlaced_sobol_point_u64(u64::MAX, alpha, &mut [0]).unwrap();
    }
    errors! { per::leaped_halton_point::<T>(u64::MAX, 0, &mut []) => "out" }
    errors! { per::leaped_halton_point::<T>(u64::MAX, 0, &mut [T::HALF]) => "leap" }
    errors! { per::leaped_halton_point::<T>(u64::MAX, u64::MAX, &mut [T::HALF]) => "n" }
    for base in [0, 1, 4, 7920] {
        errors! { per::scrambled_radical_inverse::<T>(0, base, 0) => "base" }
    }
    for base in [0, 1, 4, 257] {
        errors! { per::permuted_radical_inverse::<T>(0, base, 0) => "base" }
    }
    for base in [2, 7919] {
        per::scrambled_radical_inverse::<T>(u64::MAX, base, 0).unwrap();
    }
    for base in [2, 251] {
        per::permuted_radical_inverse::<T>(u64::MAX, base, 0).unwrap();
    }
    let table = SobolTable::<2>::new(2).unwrap();
    for dim in [0, 3, 1001] {
        errors! { SobolTable::<2>::new(dim).map(|_| ()) => "dim" }
    }
    for count in [0, 1] {
        sobol::sobol_points_with(&table, u64::MAX, count, &mut vec![T::ZERO; count * 2]).unwrap();
    }
    errors! { sobol::sobol_points_with::<T, 2>(&table, u64::MAX, 2, &mut []) => "out" }
    errors! { sobol::sobol_points_with(&table, u64::MAX, 2, &mut [T::HALF; 4]) => "start" }
    errors! { sobol::sobol_points_with::<T, 2>(&table, 0, usize::MAX, &mut []) => "count" }
    errors! { batch::halton_points::<T>(u64::MAX, 0, &mut []) => "dim" }
    errors! { batch::halton_points(u64::MAX, 2, &mut [T::HALF; 3]) => "out" }
    errors! { batch::halton_points(u64::MAX, 1, &mut [T::HALF; 2]) => "start" }
    errors! { batch::hammersley_point::<T>(0, 0, &mut []) => "out" }
    errors! { batch::hammersley_point(0, 0, &mut [T::HALF]) => "n_points" }
    errors! { batch::hammersley_point(1, 1, &mut [T::HALF]) => "i" }
}

#[test]
fn given_point_ranges_and_competing_errors_when_called_then_first_fields_hold() {
    point_boundaries::<f32>();
    point_boundaries::<f64>();
    integer_and_batch_boundaries::<f32>();
    integer_and_batch_boundaries::<f64>();
}

fn numerical_boundaries<T: Float>() {
    use ricemath_qmc::{discrepancy as d, discrepancy_periodic as p, lattice as l};
    type Discrepancy<T> = fn(&[T], usize) -> Result<T, Error>;
    let discrepancies: [Discrepancy<T>; 6] = [
        d::l2_star_discrepancy_squared,
        d::centered_discrepancy_squared,
        p::wrap_around_discrepancy_squared,
        p::mixture_discrepancy_squared,
        d::symmetric_discrepancy_squared,
        d::unanchored_discrepancy_squared,
    ];
    let invalid = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -f64::EPSILON,
        1.0 + f64::from(f32::EPSILON),
    ];
    for function in discrepancies {
        errors! { function(&[T::from_f64(f64::NAN)], 0) => "dim" }
        errors! { function(&[], 1) => "points" }
        for v in invalid {
            errors! { function(&[T::from_f64(v)], 1) => "points" }
        }
        for v in [
            0.0,
            -0.0,
            1.0,
            f64::from(f32::from_bits(1)),
            f64::from(f32::from_bits(1.0_f32.to_bits() - 1)),
        ] {
            assert!(function(&[T::from_f64(v)], 1).unwrap().is_finite());
        }
    }
    for centered in [false, true] {
        let function = if centered {
            d::weighted_centered_discrepancy_squared::<T>
        } else {
            d::weighted_l2_star_discrepancy_squared::<T>
        };
        errors! { function(&[T::from_f64(f64::NAN)], 0, &[]) => "dim" }
        errors! { function(&[T::from_f64(f64::NAN)], 1, &[]) => "points" }
        errors! { function(&[T::HALF], 1, &[]) => "weights" }
        for v in invalid[..4].iter().copied() {
            errors! { function(&[T::HALF], 1, &[T::from_f64(v)]) => "weights" }
        }
        for v in [0.0, -0.0, 1.0, f64::from(f32::from_bits(1))] {
            assert!(
                function(&[T::HALF], 1, &[T::from_f64(v)])
                    .unwrap()
                    .is_finite()
            );
        }
    }
    for dim in [1, 2] {
        let points = vec![T::HALF; dim];
        let bad = vec![T::from_f64(f64::NAN); dim];
        let mut work = vec![T::HALF; dim];
        if dim == 1 {
            errors! { d::star_discrepancy_1d(&bad, &mut []) => "points" }
            errors! { d::star_discrepancy_1d(&points, &mut []) => "work" }
            d::star_discrepancy_1d(&points, &mut work).unwrap();
        } else {
            errors! { d::star_discrepancy_2d(&bad, &mut []) => "points" }
            errors! { d::star_discrepancy_2d(&points, &mut []) => "work" }
            d::star_discrepancy_2d(&points, &mut work).unwrap();
        }
    }
}

fn lattice_boundaries<T: Float>() {
    use ricemath_qmc::lattice as l;
    for n in [0, 1, u64::MAX] {
        if n == 0 {
            errors! { lattice_point::<T>(0, n, &[], &mut []) => "n_points" }
            errors! { l::shifted_lattice_point::<T>(0, n, &[], &[], &mut []) => "n_points" }
            errors! { l::korobov_generator(0, n, &mut []) => "n_points" }
        } else {
            lattice_point(u64::MAX, n, &[u64::MAX], &mut [T::ZERO]).unwrap();
            l::shifted_lattice_point(u64::MAX, n, &[u64::MAX], &[T::ZERO], &mut [T::ZERO]).unwrap();
            l::korobov_generator(u64::MAX, n, &mut [0]).unwrap();
        }
    }
    errors! { lattice_point::<T>(0, 1, &[], &mut []) => "out" }
    errors! { l::shifted_lattice_point(0, 1, &[], &[], &mut [T::HALF]) => "generator" }
    errors! { l::shifted_lattice_point(0, 1, &[1], &[], &mut [T::HALF]) => "shift" }
    for shift in invalid {
        errors! { l::shifted_lattice_point(0, 1, &[1], &[T::from_f64(shift)], &mut [T::HALF]) => "shift" }
    }
    errors! { l::shifted_lattice_point(0, 1, &[1], &[T::ONE], &mut [T::HALF]) => "shift" }
    for shift in [
        0.0,
        -0.0,
        f64::from(f32::from_bits(1)),
        2.0_f64.powi(-65),
        2.0_f64.powi(-64),
        f64::from(f32::from_bits(1.0_f32.to_bits() - 1)),
    ] {
        l::shifted_lattice_point(
            u64::MAX,
            u64::MAX,
            &[u64::MAX],
            &[T::from_f64(shift)],
            &mut [T::ZERO],
        )
        .unwrap();
    }
    for m in [0, 64] {
        errors! { l::embedded_lattice_point::<T>(0, m, &[], &mut []) => "m_max" }
        errors! { l::embedded_lattice_point_u64(0, m, &[], &mut []) => "m_max" }
    }
    for m in [1, 63] {
        l::embedded_lattice_point(u64::MAX, m, &[u64::MAX], &mut [T::ZERO]).unwrap();
        l::embedded_lattice_point_u64(u64::MAX, m, &[u64::MAX], &mut [0]).unwrap();
    }
    errors! { l::embedded_lattice_point::<T>(0, 1, &[], &mut []) => "out" }
    errors! { l::embedded_lattice_point(0, 1, &[], &mut [T::HALF]) => "generator" }
    for n in [0, 1, (1 << 20) + 1] {
        errors! { l::cbc_generator::<T>(n, &[], &mut [], &mut []) => "n_points" }
        errors! { l::lattice_criterion::<T>(n, &[], &[]) => "n_points" }
    }
    errors! { l::cbc_generator::<T>(2, &[], &mut [], &mut []) => "weights" }
    errors! { l::cbc_generator(2, &[T::from_f64(f64::NAN)], &mut [], &mut []) => "out" }
    errors! { l::cbc_generator(2, &[T::from_f64(f64::NAN)], &mut [0], &mut []) => "work" }
    errors! { l::lattice_criterion::<T>(2, &[], &[]) => "generator" }
    errors! { l::lattice_criterion::<T>(2, &[1], &[]) => "weights" }
    for value in invalid[..4].iter().copied() {
        let w = [T::from_f64(value)];
        errors! { l::cbc_generator(2, &w, &mut [0], &mut [T::HALF; 2]) => "weights" }
        errors! { l::lattice_criterion(2, &[1], &w) => "weights" }
    }
    for n in [2, 1 << 20] {
        l::lattice_criterion(n, &[1], &[T::ZERO]).unwrap();
        l::cbc_generator(
            n,
            &[T::ZERO],
            &mut [0],
            &mut vec![T::ZERO; usize::try_from(n).unwrap()],
        )
        .unwrap();
    }
}

#[test]
fn given_special_values_and_regime_ends_when_called_then_validation_precedence_holds() {
    numerical_boundaries::<f32>();
    numerical_boundaries::<f64>();
    lattice_boundaries::<f32>();
    lattice_boundaries::<f64>();
}
