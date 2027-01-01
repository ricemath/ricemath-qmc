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

#[test]
fn given_current_findings_when_report_graded_then_lowest_open_grade_is_last() {
    let report = read_report();
    let current = report.split("## Current finding status").nth(1).unwrap();
    let rows: Vec<_> = current
        .lines()
        .filter(|line| {
            line.strip_prefix("| F")
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        })
        .collect();
    assert_eq!(rows.len(), 4);
    let grades = ["A", "B", "C", "D", "F"];
    let worst = rows
        .iter()
        .map(|row| {
            let cells: Vec<_> = row.split('|').map(str::trim).collect();
            assert!(matches!(cells[2], "open" | "closed"), "{row}");
            assert!(cells[4].len() > 20, "missing finding evidence: {row}");
            if cells[2] == "closed" {
                0
            } else {
                grades.iter().position(|grade| *grade == cells[3]).unwrap()
            }
        })
        .max()
        .unwrap();
    assert_eq!(
        report.lines().last().unwrap().split_whitespace().nth(1),
        Some(grades[worst])
    );
    assert!(report.contains(&format!("Grade: **{}**", grades[worst])));
}

#[test]
fn given_plan_exclusions_when_d1_8_rechecked_then_missing_poisson_disk_stays_open() {
    let later = plan_later_list();
    assert!(later.contains("Latin hypercube"));
    assert!(!later.contains("PoissonDisk"));
    let report = read_report();
    let row = report
        .lines()
        .find(|line| line.starts_with("| D1.8 | no |"))
        .unwrap();
    assert!(row.contains("PoissonDisk") && row.contains("F3"));
    let followups = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/sverif/followups.md"
    ))
    .unwrap();
    assert!(followups.contains("Finding F3 (B), D1.8 remains open."));
    assert!(followups.contains("PoissonDisk"));
    assert!(
        !followups
            .lines()
            .any(|line| line == "No follow-up rows: grade A.")
    );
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
        assert!(block.starts_with(&format!("SVERIF-FIX-R5-{}-", index + 1)));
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
            if function == "batch_kernel" {
                assert!(["scalar", "avx2"].contains(&batch::batch_kernel()));
                continue;
            }
            // Batch wrappers use these same independent scalar references; fresh_replay
            // executes each wrapper as well as its scalar function on these inputs.
            let function = if let Some(scalar) = function.strip_suffix("_batch") {
                assert!(
                    discrepancy_batch::<f64>(scalar).is_some(),
                    "unmapped batch function {function}"
                );
                scalar
            } else {
                function
            };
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

// Each entry evaluates one call and completes its unit-returning match arm.
macro_rules! calls {
    ($value:expr; $($name:pat => $call:expr;)*) => { match $value { $($name => { $call; },)* } };
}

struct FreshCall<'a, T> {
    r: &'a [&'a str],
    line: &'a str,
    n: u64,
    a: u64,
    b: u64,
    dim: usize,
    p: Vec<T>,
    w: Vec<T>,
    g: Vec<u64>,
    out: Vec<T>,
    ints: Vec<u64>,
    integer_values: Option<Vec<u128>>,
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
        Self {
            r,
            line,
            n,
            a,
            b,
            dim,
            p,
            w,
            g,
            out,
            ints,
            integer_values,
        }
    }
    fn call0(mut self) -> Self {
        calls! { self.r[0];
            "mix64" => self.integer_values = Some(vec![u128::from(hash::mix64(self.n))]);
            "dimension_seed" => { self.integer_values = Some(vec![u128::from(hash::dimension_seed(self.n, self.dim))]); };
            "nth_prime" => { self.integer_values = Some(vec![u128::from( ricemath_qmc::nth_prime(usize::try_from(self.n).unwrap()).unwrap())]); };
            "radical_inverse_exact" => { let (num, den) = radical::radical_inverse_exact(self.n, u32::try_from(self.a).unwrap()).unwrap(); self.integer_values = Some(vec![num, den]); };
            "unit_from_u64" => self.out = vec![unit_from_u64(self.n)];
            "van_der_corput" => self.out = vec![radical::van_der_corput(self.n)];
            "radical_inverse" => { self.out = vec![radical_inverse(self.n, u32::try_from(self.a).unwrap()).unwrap()]; };
            "scrambled_radical_inverse" => { self.out = vec![ permuted::scrambled_radical_inverse( self.n, u32::try_from(self.a).unwrap(), self.b) .unwrap()]; };
            "permuted_radical_inverse" => { self.out = vec![ permuted::permuted_radical_inverse( self.n, u32::try_from(self.a).unwrap(), self.b) .unwrap()]; };
            "owen_scramble_u64" => { self.integer_values = Some(vec![u128::from(owen::owen_scramble_u64(self.n, self.a))]); };
            "owen_van_der_corput" => self.out = vec![owen::owen_van_der_corput(self.n, self.a)];
            _ => return self.call1();
        }
        self
    }
    fn call1(mut self) -> Self {
        let table = SobolTable::<3>::new(self.dim.clamp(1, 3)).unwrap();
        calls! { self.r[0];
            "halton_point" => halton_point(self.n, &mut self.out).unwrap();
            "scrambled_halton_point" => { permuted::scrambled_halton_point(self.n, self.a, &mut self.out).unwrap(); };
            "permuted_halton_point" => { permuted::permuted_halton_point(self.n, self.a, &mut self.out).unwrap(); };
            "leaped_halton_point" => { permuted::leaped_halton_point(self.n, self.a, &mut self.out).unwrap(); };
            "hammersley_point" => batch::hammersley_point(self.n, self.a, &mut self.out).unwrap();
            "halton_points" => { self.out .resize(self.dim * usize::try_from(self.a).unwrap(), T::ZERO); batch::halton_points(self.n, self.dim, &mut self.out).unwrap(); };
            "sobol_point" => sobol::sobol_point(self.n, &mut self.out).unwrap();
            "sobol_point_with" => sobol::sobol_point_with(&table, self.n, &mut self.out).unwrap();
            "sobol_points_with" => { self.out .resize(self.dim * usize::try_from(self.a).unwrap(), T::ZERO); sobol::sobol_points_with( &table, self.n, usize::try_from(self.a).unwrap(), &mut self.out) .unwrap(); };
            "sobol_point_u64" => sobol::sobol_point_u64(self.n, &mut self.ints).unwrap();
            "sobol_point_u64_with" => { sobol::sobol_point_u64_with(&table, self.n, &mut self.ints).unwrap(); };
            "owen_sobol_point" => { owen_sobol::owen_sobol_point(self.n, self.a, &mut self.out).unwrap(); };
            _ => return self.call2();
        }
        self
    }
    fn call2(mut self) -> Self {
        let line = self.line;
        calls! { self.r[0];
            "digital_shift_sobol_point" => { owen_sobol::digital_shift_sobol_point(self.n, self.a, &mut self.out).unwrap(); };
            "lms_sobol_point" => { owen_sobol::lms_sobol_point(self.n, self.a, &mut self.out).unwrap(); };
            "lms_sobol_point_u64" => { owen_sobol::lms_sobol_point_u64(self.n, self.a, &mut self.ints).unwrap(); };
            "interlaced_sobol_point" => { sobol::interlaced_sobol_point( self.n, u32::try_from(self.a).unwrap(), &mut self.out) .unwrap(); };
            "interlaced_sobol_point_u64" => { sobol::interlaced_sobol_point_u64( self.n, u32::try_from(self.a).unwrap(), &mut self.ints) .unwrap(); };
            "lattice_point" => lattice_point(self.n, self.a, &self.g, &mut self.out).unwrap();
            "shifted_lattice_point" => { lattice::shifted_lattice_point(self.n, self.a, &self.g, &self.w, &mut self.out) .unwrap(); };
            "korobov_generator" => { lattice::korobov_generator(self.n, self.a, &mut self.ints).unwrap(); };
            "embedded_lattice_point" => { lattice::embedded_lattice_point( self.n, u32::try_from(self.a).unwrap(), &self.g, &mut self.out) .unwrap(); };
            "embedded_lattice_point_u64" => { lattice::embedded_lattice_point_u64( self.n, u32::try_from(self.a).unwrap(), &self.g, &mut self.ints) .unwrap(); };
            "lattice_criterion" => { self.out = vec![lattice::lattice_criterion(self.a, &self.g, &self.w).unwrap()]; };
            "cbc_generator" => { let value = lattice::cbc_generator( self.a, &self.w, &mut self.ints, &mut vec![T::ZERO; usize::try_from(self.a).unwrap()]) .unwrap(); let expected: Vec<_> = self.r[8].split(',').collect(); for (got, want) in self.ints.iter().zip(&expected) { assert_eq!(*got, want.parse::<u64>().unwrap(), "{line}"); } self.out = vec![value]; };
            _ => return self.call3();
        }
        self
    }
    fn call3(mut self) -> Self {
        calls! { self.r[0];
            "l2_star_discrepancy_squared" => { self.out = vec![disc::l2_star_discrepancy_squared(&self.p, self.dim).unwrap()]; };
            "centered_discrepancy_squared" => { self.out = vec![disc::centered_discrepancy_squared(&self.p, self.dim).unwrap()]; };
            "wrap_around_discrepancy_squared" => { self.out = vec![periodic::wrap_around_discrepancy_squared(&self.p, self.dim).unwrap()]; };
            "mixture_discrepancy_squared" => { self.out = vec![periodic::mixture_discrepancy_squared(&self.p, self.dim).unwrap()]; };
            "weighted_l2_star_discrepancy_squared" => { self.out = vec![ disc::weighted_l2_star_discrepancy_squared(&self.p, self.dim, &self.w).unwrap()]; };
            "weighted_centered_discrepancy_squared" => { self.out = vec![ disc::weighted_centered_discrepancy_squared(&self.p, self.dim, &self.w) .unwrap()]; };
            "symmetric_discrepancy_squared" => { self.out = vec![disc::symmetric_discrepancy_squared(&self.p, self.dim).unwrap()]; };
            "unanchored_discrepancy_squared" => { self.out = vec![disc::unanchored_discrepancy_squared(&self.p, self.dim).unwrap()]; };
            "star_discrepancy_1d" => { self.out = vec![ disc::star_discrepancy_1d(&self.p, &mut vec![T::ZERO; self.p.len()]).unwrap()]; };
            "star_discrepancy_2d" => { self.out = vec![ disc::star_discrepancy_2d(&self.p, &mut vec![T::ZERO; self.p.len()]).unwrap()]; };
            _ => panic!("unhandled {}", self.r[0]);
        }
        self
    }
    fn verify(self) {
        let Self {
            r,
            line,
            out,
            ints,
            mut integer_values,
            ..
        } = self;
        if r[0] == "cbc_generator" && r[11] != "-" {
            for (got, want) in ints.iter().zip(r[11].split(',')) {
                assert_eq!(*got, want.parse::<u64>().unwrap(), "X CBC {line}");
            }
        }
        if r[0].contains("point_u64") || r[0] == "korobov_generator" {
            integer_values = Some(ints.into_iter().map(u128::from).collect());
        }
        if let Some(values) = integer_values {
            assert_eq!(
                (r[12], r[13]),
                ("-", "-"),
                "package route on integer row {line}"
            );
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
            for column in [8, 11, 12, 13] {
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
                    check_float_route(*got, want, (k, scale, column), line);
                }
            }
        }
    }
}
fn check_float_route<T: Float>(got: T, want: f64, route: (f64, f64, usize), line: &str) {
    let (k, scale, column) = route;
    if k == 0.0 && column == 8 {
        assert_eq!(got.to_f64().to_bits(), want.to_bits(), "O {line}");
    } else {
        let bound = if k == 0.0 {
            2.0 * T::EPSILON.to_f64()
        } else {
            k * T::EPSILON.to_f64() * scale
        };
        assert!(
            (got.to_f64() - want).abs() <= bound,
            "route {column} got={got:?}: {line}"
        );
    }
    if k == 0.0 {
        assert!((0.0..1.0).contains(&got.to_f64()));
    }
}

/// The largest scipy engine index that a table row needs (mirror of `sp_index` in the generator).
fn sp_index(r: &[&str]) -> u128 {
    let (n, a): (u128, u128) = (r[2].parse().unwrap(), r[3].parse().unwrap());
    match r[0] {
        "leaped_halton_point" => n * a,
        "halton_points" => n + a,
        _ => n,
    }
}

/// D3.5 prescribes these indices; they are not fresh by design.
const D35_INDICES: [&str; 5] = [
    "0",
    "1",
    "4294967296",
    "9007199254740992",
    "18446744073709551615",
];

type DiscrepancyBatch<T> =
    fn(&[&[T]], &[usize], &mut [Result<T, Error>]) -> Result<(), batch::BatchError>;

fn discrepancy_batch<T: Float>(name: &str) -> Option<DiscrepancyBatch<T>> {
    match name {
        "l2_star_discrepancy_squared" => Some(batch::l2_star_discrepancy_squared_batch::<T>),
        "centered_discrepancy_squared" => Some(batch::centered_discrepancy_squared_batch::<T>),
        "wrap_around_discrepancy_squared" => {
            Some(batch::wrap_around_discrepancy_squared_batch::<T>)
        }
        "mixture_discrepancy_squared" => Some(batch::mixture_discrepancy_squared_batch::<T>),
        _ => None,
    }
}

fn fresh_replay<T: Float>() {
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
    let mut routed = std::collections::BTreeSet::new();
    // Scan the whole table for each route mark once, not once per row.
    let numpy_available = !text.contains("numpy: UNAVAILABLE");
    let package_routes: Vec<_> = [
        (12, "mpmath: UNAVAILABLE", MP_FUNCTIONS),
        (13, "scipy: UNAVAILABLE", SP_FUNCTIONS),
    ]
    .into_iter()
    .filter(|(_, label, _)| !text.contains(label))
    .collect();
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 14);
        if r[1] == kind {
            if numpy_available {
                assert_ne!(r[11], "-", "missing available X: {line}");
            }
            for &(column, _, functions) in &package_routes {
                // scipy's engines stop below 2^31: the D3.5 indices above it have no sp cell.
                let expected =
                    functions.contains(&r[0]) && (column != 13 || sp_index(&r) < 1 << 31);
                assert_eq!(r[column] != "-", expected, "package route {column}: {line}");
                if r[column] != "-" {
                    routed.insert((column, r[0]));
                }
            }
            if let Some(batch) = discrepancy_batch::<T>(r[0]) {
                let mut call = FreshCall::<T>::new(&r, line);
                let mut out = [Ok(T::ZERO)];
                batch(&[&call.p], &[call.dim], &mut out).unwrap();
                call.out = vec![out[0].unwrap()];
                call.verify();
            }
            FreshCall::<T>::new(&r, line).call0().verify();
            count += 1;
        }
    }
    // 2500 sampled rows and 159 D2.x/D3.x grid rows per type (tools/sverif/fresh_points.py GRIDS).
    assert_eq!(count, 2659);
    // Every function of an available package route has at least one routed row of this type.
    let expected = package_routes
        .iter()
        .flat_map(|&(column, _, functions)| functions.iter().map(move |&f| (column, f)))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(routed, expected);
}

/// Functions with an mpmath 50-digit route (column `mp`) in the fresh table.
const MP_FUNCTIONS: &[&str] = &[
    "unit_from_u64",
    "van_der_corput",
    "radical_inverse",
    "halton_point",
    "leaped_halton_point",
    "hammersley_point",
    "halton_points",
    "lattice_point",
    "shifted_lattice_point",
    "embedded_lattice_point",
    "lattice_criterion",
    "l2_star_discrepancy_squared",
    "centered_discrepancy_squared",
    "wrap_around_discrepancy_squared",
    "mixture_discrepancy_squared",
];

/// Functions with a scipy.stats.qmc route (column `sp`) in the fresh table.
const SP_FUNCTIONS: &[&str] = &[
    "van_der_corput",
    "halton_point",
    "leaped_halton_point",
    "hammersley_point",
    "halton_points",
    "l2_star_discrepancy_squared",
    "centered_discrepancy_squared",
    "wrap_around_discrepancy_squared",
    "mixture_discrepancy_squared",
];

#[test]
fn given_regenerated_table_when_header_read_then_package_versions_present_and_no_route_unavailable()
{
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let versions = text
        .lines()
        .find(|line| line.starts_with("# Python:"))
        .unwrap();
    for package in ["mpmath: ", "scipy: "] {
        let version = versions.split(package).nth(1).unwrap();
        assert!(
            version.starts_with(|c: char| c.is_ascii_digit()),
            "{package}{version}"
        );
    }
    assert!(!text.contains("UNAVAILABLE"));
}

/// Minimum fresh oracle rows per type that docs/sverif/dod.md prescribes for a function.
fn prescribed_rows(function: &str) -> usize {
    match function {
        // D2.11, D2.12: 100 fresh inputs.
        "mix64" | "dimension_seed" | "owen_scramble_u64" | "owen_van_der_corput" => 100,
        // D2.1: 50 fresh points per type.
        "radical_inverse" => 50,
        // D2.3, D2.4, D2.7, D2.13, D2.16: 20 fresh inputs or sets.
        "halton_point"
        | "scrambled_halton_point"
        | "halton_points"
        | "sobol_point_u64"
        | "l2_star_discrepancy_squared"
        | "centered_discrepancy_squared"
        | "wrap_around_discrepancy_squared"
        | "mixture_discrepancy_squared" => 20,
        // D2.18 to D2.21 and every other function: 10 fresh inputs.
        _ => 10,
    }
}

#[test]
fn given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them() {
    use std::collections::{BTreeMap, BTreeSet};
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    let mut d21_bases: BTreeMap<&str, BTreeSet<u64>> = BTreeMap::new();
    let mut shapes: BTreeMap<&str, BTreeSet<(usize, usize)>> = BTreeMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        *counts.entry((r[0], r[1])).or_default() += 1;
        let n: u64 = r[2].parse().unwrap();
        if r[0] == "radical_inverse" && n > (1 << 32) - (1 << 20) {
            d21_bases
                .entry(r[1])
                .or_default()
                .insert(r[3].parse().unwrap());
        }
        if r[0] == "l2_star_discrepancy_squared" {
            let dim: usize = r[5].parse().unwrap();
            let len = r[6].split(',').count() / dim;
            shapes.entry(r[1]).or_default().insert((len, dim));
        }
    }
    for kind in ["f32", "f64"] {
        let functions: BTreeSet<_> = counts.keys().filter(|k| k.1 == kind).map(|k| k.0).collect();
        assert!(functions.len() >= 45, "{kind}: {functions:?}");
        for function in functions {
            let count = counts[&(function, kind)];
            assert!(
                count >= prescribed_rows(function),
                "{function} {kind}: {count}"
            );
        }
        let bases: Vec<u64> = d21_bases[kind].iter().copied().collect();
        assert_eq!(
            bases,
            [2, 3, 7, 7919, 65521, 4_294_967_291],
            "D2.1 bases {kind}"
        );
        let sets = &shapes[kind];
        assert!(
            sets.iter()
                .all(|&(n, d)| (1..=60).contains(&n) && (1..=8).contains(&d))
        );
        let dims: BTreeSet<_> = sets.iter().map(|s| s.1).collect();
        assert_eq!(dims.len(), 8, "D2.16 dims {kind}");
    }
}

/// Fresh index i of a property campaign: a `SplitMix64` output, so no prior fixture index is reused.
fn fresh_index(i: u64) -> u64 {
    hash::mix64(i ^ 0x5157_4552_4946_0001)
}

fn unit_interval<T: Float>(values: &[T], what: &str) {
    for v in values {
        assert!((0.0..1.0).contains(&v.to_f64()), "{what}: {v:?}");
    }
}

fn d41_scalars<T: Float>(n: u64, seed: u64) {
    let one: Vec<T> = vec![
        radical_inverse(n, 3).unwrap(),
        radical_inverse(n, 4_294_967_291).unwrap(),
        radical::van_der_corput(n),
        unit_from_u64(n),
        permuted::scrambled_radical_inverse(n, 7, seed).unwrap(),
        permuted::permuted_radical_inverse(n, 7, seed).unwrap(),
        owen::owen_van_der_corput(n, seed),
    ];
    unit_interval(&one, "scalar");
}

fn d41_every_point_function<T: Float>() {
    let table = SobolTable::<3>::new(3).unwrap();
    for i in 0..1000 {
        let n = fresh_index(i);
        let seed = fresh_index(i + 5000);
        d41_scalars::<T>(n, seed);
        let mut out = vec![T::ZERO; 3];
        halton_point(n, &mut out).unwrap();
        unit_interval(&out, "halton_point");
        permuted::scrambled_halton_point(n, seed, &mut out).unwrap();
        unit_interval(&out, "scrambled_halton_point");
        permuted::permuted_halton_point(n, seed, &mut out).unwrap();
        unit_interval(&out, "permuted_halton_point");
        permuted::leaped_halton_point(n >> 8, 7, &mut out).unwrap();
        unit_interval(&out, "leaped_halton_point");
        batch::hammersley_point(n % u64::MAX, u64::MAX, &mut out).unwrap();
        unit_interval(&out, "hammersley_point");
        sobol::sobol_point(n, &mut out).unwrap();
        unit_interval(&out, "sobol_point");
        sobol::sobol_point_with(&table, n, &mut out).unwrap();
        unit_interval(&out, "sobol_point_with");
        owen_sobol::owen_sobol_point(n, seed, &mut out).unwrap();
        unit_interval(&out, "owen_sobol_point");
        owen_sobol::digital_shift_sobol_point(n, seed, &mut out).unwrap();
        unit_interval(&out, "digital_shift_sobol_point");
        owen_sobol::lms_sobol_point(n, seed, &mut out).unwrap();
        unit_interval(&out, "lms_sobol_point");
        sobol::interlaced_sobol_point(n, 3, &mut out).unwrap();
        unit_interval(&out, "interlaced_sobol_point");
        let g = [1, fresh_index(i + 9000), u64::MAX - 1];
        lattice_point(n, u64::MAX - 58, &g, &mut out).unwrap();
        unit_interval(&out, "lattice_point");
        let shift = [T::from_f64(0.5), T::from_f64(0.75), T::ZERO];
        lattice::shifted_lattice_point(n, u64::MAX - 58, &g, &shift, &mut out).unwrap();
        unit_interval(&out, "shifted_lattice_point");
        lattice::embedded_lattice_point(n, 63, &g, &mut out).unwrap();
        unit_interval(&out, "embedded_lattice_point");
        let mut rows = vec![T::ZERO; 6];
        batch::halton_points(n >> 1, 3, &mut rows).unwrap();
        unit_interval(&rows, "halton_points");
        sobol::sobol_points_with(&table, n >> 1, 2, &mut rows).unwrap();
        unit_interval(&rows, "sobol_points_with");
    }
}

#[test]
fn given_1000_fresh_points_when_every_point_function_runs_then_coordinates_are_in_unit_interval() {
    d41_every_point_function::<f32>();
    d41_every_point_function::<f64>();
}

fn seeded_outputs(n: u64, seed: u64) -> [u64; 5] {
    let mut out = [0.0_f64; 2];
    let mut result = [0_u64; 5];
    let bits = |out: &[f64; 2]| out[0].to_bits() ^ out[1].to_bits().rotate_left(1);
    owen_sobol::owen_sobol_point(n, seed, &mut out).unwrap();
    result[0] = bits(&out);
    owen_sobol::digital_shift_sobol_point(n, seed, &mut out).unwrap();
    result[1] = bits(&out);
    owen_sobol::lms_sobol_point(n, seed, &mut out).unwrap();
    result[2] = bits(&out);
    permuted::scrambled_halton_point(n, seed, &mut out).unwrap();
    result[3] = bits(&out);
    result[4] = owen::owen_scramble_u64(n, seed);
    result
}

#[test]
fn given_1000_fresh_inputs_when_seed_changes_then_at_least_99_percent_of_outputs_change() {
    let mut changed = [0_usize; 5];
    for i in 0..1000 {
        let n = fresh_index(i + 20000);
        let seed = fresh_index(i + 30000);
        let first = seeded_outputs(n, seed);
        assert_eq!(first, seeded_outputs(n, seed), "same seed, same output");
        for (count, (a, b)) in changed
            .iter_mut()
            .zip(first.iter().zip(seeded_outputs(n, seed ^ 1)))
        {
            *count += usize::from(*a != b);
        }
    }
    assert!(changed.iter().all(|&c| c >= 990), "{changed:?}");
}

#[test]
fn given_100_fresh_values_when_lattice_shifted_then_zero_shift_and_modulo_addition_hold() {
    let modulus = 1_u64 << 16;
    for i in 0..100 {
        let n = fresh_index(i + 40000);
        let g = [fresh_index(i + 41000), fresh_index(i + 42000) | 1];
        let mut plain = [0.0_f64; 2];
        let mut shifted = [0.0_f64; 2];
        lattice_point(n, u64::MAX - 58, &g, &mut plain).unwrap();
        lattice::shifted_lattice_point(n, u64::MAX - 58, &g, &[0.0; 2], &mut shifted).unwrap();
        assert_eq!(plain, shifted, "shift 0");
        // A shift of k / 2^16 adds k to the index of the rule with generator 1, modulo 2^16.
        let k = fresh_index(i + 43000) % modulus;
        let shift = [f64::from(u32::try_from(k).unwrap()) / f64::from(1_u32 << 16)];
        let mut one = [0.0_f64];
        let mut moved = [0.0_f64];
        lattice::shifted_lattice_point(n, modulus, &[1], &shift, &mut one).unwrap();
        lattice_point(n % modulus + k, modulus, &[1], &mut moved).unwrap();
        assert_eq!(one, moved, "shift {k} of {n}");
    }
}

#[test]
fn given_extreme_indices_when_every_u64_point_function_runs_then_ok_and_routes_agree() {
    for n in [0, 1, 1_u64 << 32, 1_u64 << 53, u64::MAX] {
        let vdc: f64 = radical::van_der_corput(n);
        assert_eq!(radical_inverse::<f64>(n, 2).unwrap(), vdc, "{n}");
        let mut ints = [0_u64; 3];
        let mut out = [0.0_f64; 3];
        sobol::sobol_point_u64(n, &mut ints).unwrap();
        sobol::sobol_point(n, &mut out).unwrap();
        let converted: Vec<f64> = ints.iter().map(|&v| unit_from_u64(v)).collect();
        assert_eq!(out.to_vec(), converted, "{n}");
        halton_point(n, &mut out).unwrap();
        unit_interval(&out, "halton extreme");
        let seed = 77;
        permuted::scrambled_halton_point(n, seed, &mut out).unwrap();
        unit_interval(&out, "scrambled extreme");
        owen_sobol::owen_sobol_point(n, seed, &mut out).unwrap();
        unit_interval(&out, "owen extreme");
        owen_sobol::digital_shift_sobol_point(n, seed, &mut out).unwrap();
        owen_sobol::lms_sobol_point(n, seed, &mut out).unwrap();
        permuted::permuted_halton_point(n, seed, &mut out).unwrap();
        unit_interval(&out, "permuted extreme");
        lattice_point(n, u64::MAX - 58, &[1, 3, 5], &mut out).unwrap();
        unit_interval(&out, "lattice extreme");
        let o: f64 = owen::owen_van_der_corput(n, seed);
        assert!((0.0..1.0).contains(&o));
    }
}

#[test]
fn given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold() {
    fresh_replay::<f32>();
    fresh_replay::<f64>();
}

fn prior_cells(
    names: &[&str],
    cells: &[&str],
    indices: &mut std::collections::HashSet<String>,
    primes: &mut std::collections::HashSet<String>,
    floats: &mut std::collections::HashSet<(&'static str, u64)>,
) {
    for (name, cell) in names.iter().zip(cells) {
        if matches!(*name, "n" | "i") {
            indices.insert(cell.to_string());
        }
        if *name == "n" && cells[0] == "nth_prime" {
            primes.insert(cell.to_string());
        }
        if matches!(*name, "point" | "points" | "weights" | "shift" | "x" | "g") {
            for value in cell.split(',').filter_map(|v| v.parse::<f64>().ok()) {
                floats.insert(("f64", value.to_bits()));
                floats.insert(("f32", <f32 as Float>::from_f64(value).to_f64().to_bits()));
            }
        }
    }
}

/// Returns the first float input of a fresh row that a prior table holds after rounding to the row
/// type, or `None`. Every input must be represented in its type, and every input must be fresh.
fn shared_float_input<'a>(
    r: &[&'a str],
    floats: &std::collections::HashSet<(&'a str, u64)>,
) -> Option<f64> {
    let column = if r[0].contains("discrepancy") { 6 } else { 7 };
    r[column]
        .split(',')
        .map(|v| v.parse::<f64>().unwrap())
        .find(|&value| {
            let rounded = if r[1] == "f32" {
                <f32 as Float>::from_f64(value).to_f64()
            } else {
                value
            };
            assert_eq!(
                rounded.to_bits(),
                value.to_bits(),
                "input was not represented: {}",
                r.join("\t")
            );
            // D3.11 prescribes the corners 0 and 1; only inner values carry the witness.
            0.0 < rounded && rounded < 1.0 && floats.contains(&(r[1], rounded.to_bits()))
        })
}

#[test]
fn given_denser_prior_table_when_one_input_of_a_call_is_shared_then_call_is_not_fresh() {
    use std::collections::HashSet;
    // The failing row of the denser tables: an f32 L2-star call with many inputs, of which one
    // input (not the first) is in a prior table. Take that shape from the generated fresh rows.
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let line = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .find(|l| {
            l.starts_with("l2_star_discrepancy_squared\tf32\t")
                && l.split('\t')
                    .nth(6)
                    .is_some_and(|c| c.split(',').count() > 2)
        })
        .unwrap();
    let r: Vec<_> = line.split('\t').collect();
    let values: Vec<f64> = r[6].split(',').map(|v| v.parse().unwrap()).collect();
    let mut floats = HashSet::new();
    assert_eq!(shared_float_input(&r, &floats), None);
    // A denser table that holds one coordinate makes the whole call a prior call.
    floats.insert(("f32", values[1].to_bits()));
    assert_eq!(shared_float_input(&r, &floats), Some(values[1]));
    // The same bits under the other type do not count.
    let mut other = HashSet::new();
    other.insert(("f64", values[1].to_bits()));
    assert_eq!(shared_float_input(&r, &other), None);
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
                prior_cells(&names, &cells, &mut indices, &mut primes, &mut floats);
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
            assert_eq!(
                shared_float_input(&r, &floats),
                None,
                "rounded duplicate: {line}"
            );
        } else if !D35_INDICES.contains(&r[2]) {
            assert!(!indices.contains(r[2]), "old index: {line}");
        }
    }
}

fn first_error<V: core::fmt::Debug>(result: Result<V, Error>, field: &str) {
    match result.unwrap_err() {
        Error::InvalidInput { name, .. } => {
            assert_eq!(name, field);
        }
        Error::LengthMismatch {
            name,
            expected,
            got,
        } => {
            assert_eq!(name, field);
            assert_ne!(expected, got);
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
    macro_rules! points { ($($entry:expr;)*) => { [$($entry,)*] }; }
    let functions: [(Point<T>, usize); 12] = points! {
        (halton_point, 1000);
        (|n, o| per::scrambled_halton_point(n, 71, o), 1000);
        (|n, o| per::leaped_halton_point(n, 1, o), 1000);
        (|n, o| per::permuted_halton_point(n, 71, o), 54);
        (sobol::sobol_point, 1000);
        (|n, o| os::owen_sobol_point(n, 71, o), 1000);
        (|n, o| os::digital_shift_sobol_point(n, 71, o), 1000);
        (|n, o| os::lms_sobol_point(n, 71, o), 1000);
        (|n, o| sobol::interlaced_sobol_point(n, 4, o), 250);
        (|n, o| batch::hammersley_point(n, u64::MAX, o), 1000);
        (|n, o| batch::halton_points(n, o.len(), o), 1000);
        ( |n, o| sobol::sobol_point_with(&SobolTable::<1>::new(1).unwrap(), n, o), 1, );
    };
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
    for base in [0, 1] {
        errors! { ricemath_qmc::radical_inverse_exact(0, base) => "base" }
    }
    for base in [2, u32::MAX] {
        for n in [0, 1, u64::MAX] {
            ricemath_qmc::radical_inverse_exact(n, base).unwrap();
        }
    }
    errors! { ricemath_qmc::nth_prime(1000) => "j" }
    assert_eq!(ricemath_qmc::nth_prime(0).unwrap(), 2);
    assert!(ricemath_qmc::nth_prime(999).is_ok());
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
    errors! { sobol::sobol_point_u64_with(&table, 0, &mut []) => "out" }
    errors! { sobol::sobol_point_u64_with(&table, 0, &mut [0; 3]) => "out" }
    errors! { sobol::interlaced_sobol_point_u64(0, 4, &mut [0; 251]) => "out" }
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

fn previous_one<T: Float>() -> f64 {
    if T::MANTISSA_DIGITS == 53 {
        f64::from_bits(1.0_f64.to_bits() - 1)
    } else {
        f64::from(f32::from_bits(1.0_f32.to_bits() - 1))
    }
}

fn numerical_boundaries<T: Float>() {
    use ricemath_qmc::{discrepancy as d, discrepancy_periodic as p};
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
            f64::from_bits(1),
            previous_one::<T>(),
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
        for value in invalid {
            let bad = vec![T::from_f64(value); dim];
            if dim == 1 {
                errors! { d::star_discrepancy_1d(&bad, &mut []) => "points" }
            } else {
                errors! { d::star_discrepancy_2d(&bad, &mut []) => "points" }
            }
        }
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
    let invalid = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -f64::EPSILON,
        1.0 + f64::from(f32::EPSILON),
    ];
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
        f64::from_bits(1),
        2.0_f64.powi(-65),
        2.0_f64.powi(-64),
        previous_one::<T>(),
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

#[test]
fn given_natural_sobol_order_when_index_used_then_it_is_not_gray_order() {
    // F3 / D2.14: sobol_point takes the natural index n; a Gray-order reference converts n to n ^ (n >> 1).
    let mut natural = [0.0_f64];
    let mut gray = [0.0_f64];
    ricemath_qmc::sobol_point(5, &mut natural).unwrap();
    ricemath_qmc::sobol_point(5 ^ (5 >> 1), &mut gray).unwrap();
    assert_eq!(natural[0], ricemath_qmc::van_der_corput(5));
    assert_ne!(natural[0], gray[0]);
}

#[test]
fn given_u64_index_and_u32_base_when_radical_nonzero_then_it_is_above_two_pow_minus_96() {
    // F3 / D3.7: the denominator is below base * 2^64 < 2^96, so no subnormal result is attainable.
    let floor = 2.0_f64.powi(-96);
    for b in [2_u32, 3, 65_537, u32::MAX] {
        for n in [1_u64, 2, 1 << 32, 1 << 63, u64::MAX - 1, u64::MAX] {
            let y = radical_inverse::<f64>(n, b).unwrap();
            assert!(y == 0.0 || y >= floor, "n={n} b={b} y={y}");
            let y32 = radical_inverse::<f32>(n, b).unwrap();
            assert!(y32 == 0.0 || y32.is_normal(), "n={n} b={b}");
        }
    }
}

#[test]
fn given_unit_weights_when_two_dimensional_then_weighted_l2_star_includes_subset_terms() {
    // F3 / D4.15: only the centered unit-weight function is documented to recover the unweighted one;
    // the product-weighted L2-star adds subset terms, so it differs from the unweighted value.
    use ricemath_qmc::discrepancy::{
        centered_discrepancy_squared, l2_star_discrepancy_squared,
        weighted_centered_discrepancy_squared, weighted_l2_star_discrepancy_squared,
    };
    let points = [0.1_f64, 0.7, 0.4, 0.2, 0.9, 0.55];
    let plain = l2_star_discrepancy_squared(&points, 2).unwrap();
    let weighted = weighted_l2_star_discrepancy_squared(&points, 2, &[1.0, 1.0]).unwrap();
    assert!((plain - weighted).abs() > 1e-6, "{plain} {weighted}");
    let c = centered_discrepancy_squared(&points, 2).unwrap();
    let wc = weighted_centered_discrepancy_squared(&points, 2, &[1.0, 1.0]).unwrap();
    assert!((c - wc).abs() <= 16.0 * f64::EPSILON, "{c} {wc}");
}

#[test]
fn given_c_header_when_names_counted_then_there_are_83_callables() {
    // F3 / D5.1: the current header declares 83 distinct rm_qmc_ callable names, not 86.
    let header = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/capi/include/ricemath_qmc.h"
    ))
    .unwrap();
    let mut names = std::collections::BTreeSet::new();
    for (at, _) in header.match_indices("rm_qmc_") {
        let rest = &header[at..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap();
        if rest[end..].starts_with('(') {
            names.insert(&rest[..end]);
        }
    }
    assert_eq!(names.len(), 83);
}

// Fresh calls are runtime evidence, never oracle fixtures. Inputs use a local LCG,
// independent of the library hash and of the fixture generator's sample stream.
#[test]
fn given_fresh_binding_inputs_when_native_runs_then_wire_records_are_complete() {
    use std::io::Write;
    let mut writer = Vec::new();
    let mut count = 0;
    fresh_wire::<f64>(&mut writer, "f64", &mut count);
    fresh_wire::<f32>(&mut writer, "f32", &mut count);
    writeln!(writer, "END {count}").unwrap();
    assert_eq!(count, 9020);
    if let Some(path) = std::env::var_os("RICEMATH_QMC_FRESH_RESULTS") {
        fs::write(path, writer).unwrap();
    }
}

fn fresh_wire<T: Float>(writer: &mut impl std::io::Write, precision: &str, count: &mut usize) {
    let mut state = 0x8d26_4bc1_709e_f305_u64;
    for sample in 0..100_u32 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let n = state;
        let seed = state.rotate_left(23);
        let dim = 1 + sample % 4;
        let base = [2, 3, 5, 7][usize::try_from(sample % 4).unwrap()];
        let g: Vec<_> = (0..dim).map(|j| u64::from(2 * j + 1)).collect();
        let weights: Vec<_> = (0..dim)
            .map(|j| {
                T::from_f64(
                    (f64::from(u32::try_from(state.rotate_left(j) >> 32).unwrap()) + 1.0)
                        / 4_294_967_297.0,
                )
            })
            .collect();
        let shifts: Vec<_> = (0..dim)
            .map(|j| {
                T::from_f64(
                    f64::from(u32::try_from(state.rotate_left(j + 9) >> 32).unwrap())
                        / 4_294_967_296.0,
                )
            })
            .collect();
        let points: Vec<_> = (0..2 * dim)
            .map(|j| {
                T::from_f64(
                    f64::from(u32::try_from(state.rotate_left(j + 17) >> 32).unwrap())
                        / 4_294_967_296.0,
                )
            })
            .collect();
        let input = BindingSample {
            n,
            seed,
            dim,
            sample,
            base,
            g,
            weights,
            shifts,
            points,
        };
        for id in 0..45 {
            let (args, result) = match id {
                0 | 9 | 38 | 1 | 2 | 3 | 4 | 5 | 6 | 7 => native_group_0(id, &input),
                8 | 10..=12 | 18 | 39 | 40 | 42 | 44 => native_group_1(id, &input),
                13..=15 => native_group_2(id, &input),
                16 | 17 | 35 | 37 => native_group_3(id, &input),
                19 | 20 | 41 | 43 | 21 | 22 => native_group_4(id, &input),
                23..=32 => native_group_5(id, &input),
                _ => native_group_6(id, &input),
            };
            write_wire(
                writer,
                precision,
                id,
                &format!("fresh:{sample}"),
                &args,
                &result,
                0,
                "-",
            );
            *count += 1;
        }
    }
    fresh_bad_wire(writer, precision, count);
}

fn fresh_bad_wire(writer: &mut impl std::io::Write, precision: &str, count: &mut usize) {
    // Ten distinct bad calls; no invalid non-null pointers or forced panics.
    for (id, args, status, field) in [
        (0, vec![7, numeric(0)], 513, "base"),
        (0, vec![7, numeric(1)], 513, "base"),
        (4, vec![numeric(1000)], 257, "j"),
        (8, vec![7, numeric(0)], 513, "out"),
        (8, vec![7, numeric(1001)], 513, "out"),
        (11, vec![7, 0, numeric(1)], 513, "leap"),
        (9, vec![7, numeric(1), 17], 513, "base"),
        (16, vec![7, 0, numeric(1), 1], 513, "n_points"),
        (16, vec![7, 17, numeric(2), 1], 770, "generator"),
        (23, vec![numeric(1), f64::NAN.to_bits()], 257, "points"),
    ] {
        write_wire(
            writer,
            precision,
            id,
            "fresh:error",
            &args,
            &[],
            status,
            field,
        );
        *count += 1;
    }
}

fn write_wire(
    writer: &mut impl std::io::Write,
    precision: &str,
    id: u32,
    label: &str,
    args: &[u64],
    results: &[u64],
    status: i32,
    field: &str,
) {
    let encode = |values: &[u64]| {
        if values.is_empty() {
            "-".to_owned()
        } else {
            values
                .iter()
                .map(|v| format!("{v:016x}"))
                .collect::<Vec<_>>()
                .join(",")
        }
    };
    writeln!(
        writer,
        "R\t{precision}\t{id}\t{label}\t{}\t{}\t{status}\t{field}",
        encode(args),
        encode(results)
    )
    .unwrap();
}

fn numeric(value: u32) -> u64 {
    f64::from(value).to_bits()
}
fn bits<T: Float>(values: &[T]) -> Vec<u64> {
    values.iter().map(|v| v.to_f64().to_bits()).collect()
}

struct BindingSample<T> {
    n: u64,
    seed: u64,
    dim: u32,
    sample: u32,
    base: u32,
    g: Vec<u64>,
    weights: Vec<T>,
    shifts: Vec<T>,
    points: Vec<T>,
}

// Keep the native reference routes in the same compact table layout as the wire catalog.
macro_rules! native_routes {
    ($id:expr; $($pattern:pat => $body:expr;)*) => { match $id { $($pattern => $body,)* } };
}

fn native_group_0<T: Float>(id: u32, s: &BindingSample<T>) -> (Vec<u64>, Vec<u64>) {
    use ricemath_qmc::{self as q};
    let n = s.n;
    let seed = s.seed;
    let dim = s.dim;
    let sample = s.sample;
    let base = s.base;
    let len = usize::try_from(s.dim).unwrap();
    native_routes! { id;
        0 | 9 | 38 => { let value = match id { 0 => radical_inverse::<T>(n, base), 9 => q::scrambled_radical_inverse::<T>(n, base, seed), _ => permuted::permuted_radical_inverse::<T>(n, base, seed), } .unwrap(); let mut args = vec![n, numeric(base)]; if id != 0 { args.push(seed); } (args, bits(&[value])) };
        1 => (vec![n], bits(&[q::van_der_corput::<T>(n)]));
        2 => (vec![n], bits(&[unit_from_u64::<T>(n)]));
        3 => (vec![n, seed], bits(&[q::owen_van_der_corput::<T>(n, seed)]));
        4 => ( vec![numeric(sample * 7)], vec![numeric( q::nth_prime(usize::try_from(sample * 7).unwrap()).unwrap(), )], );
        5 => (vec![n], vec![q::mix64(n)]);
        6 => (vec![seed, numeric(dim)], vec![q::dimension_seed(seed, len)]);
        7 => (vec![n, seed], vec![q::owen_scramble_u64(n, seed)]);
        _ => unreachable_selector();
    }
}

fn native_group_1<T: Float>(id: u32, s: &BindingSample<T>) -> (Vec<u64>, Vec<u64>) {
    use ricemath_qmc::{self as q};
    let n = s.n;
    let seed = s.seed;
    let dim = s.dim;
    let mut out = vec![T::ZERO; usize::try_from(s.dim).unwrap()];
    native_routes! { id;
        8 | 10..=12 | 18 | 39 | 40 | 42 | 44 => { let args = match id { 8 => { halton_point(n, &mut out).unwrap(); vec![n, numeric(dim)] } 18 => { q::sobol_point(n, &mut out).unwrap(); vec![n, numeric(dim)] } 10 => { q::scrambled_halton_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } 11 => { q::leaped_halton_point(n / 7, 7, &mut out).unwrap(); vec![n / 7, 7, numeric(dim)] } 12 => { q::owen_sobol_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } 39 => { permuted::permuted_halton_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } 40 => { owen_sobol::digital_shift_sobol_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } 42 => { owen_sobol::lms_sobol_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } _ => { sobol::interlaced_sobol_point(n, 2, &mut out).unwrap(); vec![n, numeric(2), numeric(dim)] } }; (args, bits(&out)) };
        _ => unreachable_selector();
    }
}

fn native_group_2<T: Float>(id: u32, s: &BindingSample<T>) -> (Vec<u64>, Vec<u64>) {
    use ricemath_qmc::{self as q};
    let n = s.n;
    let seed = s.seed;
    let dim = s.dim;
    let len = usize::try_from(s.dim).unwrap();
    let mut out = vec![T::ZERO; usize::try_from(s.dim).unwrap()];
    let mut integers = vec![0; usize::try_from(s.dim).unwrap()];
    native_routes! { id;
        13 => { q::hammersley_point(n >> 1, 1 << 63, &mut out).unwrap(); (vec![n >> 1, 1 << 63, numeric(dim)], bits(&out)) };
        14 => { out.resize(len * 2, T::ZERO); q::halton_points(n.saturating_sub(1), len, &mut out).unwrap(); ( vec![n.saturating_sub(1), numeric(dim), numeric(dim * 2)], bits(&out), ) };
        15 => { q::korobov_generator(seed, 127, &mut integers).unwrap(); (vec![seed, 127, numeric(dim)], integers) };
        _ => unreachable_selector();
    }
}

fn native_group_3<T: Float>(id: u32, s: &BindingSample<T>) -> (Vec<u64>, Vec<u64>) {
    use ricemath_qmc::{self as q, lattice as l};
    let n = s.n;
    let dim = s.dim;
    let g = &s.g;
    let shifts = &s.shifts;
    let mut out = vec![T::ZERO; usize::try_from(s.dim).unwrap()];
    let mut integers = vec![0; usize::try_from(s.dim).unwrap()];
    native_routes! { id;
        16 | 17 | 35 | 37 => { let mut args = vec![n, 127, numeric(dim)]; if id == 17 { args.push(numeric(dim)); } args.extend(g); match id { 16 => lattice_point(n, 127, g, &mut out).unwrap(), 17 => { q::shifted_lattice_point(n, 127, g, shifts, &mut out).unwrap(); args.extend(bits(shifts)); } 35 => { args[0] = n % 128; args[1] = numeric(7); l::embedded_lattice_point(n % 128, 7, g, &mut out).unwrap(); } _ => { args[0] = n % 128; args[1] = numeric(7); l::embedded_lattice_point_u64(n % 128, 7, g, &mut integers).unwrap(); } } (args, if id == 37 { integers } else { bits(&out) }) };
        _ => unreachable_selector();
    }
}

fn native_group_4<T: Float>(id: u32, s: &BindingSample<T>) -> (Vec<u64>, Vec<u64>) {
    use ricemath_qmc::{self as q};
    let n = s.n;
    let seed = s.seed;
    let dim = s.dim;
    let len = usize::try_from(s.dim).unwrap();
    let mut out = vec![T::ZERO; usize::try_from(s.dim).unwrap()];
    let mut integers = vec![0; usize::try_from(s.dim).unwrap()];
    let table = SobolTable::<64>::new(usize::try_from(s.dim).unwrap()).unwrap();
    native_routes! { id;
        19 | 20 | 41 | 43 => { let args = match id { 19 => { q::sobol_point_u64(n, &mut integers).unwrap(); vec![n, numeric(dim)] } 20 => { sobol::sobol_point_u64_with(&table, n, &mut integers).unwrap(); vec![numeric(dim), n, numeric(dim)] } 41 => { owen_sobol::lms_sobol_point_u64(n, seed, &mut integers).unwrap(); vec![n, seed, numeric(dim)] } _ => { sobol::interlaced_sobol_point_u64(n, 2, &mut integers).unwrap(); vec![n, numeric(2), numeric(dim)] } }; (args, integers) };
        21 | 22 => { let mut args = vec![numeric(dim), n.saturating_sub(1), numeric(dim)]; if id == 21 { sobol::sobol_point_with(&table, n.saturating_sub(1), &mut out).unwrap(); } else { out.resize(len * 2, T::ZERO); sobol::sobol_points_with(&table, n.saturating_sub(1), 2, &mut out).unwrap(); args.push(numeric(dim * 2)); args[2] = numeric(2); } (args, bits(&out)) };
        _ => unreachable_selector();
    }
}

fn native_group_5<T: Float>(id: u32, s: &BindingSample<T>) -> (Vec<u64>, Vec<u64>) {
    use ricemath_qmc::{self as q, discrepancy as d};
    let dim = s.dim;
    let weights = &s.weights;
    let points = &s.points;
    let len = usize::try_from(s.dim).unwrap();
    native_routes! { id;
        23..=32 => { let mut args = vec![numeric(dim)]; if matches!(id, 29 | 30) { args.push(numeric(dim * 2)); }
            if matches!(id, 31 | 32) { args[0] = numeric(dim * 2); } args.extend(bits(points)); let value = match id { 23 => q::l2_star_discrepancy_squared(points, len), 24 => q::centered_discrepancy_squared(points, len), 25 => q::wrap_around_discrepancy_squared(points, len), 26 => q::mixture_discrepancy_squared(points, len), 27 => d::symmetric_discrepancy_squared(points, len), 28 => d::unanchored_discrepancy_squared(points, len), 29 => d::weighted_l2_star_discrepancy_squared(points, len, weights), 30 => d::weighted_centered_discrepancy_squared(points, len, weights), 31 => d::star_discrepancy_1d(points, &mut vec![T::ZERO; points.len()]), _ => { args = vec![numeric(u32::try_from(4.min(points.len())).unwrap())]; args.extend(bits(&points[..4.min(points.len())])); d::star_discrepancy_2d(&points[..4.min(points.len())], &mut [T::ZERO; 4]) } } .unwrap(); if matches!(id, 29 | 30) { args.extend(bits(weights)); } (args, bits(&[value])) };
        _ => unreachable_selector();
    }
}

fn native_group_6<T: Float>(id: u32, s: &BindingSample<T>) -> (Vec<u64>, Vec<u64>) {
    use ricemath_qmc::{self as q, lattice as l};
    let n = s.n;
    let dim = s.dim;
    let base = s.base;
    let g = &s.g;
    let weights = &s.weights;
    let mut integers = vec![0; usize::try_from(s.dim).unwrap()];
    native_routes! { id;
        33 | 34 => { let mut args = if id == 33 { vec![17, numeric(dim), numeric(17)] } else { vec![17, numeric(dim)] }; let value = if id == 33 { l::cbc_generator(17, weights, &mut integers, &mut [T::ZERO; 17]).unwrap() } else { args.extend(g); l::lattice_criterion(17, g, weights).unwrap() }; args.extend(bits(weights)); let mut result = if id == 33 { integers } else { vec![] }; result.extend(bits(&[value])); (args, result) };
        _ => { let (num, den) = q::radical_inverse_exact(n, base).unwrap(); let mask = u128::from(u64::MAX); ( vec![n, numeric(base)], vec![ u64::try_from(num & mask).unwrap(), u64::try_from(num >> 64).unwrap(), u64::try_from(den & mask).unwrap(), u64::try_from(den >> 64).unwrap(), ], ) };
    }
}

fn unreachable_selector() -> (Vec<u64>, Vec<u64>) {
    panic!("invalid native test selector")
}

fn read_report() -> String {
    fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/sverif/report.md"
    ))
    .unwrap()
}

/// One public item of `src/`: its name, whether it is generic over `Float`, and its doc prose.
struct DocItem {
    name: String,
    generic: bool,
    prose: String,
}

/// Doc lines above line `at`, attributes skipped, with fenced code blocks removed.
fn doc_prose(lines: &[&str], at: usize) -> String {
    let mut doc = Vec::new();
    let mut up = at;
    while up > 0 {
        let prev = lines[up - 1].trim_start();
        if prev.starts_with("///") {
            doc.push(prev.trim_start_matches('/').trim().to_string());
        } else if !prev.starts_with("#[") {
            break;
        }
        up -= 1;
    }
    doc.reverse();
    let mut in_code = false;
    let mut prose = Vec::new();
    for line in doc {
        if line.starts_with("```") {
            in_code = !in_code;
        } else if !in_code {
            prose.push(line);
        }
    }
    prose.join(" ")
}

/// Public items of `src/*.rs` (generated tables are in a subfolder and are not scanned).
fn public_doc_items() -> Vec<DocItem> {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut files: Vec<_> = fs::read_dir(format!("{root}/src"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let kinds = [
        "pub fn ",
        "pub struct ",
        "pub enum ",
        "pub trait ",
        "pub const ",
    ];
    let lib = fs::read_to_string(format!("{root}/src/lib.rs")).unwrap();
    let mut items = Vec::new();
    for path in files {
        // A module is public when lib.rs declares it `pub mod`; otherwise only re-exported names are.
        let stem = path.file_stem().unwrap().to_str().unwrap().to_string();
        let public_module = stem == "lib" || lib.contains(&format!("pub mod {stem};"));
        let text = fs::read_to_string(&path).unwrap();
        let lines: Vec<_> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            let body = line.trim_start();
            let Some(kind) = kinds.into_iter().find(|k| body.starts_with(k)) else {
                continue;
            };
            let name: String = body[kind.len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !public_module && !lib.contains(&format!("{stem}::{name}")) {
                continue;
            }
            let signature: String = lines[at..].iter().take(6).copied().collect();
            let signature = &signature[..signature.find('{').unwrap_or(signature.len())];
            items.push(DocItem {
                name,
                generic: signature.contains("T: Float") || kind == "pub trait ",
                prose: doc_prose(&lines, at),
            });
        }
    }
    items
}

/// The doc prose (not an example) names `f32` or both float types.
fn states_f32_rule(prose: &str) -> bool {
    prose.contains("f32") || prose.contains("both float types")
}

/// The doc prose names a source (a year in parentheses) or a range contract.
fn states_source_or_range(prose: &str) -> bool {
    let year = prose
        .as_bytes()
        .windows(6)
        .any(|w| w[0] == b'(' && w[5] == b')' && w[1..5].iter().all(u8::is_ascii_digit));
    year || prose.contains("[0, 1") || prose.contains("range")
}

/// Gaps of the scan: item name and the missing parts, sorted by name.
fn doc_scan_gaps() -> Vec<(String, String)> {
    let mut gaps: Vec<_> = public_doc_items()
        .into_iter()
        .filter_map(|item| {
            let mut missing = Vec::new();
            if item.generic && !states_f32_rule(&item.prose) {
                missing.push("f32 rule");
            }
            if !states_source_or_range(&item.prose) {
                missing.push("source or range contract");
            }
            (!missing.is_empty()).then(|| (item.name, missing.join(" and ")))
        })
        .collect();
    gaps.sort();
    gaps
}

#[test]
fn given_doc_scan_rules_when_applied_to_samples_then_they_detect_omissions() {
    assert!(states_f32_rule("For f32 the result is rounded."));
    assert!(!states_f32_rule("The result is rounded."));
    assert!(states_source_or_range("Halton (1960) defines it."));
    assert!(states_source_or_range("The result is in [0, 1)."));
    assert!(!states_source_or_range("Uses order (12)."));
    let lines = [
        "/// Prose f32.",
        "/// ```",
        "/// let x = 1_f32;",
        "/// ```",
        "#[must_use]",
        "pub fn a() {}",
    ];
    assert_eq!(doc_prose(&lines, 5), "Prose f32.");
    let lines = ["/// ```", "/// let x = 1_f32;", "/// ```", "pub fn a() {}"];
    assert!(!states_f32_rule(&doc_prose(&lines, 3)));
}

#[test]
fn given_public_items_when_doc_comments_scanned_then_rules_are_stated_or_gaps_reported() {
    let items = public_doc_items();
    assert!(items.len() >= 46, "only {} public items found", items.len());
    let report = read_report();
    let listed: Vec<(String, String)> = report
        .lines()
        .filter_map(|s| s.strip_prefix("- doc gap: `"))
        .map(|s| {
            let (name, rest) = s.split_once("`: ").unwrap();
            (name.to_string(), rest.trim_end_matches('.').to_string())
        })
        .collect();
    let gaps = doc_scan_gaps();
    for (name, missing) in &gaps {
        println!("- doc gap: `{name}`: {missing}.");
    }
    assert_eq!(
        listed, gaps,
        "the report doc-gap list differs from the scan"
    );
    assert!(gaps.is_empty(), "doc gaps remain: {gaps:?}");
}

/// The paragraph of PLAN.md that starts with "Later, not in 0.1:", up to the next blank line.
fn plan_later_list() -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    let plan = fs::read_to_string(format!("{root}/PLAN.md")).unwrap();
    plan.lines()
        .skip_while(|s| !s.starts_with("Later, not in 0.1:"))
        .take_while(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Spec names and function names of every spec under spec/.
fn spec_names_and_functions() -> Vec<String> {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut names = Vec::new();
    for entry in fs::read_dir(format!("{root}/spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|x| x != "yaml") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            if let Some(name) = line.strip_prefix("name:") {
                names.push(name.trim().to_string());
            } else if let Some(list) = line.strip_prefix("functions:") {
                let list = list.trim().trim_start_matches('[').trim_end_matches(']');
                names.extend(list.split(',').map(|s| s.trim().to_string()));
            }
        }
    }
    names.retain(|s| !s.is_empty());
    names
}

/// True when `name` occurs in `text` as a whole word (identifier characters do not touch it).
fn names_word(text: &str, name: &str) -> bool {
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
    })
}

#[test]
fn given_plan_later_list_when_read_then_it_names_no_specified_function() {
    let later = plan_later_list();
    assert!(later.len() > 40, "the Later list of PLAN.md is not found");
    let lower = later.to_lowercase();
    let names = spec_names_and_functions();
    assert!(names.len() >= 33, "only {} spec names found", names.len());
    let hits: Vec<_> = names
        .iter()
        .filter(|name| {
            // A two-word spec name such as `star_discrepancy` is also matched as prose.
            names_word(&later, name)
                || (name.contains('_') && names_word(&lower, &name.replace('_', " ")))
        })
        .collect();
    assert!(
        hits.is_empty(),
        "the Later list names specified items: {hits:?}"
    );
}

#[test]
fn given_later_list_matcher_when_applied_to_samples_then_it_detects_names() {
    assert!(names_word("the star discrepancy (sup)", "star discrepancy"));
    assert!(names_word("uses `cbc_generator`.", "cbc_generator"));
    assert!(!names_word("uses cbc_generator_x", "cbc_generator"));
    assert!(!names_word("Sobol tables", "sobol"));
}

/// Route-to-test map of every spec: (spec name, route, test file, file exists and names every function).
fn route_test_map() -> Vec<(String, String, String, bool)> {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut specs: Vec<_> = fs::read_dir(format!("{root}/spec"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    specs.sort();
    let mut map = Vec::new();
    for path in specs {
        let text = fs::read_to_string(&path).unwrap();
        let field = |key: &str| {
            text.lines()
                .find_map(|s| s.strip_prefix(key))
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };
        let name = field("name:");
        let functions: Vec<String> = field("functions:")
            .trim_matches(|c| c == '[' || c == ']')
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        assert!(!functions.is_empty(), "{name} names no function");
        let mut route = String::new();
        for line in text.lines().map(str::trim) {
            if let Some(r) = line.strip_prefix("- route:") {
                route = r.trim().to_string();
            } else if let Some(entry) = line.strip_prefix("test:") {
                let file = entry.trim().to_string();
                let body = fs::read_to_string(format!("{root}/{file}")).unwrap_or_default();
                let named = !body.is_empty() && functions.iter().all(|f| body.contains(f.as_str()));
                map.push((name.clone(), route.clone(), file, named));
            }
        }
    }
    map
}

#[test]
fn given_spec_validation_entries_when_mapped_then_each_test_file_names_its_functions() {
    let map = route_test_map();
    assert!(map.len() >= 99, "only {} validation entries", map.len());
    for (spec, route, test, named) in &map {
        println!("{spec} {route} {test}");
        assert!(
            *named,
            "{spec} route {route}: {test} is missing or does not name the functions"
        );
    }
    let count = format!("route-to-test map: {} entries", map.len());
    assert!(
        read_report().contains(&count),
        "the report does not record `{count}`"
    );
}

#[test]
fn given_d7_statements_when_report_read_then_each_has_command_and_output_or_skip_reason() {
    let report = read_report();
    for id in ["D6.5", "D7.2", "D7.3", "D7.5", "D7.6"] {
        let row = report
            .lines()
            .find(|s| s.starts_with(&format!("| {id} | ")))
            .unwrap_or_else(|| panic!("missing row {id}"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        if cells[2] == "SKIPPED" {
            assert!(cells[3].len() > 20, "{id} is SKIPPED without a reason");
            continue;
        }
        let head = format!("### {id} evidence");
        let block = report
            .split(head.as_str())
            .nth(1)
            .unwrap_or_else(|| panic!("{id} is {} but has no `{head}` block", cells[2]));
        let block = block.split("\n#").next().unwrap();
        assert!(block.contains("Command: `"), "{id} evidence has no command");
        assert!(block.contains("Output:"), "{id} evidence has no output");
    }
}

/// Data rows of an oracle table: `(function, k, scale)`, comment lines skipped.
fn bound_rows(path: &str) -> Vec<(String, f64, f64)> {
    let text = fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut lines = text.lines().filter(|s| !s.starts_with('#'));
    let head: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let col = |name: &str| head.iter().position(|h| *h == name).unwrap();
    let (f, k, s) = (col("function"), col("k"), col("scale"));
    lines
        .filter(|s| !s.trim().is_empty())
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            Some((c[f].to_string(), c[k].parse().ok()?, c[s].parse().ok()?))
        })
        .collect()
}

/// The spec bound of each function with a `k` column: the largest `k` and the largest
/// `k * eps * scale` (f64) of its rows. Specs state the bound `k * eps * scale` of the row.
fn spec_bounds() -> std::collections::BTreeMap<String, (f64, f64)> {
    let mut map = std::collections::BTreeMap::new();
    for path in [
        "tests/fixtures/discrepancy.tsv",
        "tests/data/cbc.tsv",
        "tests/data/lattice_criterion.tsv",
        "tests/data/star.tsv",
        "tests/data/symmetric_unanchored.tsv",
        "tests/data/weighted_discrepancy.tsv",
    ] {
        for (function, k, scale) in bound_rows(path) {
            let e = map.entry(function).or_insert((0.0_f64, 0.0_f64));
            e.0 = e.0.max(k);
            e.1 = e.1.max(k * f64::EPSILON * scale);
        }
    }
    map
}

/// Literal tolerances of one line: `(text, eps multiple or absolute, value)`.
fn line_tolerances(line: &str) -> Vec<(String, bool, f64)> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    for (at, _) in line.match_indices("e-") {
        let start = line[..at]
            .rfind(|c: char| !(c.is_ascii_digit() || c == '.'))
            .map_or(0, |p| p + 1);
        let end = at
            + 2
            + line[at + 2..]
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(line.len() - at - 2);
        let text = &line[start..end];
        if start < at && end > at + 2 && bytes[start].is_ascii_digit() {
            out.push((text.to_string(), false, text.parse().unwrap()));
        }
    }
    for (at, _) in line.match_indices("EPSILON") {
        let before =
            line[..at].trim_end_matches(|c: char| c.is_alphanumeric() || c == ':' || c == '_');
        let before = before.trim_end_matches("f64::from(").trim_end();
        if let Some(rest) = before.strip_suffix('*') {
            let rest = rest.trim_end();
            let start = rest
                .rfind(|c: char| !(c.is_ascii_digit() || c == '.'))
                .map_or(0, |p| p + 1);
            if let Ok(c) = rest[start..].parse::<f64>() {
                out.push((format!("{} * EPSILON", &rest[start..]), true, c));
            }
        } else if before.ends_with('<') || before.ends_with("<=") {
            out.push(("EPSILON".to_string(), true, 1.0));
        }
    }
    out
}

/// Name of a file as written in the report: forward slashes and no leading `/`.
/// Windows paths use backslashes, so the separators are normalised first.
fn report_file_name(relative: &str) -> String {
    relative
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_string()
}

#[test]
fn given_a_windows_relative_path_when_named_for_the_report_then_it_has_forward_slashes() {
    assert_eq!(
        report_file_name("tests\\common\\mod.rs"),
        "tests/common/mod.rs"
    );
    assert_eq!(report_file_name("/tests/qmc.rs"), "tests/qmc.rs");
}

/// One literal tolerance of a test file: file, enclosing function, literal, checked
/// function (the strictest spec function named in the enclosing item) and whether it is wider.
fn tolerance_scan() -> Vec<(String, String, String, String, bool)> {
    let root = env!("CARGO_MANIFEST_DIR");
    let bounds = spec_bounds();
    let mut files: Vec<_> = fs::read_dir(format!("{root}/tests"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.push(format!("{root}/tests/common/mod.rs").into());
    files.sort();
    let item_start = |s: &str| {
        let t = s.trim_start();
        t.starts_with("fn ")
            || t.starts_with("pub fn ")
            || t.starts_with("pub(crate) fn ")
            || t.starts_with("macro_rules!")
    };
    let mut out = Vec::new();
    for path in files {
        let text = fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let file = report_file_name(&path.strip_prefix(root).unwrap().display().to_string());
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            let compares = t.contains("abs()")
                || t.contains("<=")
                || t.contains("< ")
                || t.contains(">=")
                || t.contains("let tolerance")
                || t.contains("let bound");
            if t.starts_with("//")
                || !compares
                || t.contains("k *")
                || t.contains("k*")
                || t.contains("line_tolerances(")
                || t.contains("abs() >")
            {
                continue;
            }
            let found = line_tolerances(line);
            if found.is_empty() {
                continue;
            }
            let first = (0..=i).rev().find(|&j| item_start(lines[j])).unwrap_or(0);
            let last = (i + 1..lines.len())
                .find(|&j| item_start(lines[j]))
                .unwrap_or(lines.len());
            let item = lines[first].trim().split('(').next().unwrap().to_string();
            let region = lines[first..last].join("\n");
            let function = bounds
                .iter()
                .filter(|(name, _)| {
                    region.match_indices(name.as_str()).any(|(at, _)| {
                        !region[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')
                    })
                })
                .min_by(|a, b| a.1.1.total_cmp(&b.1.1))
                .map(|(name, b)| (name.clone(), *b));
            for (literal, is_eps, value) in found {
                let (name, wider) = match &function {
                    Some((name, (k, abs))) => {
                        (name.clone(), if is_eps { value > *k } else { value > *abs })
                    }
                    None => ("no spec function".to_string(), false),
                };
                out.push((file.clone(), item.clone(), literal, name, wider));
            }
        }
    }
    out
}

#[test]
fn given_spec_bounds_and_test_tolerances_when_compared_then_each_wider_tolerance_is_a_finding() {
    let report = read_report();
    let scan = tolerance_scan();
    assert!(!scan.is_empty(), "no literal tolerance found");
    let (mut wider_count, mut absent) = (0, 0);
    for (file, item, literal, function, wider) in &scan {
        let verdict = if *wider { "wider" } else { "within" };
        let line =
            format!("- tolerance: `{file}` `{item}`: `{literal}` against `{function}`: {verdict}");
        println!("{line}");
        wider_count += usize::from(*wider);
        absent += usize::from(!report.contains(&line));
    }
    assert_eq!(
        absent, 0,
        "the report does not record {absent} tolerance lines"
    );
    let row = report.lines().find(|s| s.starts_with("| D7.3 | ")).unwrap();
    let expected = if wider_count == 0 {
        "| D7.3 | yes |"
    } else {
        "| D7.3 | no |"
    };
    assert!(
        row.starts_with(expected),
        "{wider_count} wider literals, but the row is `{row}`"
    );
    let count = format!(
        "tolerance scan: {} literals, {wider_count} wider",
        scan.len()
    );
    assert!(
        report.contains(&count),
        "the report does not record `{count}`"
    );
}

#[test]
fn given_tolerance_rules_when_applied_to_samples_then_they_read_the_literals() {
    let got = line_tolerances("assert!((y - z).abs() <= 64.0 * f64::EPSILON && g < 1e-13);");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got.iter().any(|(t, eps, _)| *eps && t == "64.0 * EPSILON"));
    assert!(got.iter().any(|(t, eps, _)| !*eps && t == "1e-13"));
    assert_eq!(line_tolerances("assert!(d < f64::EPSILON);")[0].2, 1.0);
    assert_eq!(
        line_tolerances("let x = 1.0 - f64::EPSILON / 2.0;"),
        Vec::new()
    );
}

/// PROVENANCE.md is joined from PROVENANCE.d/; it is not in git, so ask the tool for its text.
fn joined_provenance(root: &str) -> String {
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "PROVENANCE.md"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        shown.status.success(),
        "tools/parts.py --show PROVENANCE.md failed"
    );
    String::from_utf8(shown.stdout).unwrap()
}

#[test]
fn given_spec_citations_when_compared_with_provenance_then_read_fields_match() {
    let root = env!("CARGO_MANIFEST_DIR");
    let provenance = joined_provenance(root);
    let mut specs: Vec<_> = fs::read_dir(format!("{root}/spec"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    specs.sort();
    let (mut citations, mut works) = (0, 0);
    for path in &specs {
        let text = fs::read_to_string(path).unwrap();
        let block = text
            .split("citations:")
            .nth(1)
            .expect("spec without citations");
        let block = block.split("\nvalidation:").next().unwrap();
        for entry in block.split("- source:").skip(1) {
            citations += 1;
            let field = |key: &str| {
                entry
                    .lines()
                    .find_map(|s| s.trim().strip_prefix(key))
                    .map_or_else(
                        || panic!("{}: citation without {key}", path.display()),
                        |s| s.trim().trim_matches('"').to_string(),
                    )
            };
            let source = entry
                .lines()
                .next()
                .unwrap()
                .trim()
                .trim_matches('"')
                .to_string();
            let (locator, read) = (field("locator:"), field("read:"));
            assert_eq!(read, "none", "{}: {source}: read is {read}", path.display());
            assert!(
                locator == "missing" || locator.ends_with("source not read"),
                "{}: {source}: locator `{locator}` names text that read: none did not read",
                path.display()
            );
            for (at, _) in source.match_indices(" (") {
                let year = &source[at + 2..];
                if year.len() > 5
                    && year[..4].bytes().all(|b| b.is_ascii_digit())
                    && &year[4..5] == ")"
                {
                    works += 1;
                    let author = source[..at].rsplit([' ', ';']).next().unwrap();
                    let cited = format!("{author} ({})", &year[..4]);
                    assert!(
                        provenance.contains(&cited),
                        "{}: {cited} is not in PROVENANCE.md",
                        path.display()
                    );
                    assert!(
                        provenance.contains("(`read: none`)"),
                        "PROVENANCE.md does not mark read: none"
                    );
                }
            }
            if source.starts_with("scipy") {
                assert!(provenance.contains("| scipy (`scipy.stats.qmc`) | 1.16.3 |"));
            }
        }
    }
    let count = format!(
        "citation check: {} specs, {citations} citations, {works} published works",
        specs.len()
    );
    println!("{count}");
    assert!(
        read_report().contains(&count),
        "the report does not record `{count}`"
    );
}

#[test]
fn given_route_o_entries_when_test_files_read_then_expected_values_come_from_oracle_tables() {
    let root = env!("CARGO_MANIFEST_DIR");
    let markers = [
        "Table::read",
        "replay_",
        "tests/data",
        "include_str!",
        "fixtures/",
    ];
    let mut files: Vec<String> = route_test_map()
        .into_iter()
        .filter(|(_, route, _, _)| route == "O")
        .map(|(_, _, file, _)| file)
        .collect();
    files.sort();
    files.dedup();
    for file in &files {
        let body = fs::read_to_string(format!("{root}/{file}")).unwrap();
        let marker = markers.iter().find(|m| body.contains(*m));
        println!("{file}: {marker:?}");
        assert!(marker.is_some(), "{file} reads no oracle table for route O");
    }
    let count = format!(
        "route O independence: {} test files read an oracle table",
        files.len()
    );
    println!("{count}");
    assert!(
        read_report().contains(&count),
        "the report does not record `{count}`"
    );
}

#[test]
fn given_mutants_reports_when_counted_then_each_campaign_score_is_recorded() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut files: Vec<_> = fs::read_dir(format!("{root}/docs/mutants"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    files.sort();
    let report = read_report();
    let (mut open, mut missing) = (0, 0);
    for path in &files {
        let text = fs::read_to_string(path).unwrap();
        let first = text.lines().next().unwrap();
        let n: Vec<u32> = first
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        let (before, killed, equivalent) = (n[0], n[1], n[2]);
        let unexplained = before - killed - equivalent;
        open += unexplained;
        if unexplained > 0 {
            assert!(
                text.contains("Not shown by a test"),
                "{}: live mutant without a reason",
                path.display()
            );
        }
        let name = path.file_name().unwrap().to_string_lossy();
        let line = format!(
            "- mutants: `{name}`: not caught before {before}, killed {killed}, equivalent {equivalent}, live {unexplained}, score {killed}/{}",
            before - equivalent
        );
        println!("{line}");
        missing += usize::from(!report.contains(&line));
    }
    assert_eq!(
        missing, 0,
        "the report does not record {missing} campaign lines"
    );
    let count = format!("mutants campaigns: {}, live mutants {open}", files.len());
    println!("{count}");
    assert!(
        report.contains(&count),
        "the report does not record `{count}`"
    );
}

/// Compiles `source` as a library against the rlib that this test binary links, with rustc.
fn rustc_probe(name: &str, source: &str) -> std::process::Output {
    // Classic layout: target/<profile>/deps/{test, rlib}. Split build-dir layout:
    // target/<profile>/build/<package>/<hash>/out/{test, rlib}.
    let exe = std::env::current_exe().unwrap();
    let mut dirs = vec![exe.parent().unwrap().to_path_buf()];
    if let Some(build) = exe.ancestors().find(|a| a.ends_with("build")) {
        if let Ok(packages) = fs::read_dir(build) {
            for package in packages.filter_map(Result::ok) {
                if let Ok(units) = fs::read_dir(package.path()) {
                    dirs.extend(units.filter_map(Result::ok).map(|u| u.path().join("out")));
                }
            }
        }
    }
    let rlib = dirs
        .iter()
        .filter_map(|d| fs::read_dir(d).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with("libricemath_qmc-")
                && std::path::Path::new(&n)
                    .extension()
                    .is_some_and(|ext| ext == "rlib")
        })
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
        .expect("no libricemath_qmc rlib in the test build directory")
        .path();
    let deps = rlib.parent().unwrap();
    let core = dirs
        .iter()
        .filter_map(|d| fs::read_dir(d).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with("libricemath_core-")
                && std::path::Path::new(&n)
                    .extension()
                    .is_some_and(|ext| ext == "rlib")
        })
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
        .expect("no libricemath_core rlib in the test build directory")
        .path();
    let dir = exe
        .ancestors()
        .find(|a| a.ends_with("target"))
        .unwrap_or_else(|| exe.parent().unwrap())
        .join("sverif-probe");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}.rs"));
    fs::write(&file, source).unwrap();
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let mut cmd = std::process::Command::new(rustc);
    // A cross build (`cargo test --target T`) puts the rlib under target/T/; the probe must
    // compile for T too, or rustc rejects the rlib with E0461.
    if let Some(triple) = probe_target_triple(&exe) {
        cmd.arg("--target").arg(triple);
    }
    cmd.args([
        "--edition",
        "2021",
        "--crate-type",
        "lib",
        "--emit",
        "metadata",
    ])
    .arg("--crate-name")
    .arg(name)
    .arg("--out-dir")
    .arg(&dir)
    .arg("--extern")
    .arg(format!("ricemath_qmc={}", rlib.display()))
    .arg("--extern")
    .arg(format!("ricemath_core={}", core.display()))
    .arg("-L")
    .arg(format!("dependency={}", deps.display()));
    for dir in &dirs {
        cmd.arg("-L").arg(format!("dependency={}", dir.display()));
    }
    cmd.arg(&file).output().expect("rustc did not start")
}

/// The target triple of the test binary when cargo built it with `--target`: the nearest path
/// component of `exe` that names the compiled architecture and OS (target/<triple>/<profile>/...).
/// `None` for a host build (target/<profile>/...), where rustc's default target is correct.
fn probe_target_triple(exe: &std::path::Path) -> Option<String> {
    let arch = std::env::consts::ARCH;
    let os = format!("-{}", std::env::consts::OS);
    exe.ancestors()
        .skip(1)
        .filter_map(|a| a.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .find(|n| n.starts_with(arch) && n.contains(&os))
}

#[test]
fn given_cross_build_path_when_probe_target_is_read_then_triple_of_the_binary() {
    // Regression for the E0461 cross failure: the triple is read from the build path.
    let arch = std::env::consts::ARCH;
    let os = std::env::consts::OS;
    let triple = match arch {
        "riscv64" => format!("riscv64gc-unknown-{os}-gnu"),
        _ => format!("{arch}-unknown-{os}-gnu"),
    };
    let cross = std::path::PathBuf::from("/w/target")
        .join(&triple)
        .join("debug/deps/sverif-0123");
    assert_eq!(probe_target_triple(&cross), Some(triple.clone()));
    let split = std::path::PathBuf::from("/w/target")
        .join(&triple)
        .join("debug/build/ricemath-qmc/ab12/out/sverif-0123");
    assert_eq!(probe_target_triple(&split), Some(triple));
    let host = std::path::Path::new("/w/target/debug/deps/sverif-0123");
    assert_eq!(probe_target_triple(host), None);
}

#[test]
fn given_foreign_float_impl_when_rustc_compiles_it_then_sealed_trait_error() {
    // F1 / D1.5: control first, so a failure below cannot come from a bad --extern path.
    let control = rustc_probe(
        "sverif_sealed_control",
        "pub fn take<T: ricemath_qmc::Float>(x: T) -> T { x }\n\
         pub fn call() -> f64 { take(0.5f64) + take(0.25f32) as f64 }\n",
    );
    assert!(
        control.status.success(),
        "control probe failed: {}",
        String::from_utf8_lossy(&control.stderr)
    );
    let probe = rustc_probe(
        "sverif_sealed_foreign",
        "#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]\n\
         pub struct Foreign(pub f64);\n\
         impl ricemath_qmc::Float for Foreign {}\n",
    );
    let stderr = String::from_utf8_lossy(&probe.stderr);
    assert!(!probe.status.success(), "foreign Float impl compiled");
    assert!(
        stderr.contains("Foreign: ricemath_qmc::float::private::Sealed")
            || stderr.contains("Foreign: Sealed"),
        "no sealed-trait error: {stderr}"
    );
    assert!(stderr.contains("E0277"), "{stderr}");
}

/// Header callables (`rm_qmc_*` names followed by `(`).
fn header_callables() -> std::collections::BTreeSet<String> {
    let header = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/capi/include/ricemath_qmc.h"
    ))
    .unwrap();
    let mut names = std::collections::BTreeSet::new();
    for (at, _) in header.match_indices("rm_qmc_") {
        let rest = &header[at..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap();
        if rest[end..].starts_with('(') {
            names.insert(rest[..end].to_string());
        }
    }
    names
}

#[test]
fn given_present_cgo_functions_when_error_replay_read_then_six_codes_reached_or_absent_named() {
    // F1 / D5.7: the six C status codes against the cgo wrapper, its tests and the report grid.
    let root = env!("CARGO_MANIFEST_DIR");
    let header = fs::read_to_string(format!("{root}/capi/include/ricemath_qmc.h")).unwrap();
    let cgo = fs::read_to_string(format!("{root}/go/cgo/qmccgo.go")).unwrap();
    let cgo_test = fs::read_to_string(format!("{root}/go/cgo/qmccgo_test.go")).unwrap();
    let report = read_report();
    let grid = report
        .split("### D5.7 cgo six-code grid")
        .nth(1)
        .expect("report has no `### D5.7 cgo six-code grid` block");
    let grid = grid.split("\n#").next().unwrap();
    let codes = [
        ("RM_QMC_OK", 0, "code == 0", "err != nil"),
        (
            "RM_QMC_INVALID_INPUT",
            1,
            "case C.RM_QMC_INVALID_INPUT",
            "*qmc.InvalidInputError",
        ),
        (
            "RM_QMC_LENGTH_MISMATCH",
            2,
            "case C.RM_QMC_LENGTH_MISMATCH",
            "*qmc.LengthMismatchError",
        ),
        ("RM_QMC_NULL_POINTER", 3, "", ""),
        ("RM_QMC_PANIC", 4, "", ""),
        ("RM_QMC_UNKNOWN_ERROR", 5, "", ""),
    ];
    for (name, value, branch, check) in codes {
        assert!(
            header.contains(&format!("#define {name} {value}\n")),
            "{name}"
        );
        let row = grid
            .lines()
            .find(|s| s.starts_with(&format!("| {value} | `{name}` |")))
            .unwrap_or_else(|| panic!("grid has no row for {name}"));
        let reached = !branch.is_empty() && cgo.contains(branch) && cgo_test.contains(check);
        if reached {
            assert!(
                row.contains("| reached |"),
                "{name} is reached but the row says: {row}"
            );
        } else {
            assert!(
                row.contains("| not reached |"),
                "{name} is not reached: {row}"
            );
            let reason = row.split('|').nth(4).unwrap().trim();
            assert!(reason.len() > 20, "{name} has no reason: {row}");
        }
    }
    // The generic branch must still map every other code to an error, not to success.
    assert!(cgo.contains("rm_qmc_error_kind_name(code)"));
    let absent: Vec<_> = header_callables()
        .into_iter()
        .filter(|n| !cgo.contains(&format!("C.{n}(")) && !cgo.contains(&format!("C.{n},")))
        .collect();
    assert_ne!(absent.len(), 0, "header parse found no absent cgo function");
    for name in &absent {
        assert!(
            grid.contains(&format!("`{name}`")),
            "report does not name absent cgo function {name}"
        );
    }
}

// ---- D4 property campaigns (QMC-SVERIF-FIX-R3-3) ----

/// Test-local splitmix64 stream: iid inputs for the D4 campaigns (route P, no crate code).
fn d4_next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn d4_unit(state: &mut u64) -> f64 {
    unit_from_u64::<f64>(d4_next(state))
}

#[test]
fn given_d4_2_grid_when_radical_inverse_stratified_then_each_interval_hit_once() {
    for base in [2_u32, 3, 5, 7] {
        for m in 0..=6_u32 {
            let cells = u128::from(base).pow(m);
            let mut hit = vec![false; usize::try_from(cells).unwrap()];
            for n in 0..u64::try_from(cells).unwrap() {
                let (num, den) = ricemath_qmc::radical_inverse_exact(n, base).unwrap();
                let cell = usize::try_from(num * cells / den).unwrap();
                assert!(!hit[cell], "base {base} m {m} n {n}");
                hit[cell] = true;
                // Base 2: the float route is exact, so it falls in the same interval. In other
                // bases truncation (design point Q2) can put a cell endpoint one cell lower.
                if base == 2 {
                    let x: f64 = radical_inverse(n, base).unwrap();
                    let width = f64::from(u32::try_from(cells).unwrap());
                    let low = f64::from(u32::try_from(cell).unwrap()) / width;
                    let high = f64::from(u32::try_from(cell + 1).unwrap()) / width;
                    assert!(low <= x && x < high, "float route base {base} m {m} n {n}");
                }
            }
        }
    }
}

/// Degrees of the Sobol coordinates 1 to 3, read from the generated table (not typed).
fn d4_sobol_degrees() -> Vec<u32> {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/generated/sobol.rs"
    ))
    .unwrap();
    text.lines()
        .map(str::trim)
        .filter(|s| s.starts_with('(') && s.ends_with("]),"))
        .take(3)
        .map(|s| s[1..].split(',').next().unwrap().trim().parse().unwrap())
        .collect()
}

/// Every elementary interval of volume 2^(t-m) holds 2^t of the 2^m points (`bits` row-major).
fn d4_assert_net(bits: &[u64], s: usize, m: u32, t: u32, what: &str) {
    let t = t.min(m);
    let k = m - t;
    let mut split = vec![0_u32; s];
    loop {
        if split.iter().sum::<u32>() == k {
            let mut count = vec![0_u32; 1 << k];
            for p in bits.chunks(s) {
                let mut key = 0_usize;
                for (x, &d) in p.iter().zip(split.iter()) {
                    if d > 0 {
                        key = (key << d) | usize::try_from(x >> (64 - d)).unwrap();
                    }
                }
                count[key] += 1;
            }
            assert!(
                count.iter().all(|&c| c == 1 << t),
                "{what} s {s} m {m} split {split:?}"
            );
        }
        let mut j = 0;
        while j < s {
            split[j] += 1;
            if split[j] <= k {
                break;
            }
            split[j] = 0;
            j += 1;
        }
        if j == s {
            return;
        }
    }
}

fn d4_float_bits(x: f64) -> u64 {
    // Exact binary digits of x in [0, 1): the net test reads at most 8 of the top 16.
    let (mut v, mut bits) = (x, 0_u64);
    for _ in 0..16 {
        v *= 2.0;
        let digit = v >= 1.0;
        if digit {
            v -= 1.0;
        }
        bits = (bits << 1) | u64::from(digit);
    }
    bits << 48
}

#[test]
fn given_d4_3_grid_when_sobol_variants_checked_then_each_is_a_t_m_s_net() {
    let degrees = d4_sobol_degrees();
    assert_eq!(degrees.len(), 3);
    for s in 1..=4_usize {
        let t: u32 = degrees[..s - 1].iter().map(|d| d - 1).sum();
        for m in 0..=8_u32 {
            let n = 1_u64 << m;
            let mut plain = Vec::new();
            let mut row = vec![0_u64; s];
            for i in 0..n {
                ricemath_qmc::sobol_point_u64(i, &mut row).unwrap();
                plain.extend_from_slice(&row);
            }
            d4_assert_net(&plain, s, m, t, "sobol_point_u64");
            for seed in [0_u64, 1, 0x5eed_d403, u64::MAX] {
                let (mut owen, mut lms, mut shift) = (Vec::new(), Vec::new(), Vec::new());
                let mut f = vec![0.0_f64; s];
                for i in 0..n {
                    owen_sobol::owen_sobol_point(i, seed, &mut f).unwrap();
                    owen.extend(f.iter().map(|&x| d4_float_bits(x)));
                    owen_sobol::digital_shift_sobol_point(i, seed, &mut f).unwrap();
                    shift.extend(f.iter().map(|&x| d4_float_bits(x)));
                    owen_sobol::lms_sobol_point_u64(i, seed, &mut row).unwrap();
                    lms.extend_from_slice(&row);
                }
                d4_assert_net(&owen, s, m, t, "owen_sobol_point");
                d4_assert_net(&shift, s, m, t, "digital_shift_sobol_point");
                d4_assert_net(&lms, s, m, t, "lms_sobol_point_u64");
            }
        }
    }
}

fn d4_gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[test]
fn given_d4_7_coprime_grid_when_lattice_run_then_periodic_and_distinct() {
    let start = std::time::Instant::now();
    for big_n in 2..=64_u64 {
        let gens: Vec<u64> = (1..big_n).filter(|&g| d4_gcd(g, big_n) == 1).collect();
        for &g in &gens {
            let mut seen = std::collections::HashSet::new();
            let (mut a, mut b) = ([0.0_f64], [0.0_f64]);
            for n in 0..big_n {
                lattice_point(n, big_n, &[g], &mut a).unwrap();
                for k in [1_u64, 7, (u64::MAX - n) / big_n] {
                    lattice_point(n + k * big_n, big_n, &[g], &mut b).unwrap();
                    assert_eq!(
                        a[0].to_bits(),
                        b[0].to_bits(),
                        "N {big_n} g {g} n {n} k {k}"
                    );
                }
                assert!(seen.insert(a[0].to_bits()), "N {big_n} g {g} n {n} repeats");
            }
        }
        // A two-dimensional coprime vector: the points of one period are distinct.
        let generator = [1, *gens.last().unwrap()];
        let mut seen = std::collections::HashSet::new();
        let mut p = [0.0_f64; 2];
        for n in 0..big_n {
            lattice_point(n, big_n, &generator, &mut p).unwrap();
            assert!(seen.insert((p[0].to_bits(), p[1].to_bits())));
        }
    }
    assert!(start.elapsed().as_secs_f64() < 120.0);
}

type D4Disc = fn(&[f64], usize) -> Result<f64, Error>;

fn d4_close(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0),
        "{what}: {a} vs {b}"
    );
}

#[test]
fn given_d4_10_fifty_sets_when_permuted_reflected_shifted_then_discrepancies_invariant() {
    let start = std::time::Instant::now();
    let all: [(&str, D4Disc, bool); 4] = [
        ("l2_star", ricemath_qmc::l2_star_discrepancy_squared, false),
        ("centered", ricemath_qmc::centered_discrepancy_squared, true),
        (
            "wrap_around",
            ricemath_qmc::wrap_around_discrepancy_squared,
            true,
        ),
        ("mixture", ricemath_qmc::mixture_discrepancy_squared, true),
    ];
    let mut state = 0xd410_u64;
    for set in 0..50_usize {
        let dim = 1 + set % 4;
        let n = 2 + set % 31;
        let points: Vec<f64> = (0..n * dim).map(|_| d4_unit(&mut state)).collect();
        // Permutation: reverse, then rotate by set modulo n.
        let mut rows: Vec<&[f64]> = points.chunks(dim).collect();
        rows.reverse();
        rows.rotate_left(set % n);
        let permuted: Vec<f64> = rows.concat();
        let reflected: Vec<f64> = points.iter().map(|x| 1.0 - x).collect();
        let c = d4_unit(&mut state);
        let shifted: Vec<f64> = points.iter().map(|x| (x + c) % 1.0).collect();
        for (name, f, reflect) in all {
            let base = f(&points, dim).unwrap();
            d4_close(
                base,
                f(&permuted, dim).unwrap(),
                &format!("{name} permutation set {set}"),
            );
            if reflect {
                d4_close(
                    base,
                    f(&reflected, dim).unwrap(),
                    &format!("{name} reflection set {set}"),
                );
            }
            if name == "wrap_around" {
                d4_close(
                    base,
                    f(&shifted, dim).unwrap(),
                    &format!("{name} shift set {set}"),
                );
            }
        }
    }
    assert!(start.elapsed().as_secs_f64() < 120.0);
}

#[test]
fn given_d4_11_fixed_seed_when_qmc_compared_with_iid_then_smaller_and_falling() {
    let all: [(&str, D4Disc); 4] = [
        ("l2_star", ricemath_qmc::l2_star_discrepancy_squared),
        ("centered", ricemath_qmc::centered_discrepancy_squared),
        ("wrap_around", ricemath_qmc::wrap_around_discrepancy_squared),
        ("mixture", ricemath_qmc::mixture_discrepancy_squared),
    ];
    let dim = 2;
    let sets = |n: u64| {
        let (mut sob, mut hal) = (Vec::new(), Vec::new());
        let mut p = [0.0_f64; 2];
        for i in 0..n {
            sobol::sobol_point(i, &mut p).unwrap();
            sob.extend_from_slice(&p);
            halton_point(i, &mut p).unwrap();
            hal.extend_from_slice(&p);
        }
        (sob, hal)
    };
    let mut state = 0xd411_u64;
    let iid: Vec<f64> = (0..256 * dim).map(|_| d4_unit(&mut state)).collect();
    let (sob, hal) = sets(256);
    for (name, f) in all {
        let r = f(&iid, dim).unwrap();
        assert!(f(&sob, dim).unwrap() < r, "{name} sobol vs iid");
        assert!(f(&hal, dim).unwrap() < r, "{name} halton vs iid");
        let mut last = (f64::INFINITY, f64::INFINITY);
        for n in [16_u64, 64, 256, 1024] {
            let (s, h) = sets(n);
            let now = (f(&s, dim).unwrap(), f(&h, dim).unwrap());
            assert!(now.0 < last.0 && now.1 < last.1, "{name} n {n}");
            last = now;
        }
    }
}

#[test]
fn given_d4_12_random_sets_when_discrepancies_computed_then_no_negative_beyond_bound() {
    let mut state = 0xd412_u64;
    for set in 0..400_usize {
        let dim = 1 + set % 6;
        let n = 1 + set % 40;
        let mut points: Vec<f64> = (0..n * dim).map(|_| d4_unit(&mut state)).collect();
        if set % 5 == 0 {
            // Repeated points and corners stress the cancellation.
            let first = points[..dim].to_vec();
            for row in points.chunks_mut(dim) {
                row.copy_from_slice(&first);
            }
        }
        if set % 7 == 0 {
            for x in &mut points {
                *x = if *x < 0.5 { 0.0 } else { 1.0 };
            }
        }
        let l2: f64 = ricemath_qmc::l2_star_discrepancy_squared(&points, dim).unwrap();
        let cd: f64 = ricemath_qmc::centered_discrepancy_squared(&points, dim).unwrap();
        let wa: f64 = ricemath_qmc::wrap_around_discrepancy_squared(&points, dim).unwrap();
        // Spec: t1 = -(4/3)^s; the rounding bound is k * eps * scale with scale (3/2)^s.
        let bound = 64.0 * f64::EPSILON * 1.5_f64.powi(i32::try_from(dim).unwrap());
        assert!(l2 >= -bound, "l2_star set {set}: {l2}");
        assert!(cd >= -bound, "centered set {set}: {cd}");
        assert!(wa >= -bound, "wrap_around set {set}: {wa}");
    }
}

#[test]
fn given_d4_16_grid_when_criterion_and_cbc_run_then_bounds_and_coprimality_hold() {
    let start = std::time::Instant::now();
    for big_n in 2..=128_u64 {
        // Closed form for dim 1, g = 1: e2 = w / N^2 (sum of q over a period is 1/N).
        for w in [0.0_f64, 0.25, 1.0, 3.0] {
            let e2: f64 = lattice::lattice_criterion(big_n, &[1], &[w]).unwrap();
            let want = w / f64::from(u32::try_from(big_n * big_n).unwrap());
            assert!(
                (e2 - want).abs() <= 1e-15_f64.max(1e-12 * want),
                "N {big_n} w {w}"
            );
        }
        let weights = [1.0_f64, 0.5, 0.25];
        let mut vector = [0_u64; 3];
        let mut work = vec![0.0_f64; usize::try_from(big_n).unwrap()];
        let e2 = lattice::cbc_generator(big_n, &weights, &mut vector, &mut work).unwrap();
        assert!(e2 >= 0.0);
        for &g in &vector {
            assert_eq!(d4_gcd(g, big_n), 1, "cbc N {big_n} vector {vector:?}");
        }
        let again: f64 = lattice::lattice_criterion(big_n, &vector, &weights).unwrap();
        d4_close(e2, again, "cbc criterion");
        let mut korobov = [0_u64; 3];
        for a in 1..big_n {
            ricemath_qmc::korobov_generator(a, big_n, &mut korobov).unwrap();
            let k: f64 = lattice::lattice_criterion(big_n, &korobov, &weights).unwrap();
            assert!(k >= 0.0, "korobov N {big_n} a {a}");
            if a == 1 {
                assert!(
                    e2 <= k * (1.0 + 1e-12),
                    "N {big_n}: cbc {e2} above korobov a=1 {k}"
                );
            }
        }
    }
    assert!(start.elapsed().as_secs_f64() < 120.0);
}

#[test]
fn given_d4_11_and_d4_12_when_report_read_then_yes_with_test_or_skipped_with_reason() {
    let report = read_report();
    for id in ["D4.11", "D4.12"] {
        let row = report
            .lines()
            .find(|s| s.starts_with(&format!("| {id} | ")))
            .unwrap_or_else(|| panic!("missing {id}"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        match cells[2] {
            "yes" => {
                let name = cells[3]
                    .split_whitespace()
                    .nth(1)
                    .unwrap()
                    .trim_end_matches(':');
                assert!(name.starts_with("given_"), "{row}");
                let source = include_str!("sverif.rs");
                assert!(source.contains(&format!("fn {name}()")), "{row}");
            }
            "SKIPPED" => assert!(cells[3].len() > 20, "{row}"),
            other => panic!("{id}: {other}"),
        }
    }
}

#[test]
// QMC-SVERIF-FIX-R3-2 (F1): the grids of dod.md are in the fresh table with their prescribed counts; each row
// is replayed for both types by given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold.
fn given_dod_grids_when_fresh_table_counted_then_each_grid_has_its_rows() {
    use std::collections::BTreeSet;
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let mask = u64::MAX;
    for kind in ["f32", "f64"] {
        let rows: Vec<Vec<&str>> = text
            .lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .filter(|r| r[1] == kind)
            .collect();
        // D2.3 and D2.13: coordinates 0..999 for 20 fresh n per type, route O (k = 0).
        for function in ["halton_point", "sobol_point_u64"] {
            let grid: BTreeSet<&str> = rows
                .iter()
                .filter(|r| r[0] == function && r[5] == "1000" && r[9] == "0")
                .filter(|r| r[8].split(',').count() == 1000)
                .map(|r| r[2])
                .collect();
            assert_eq!(grid.len(), 20, "{kind} {function}");
        }
        // D2.10: shifts near 1 (1 - epsilon) and below 2^-64, route O.
        let top = if kind == "f32" {
            1.0 - 2f64.powi(-24)
        } else {
            1.0 - 2f64.powi(-53)
        };
        let shifted: Vec<_> = rows
            .iter()
            .filter(|r| r[0] == "shifted_lattice_point" && r[9] == "0")
            .filter(|r| {
                let w: Vec<f64> = r[7].split(',').map(|v| v.parse().unwrap()).collect();
                w.contains(&top) && w.iter().any(|&v| v > 0.0 && v < 2f64.powi(-64))
            })
            .collect();
        assert!(shifted.len() >= 12, "{kind}: D2.10 {}", shifted.len());
        d35_rows(kind, &rows);
        // D3.8: lattice moduli 1, 2^64 - 1 and 2^64 - 59, and n >= N reduced modulo N.
        let moduli: BTreeSet<u64> = rows
            .iter()
            .filter(|r| r[0] == "lattice_point")
            .map(|r| r[3].parse().unwrap())
            .collect();
        for modulus in [1, mask, mask - 58] {
            assert!(moduli.contains(&modulus), "{kind} D3.8 {modulus}");
        }
        assert!(rows.iter().any(|r| r[0] == "lattice_point"
            && r[3] == "97"
            && r[2].parse::<u64>().unwrap() >= 97));
        // D3.11: corners, single points and equal sets of the four kernel discrepancies.
        let corners = rows
            .iter()
            .filter(|r| r[0] == "l2_star_discrepancy_squared")
            .filter(|r| r[6].split(',').all(|v| v == "0.0" || v == "1.0"))
            .count();
        assert!(corners >= 3, "{kind} D3.11 {corners}");
    }
}

/// D3.5: route O (k = 0, bit-exact) rows at each extreme index for every u64 point function.
fn d35_rows(kind: &str, rows: &[Vec<&str>]) {
    use std::collections::BTreeSet;
    for index in D35_INDICES {
        let functions: BTreeSet<&str> = rows
            .iter()
            .filter(|r| r[2] == index && r[9] == "0")
            .map(|r| r[0])
            .collect();
        for function in [
            "unit_from_u64",
            "van_der_corput",
            "radical_inverse",
            "halton_point",
            "scrambled_halton_point",
            "sobol_point",
            "sobol_point_u64",
            "owen_sobol_point",
            "permuted_halton_point",
            "digital_shift_sobol_point",
            "lms_sobol_point",
            "lms_sobol_point_u64",
            "lattice_point",
        ] {
            assert!(
                functions.contains(function),
                "{kind} D3.5 {index} {function}"
            );
        }
    }
}

#[test]
fn given_closed_findings_when_report_read_then_repairs_have_evidence() {
    let report = read_report();
    for id in [
        "D2.22", "D3.1", "D3.2", "D3.3", "D3.9", "D3.10", "D3.12", "D3.13", "D3.14",
    ] {
        let row = report
            .split("### Independently rechecked repairs")
            .nth(1)
            .unwrap()
            .lines()
            .find(|line| line.starts_with(&format!("| {id} |")))
            .unwrap_or_else(|| panic!("missing repair {id}"));
        assert!(row.contains("closed") && row.contains("given_"), "{row}");
    }
}

const BOUND_FUNCTIONS: [&str; 22] = [
    "unit_from_u64",
    "van_der_corput",
    "radical_inverse",
    "scrambled_radical_inverse",
    "permuted_radical_inverse",
    "owen_van_der_corput",
    "halton_point",
    "scrambled_halton_point",
    "permuted_halton_point",
    "leaped_halton_point",
    "hammersley_point",
    "sobol_point",
    "sobol_point_with",
    "owen_sobol_point",
    "digital_shift_sobol_point",
    "lms_sobol_point",
    "interlaced_sobol_point",
    "lattice_point",
    "shifted_lattice_point",
    "embedded_lattice_point",
    "halton_points",
    "sobol_points_with",
];

fn exact_bound_calls<T: Float>(stream: &mut impl std::io::Write, kind: &str) {
    for i in 0..1000 {
        let index = fresh_index(i + 90_000);
        let seed = fresh_index(i + 95_000);
        for function in BOUND_FUNCTIONS {
            let (n, a, b, dim, input, weights) = match function {
                "radical_inverse" => (
                    index,
                    [2, 3, 7, 7919, 65521, 4_294_967_291][usize::try_from(i % 6).unwrap()],
                    0,
                    1,
                    "-".to_owned(),
                    "-",
                ),
                "scrambled_radical_inverse" | "permuted_radical_inverse" => {
                    (index, 7, seed, 1, "-".to_owned(), "-")
                }
                "unit_from_u64" | "van_der_corput" | "owen_van_der_corput" => {
                    (index, seed, 0, 1, "-".to_owned(), "-")
                }
                "leaped_halton_point" => (index >> 3, 7, 0, 3, "-".to_owned(), "-"),
                "hammersley_point" => (index % u64::MAX, u64::MAX, 0, 3, "-".to_owned(), "-"),
                "halton_points" | "sobol_points_with" => (index >> 1, 2, 0, 3, "-".to_owned(), "-"),
                "interlaced_sobol_point" => (index, 2 + i % 3, 0, 3, "-".to_owned(), "-"),
                "lattice_point" | "shifted_lattice_point" | "embedded_lattice_point" => (
                    index,
                    if function == "embedded_lattice_point" {
                        63
                    } else {
                        u64::MAX - 58
                    },
                    0,
                    3,
                    format!("1,{},{}", fresh_index(i + 99_000), u64::MAX - 1),
                    if function == "shifted_lattice_point" {
                        "0.5,0.75,0"
                    } else {
                        "-"
                    },
                ),
                _ => (index, seed, 0, 3, "-".to_owned(), "-"),
            };
            let line = format!("{function}\t{kind}\t{n}\t{a}\t{b}\t{dim}\t{input}\t{weights}");
            let columns: Vec<_> = line.split('\t').collect();
            let call = FreshCall::<T>::new(&columns, &line).call0();
            let values = call
                .out
                .iter()
                .map(|v| v.to_f64().to_string())
                .collect::<Vec<_>>()
                .join(",");
            writeln!(stream, "{line}\t{values}").unwrap();
        }
    }
}

#[test]
fn given_1000_fresh_points_when_exact_fractions_compared_then_both_float_neighbors_bound() {
    use std::process::{Command, Stdio};
    let mut child = Command::new("python3")
        .args(["-I", "tools/sverif/exact_bounds.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut stream = std::io::BufWriter::new(child.stdin.take().unwrap());
        exact_bound_calls::<f32>(&mut stream, "f32");
        exact_bound_calls::<f64>(&mut stream, "f64");
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "exact bounds: 22 point functions x 2 types x 1000 fresh calls passed"
    );
}

#[test]
fn given_finite_f32_sets_when_kernel_overflows_then_points_error_replaces_nonfinite() {
    type D32 = fn(&[f32], usize) -> Result<f32, Error>;
    type D64 = fn(&[f64], usize) -> Result<f64, Error>;
    let functions: [(D32, D64, usize); 4] = [
        (
            disc::centered_discrepancy_squared,
            disc::centered_discrepancy_squared,
            256,
        ),
        (
            periodic::wrap_around_discrepancy_squared,
            periodic::wrap_around_discrepancy_squared,
            256,
        ),
        (
            periodic::mixture_discrepancy_squared,
            periodic::mixture_discrepancy_squared,
            256,
        ),
        (
            disc::symmetric_discrepancy_squared,
            disc::symmetric_discrepancy_squared,
            128,
        ),
    ];
    for (single, double, dim) in functions {
        assert!(double(&vec![0.0; dim], dim).unwrap().is_finite());
        assert!(matches!(
            double(&vec![0.0; 2048], 2048),
            Err(Error::InvalidInput { name: "points", .. })
        ));
        assert!(matches!(
            single(&vec![0.0; dim], dim),
            Err(Error::InvalidInput { name: "points", .. })
        ));
    }
    for function in [
        disc::weighted_l2_star_discrepancy_squared::<f32>,
        disc::weighted_centered_discrepancy_squared,
    ] {
        assert!(matches!(
            function(&[0.0; 2], 2, &[f32::MAX; 2]),
            Err(Error::InvalidInput {
                name: "weights",
                ..
            })
        ));
    }
}

fn rejected_kind<V: core::fmt::Debug>(result: Result<V, Error>, field: &str, length: bool) {
    let error = result.unwrap_err();
    assert_eq!(
        matches!(error, Error::LengthMismatch { .. }),
        length,
        "{error:?}"
    );
    first_error::<()>(Err(error), field);
}

fn rejected_grids<T: Float>() {
    // These complement the both-sides and precedence calls in the existing boundary helpers.
    for dim in [0, 1001] {
        rejected_kind(halton_point(0, &mut vec![T::HALF; dim]), "out", false);
        rejected_kind(
            sobol::interlaced_sobol_point(0, 1, &mut vec![T::HALF; dim]),
            "out",
            false,
        );
    }
    for alpha in 1..=4 {
        let max = 1000 / usize::try_from(alpha).unwrap();
        sobol::interlaced_sobol_point(0, alpha, &mut vec![T::ZERO; max]).unwrap();
        rejected_kind(
            sobol::interlaced_sobol_point(0, alpha, &mut vec![T::ZERO; max + 1]),
            "out",
            false,
        );
    }
    rejected_kind(lattice_point(0, 1, &[], &mut [T::ZERO]), "generator", true);
    rejected_kind(
        lattice::shifted_lattice_point(0, 1, &[1], &[], &mut [T::ZERO]),
        "shift",
        true,
    );
    rejected_kind(
        lattice::embedded_lattice_point(0, 1, &[], &mut [T::ZERO]),
        "generator",
        true,
    );
    rejected_kind(
        lattice::lattice_criterion::<T>(2, &[1], &[]),
        "weights",
        true,
    );
    rejected_kind(
        lattice::cbc_generator(2, &[T::ONE], &mut [], &mut []),
        "out",
        true,
    );
    rejected_kind(
        lattice::cbc_generator(2, &[T::ONE], &mut [0], &mut []),
        "work",
        true,
    );
    rejected_numerical_grids::<T>();
}

fn rejected_numerical_grids<T: Float>() {
    type D<T> = fn(&[T], usize) -> Result<T, Error>;
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        for function in [
            disc::weighted_l2_star_discrepancy_squared::<T>,
            disc::weighted_centered_discrepancy_squared,
        ] {
            rejected_kind(function(&[T::HALF], 1, &[]), "weights", true);
            rejected_kind(
                function(&[T::HALF], 1, &[T::from_f64(value)]),
                "weights",
                false,
            );
            rejected_kind(
                function(&[T::from_f64(value)], 1, &[T::ONE]),
                "points",
                false,
            );
        }
        rejected_kind(
            lattice::lattice_criterion(2, &[1], &[T::from_f64(value)]),
            "weights",
            false,
        );
        rejected_kind(
            lattice::cbc_generator(2, &[T::from_f64(value)], &mut [0], &mut [T::ZERO; 2]),
            "weights",
            false,
        );
        rejected_kind(
            lattice::shifted_lattice_point(0, 1, &[1], &[T::from_f64(value)], &mut [T::ZERO]),
            "shift",
            false,
        );
    }
    // Lattice has no 1000-coordinate ceiling: its contract requires only a nonempty output.
    lattice_point(0, 1, &vec![1; 1001], &mut [T::ZERO; 1001]).unwrap();
    rejected_kind(
        lattice::cbc_generator(2, &[T::ZERO; 1001], &mut [], &mut []),
        "weights",
        false,
    );
    rejected_kind(
        lattice::lattice_criterion(2, &vec![1; 1001], &[T::ZERO; 1001]),
        "generator",
        false,
    );
    let functions: [D<T>; 6] = [
        disc::l2_star_discrepancy_squared,
        disc::centered_discrepancy_squared,
        periodic::wrap_around_discrepancy_squared,
        periodic::mixture_discrepancy_squared,
        disc::symmetric_discrepancy_squared,
        disc::unanchored_discrepancy_squared,
    ];
    for function in functions {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, f64::MAX] {
            rejected_kind(function(&[T::from_f64(value)], 1), "points", false);
        }
        rejected_kind(function(&[T::HALF; 3], 2), "points", false);
        rejected_kind(function(&[], 0), "dim", false);
    }
}

#[test]
fn given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match() {
    rejected_grids::<f32>();
    rejected_grids::<f64>();
}

#[test]
fn given_sobol_table_when_polynomials_counted_then_999_degrees_end_at_13() {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/generated/sobol.rs"
    ))
    .unwrap();
    let degrees: Vec<u32> = text
        .lines()
        .map(str::trim)
        .filter(|s| s.starts_with('(') && s.ends_with("]),"))
        .map(|s| s[1..].split(',').next().unwrap().trim().parse().unwrap())
        .collect();
    assert_eq!(degrees.len(), 999);
    assert_eq!(degrees.iter().max(), Some(&13));
    assert!(degrees.windows(2).all(|pair| pair[0] <= pair[1]));
}

#[test]
fn given_overflowing_lanes_when_batched_then_scalar_errors_are_preserved() {
    let points = vec![0.0_f32; 256];
    let lanes = vec![points.as_slice(); 8];
    for function in [
        batch::centered_discrepancy_squared_batch::<f32>,
        batch::wrap_around_discrepancy_squared_batch,
        batch::mixture_discrepancy_squared_batch,
    ] {
        let mut out = vec![Ok(0.0); 8];
        function(&lanes, &[256; 8], &mut out).unwrap();
        assert!(
            out.iter()
                .all(|r| matches!(r, Err(Error::InvalidInput { name: "points", .. })))
        );
    }
}
