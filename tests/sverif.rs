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
    assert!((c - wc).abs() < 1e-12, "{c} {wc}");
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
        0 | 9 | 38 => { let value = match id { 0 => radical_inverse::<T>(n, base), 9 => q::scrambled_radical_inverse::<T>(n, base, seed), _ => q::permuted::permuted_radical_inverse::<T>(n, base, seed), } .unwrap(); let mut args = vec![n, numeric(base)]; if id != 0 { args.push(seed); } (args, bits(&[value])) };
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
        8 | 10..=12 | 18 | 39 | 40 | 42 | 44 => { let args = match id { 8 => { halton_point(n, &mut out).unwrap(); vec![n, numeric(dim)] } 18 => { q::sobol_point(n, &mut out).unwrap(); vec![n, numeric(dim)] } 10 => { q::scrambled_halton_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } 11 => { q::leaped_halton_point(n / 7, 7, &mut out).unwrap(); vec![n / 7, 7, numeric(dim)] } 12 => { q::owen_sobol_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } 39 => { q::permuted::permuted_halton_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } 40 => { q::owen_sobol::digital_shift_sobol_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } 42 => { q::owen_sobol::lms_sobol_point(n, seed, &mut out).unwrap(); vec![n, seed, numeric(dim)] } _ => { q::sobol::interlaced_sobol_point(n, 2, &mut out).unwrap(); vec![n, numeric(2), numeric(dim)] } }; (args, bits(&out)) };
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
    let table =
        ricemath_qmc::sobol_table::SobolTable::<64>::new(usize::try_from(s.dim).unwrap()).unwrap();
    native_routes! { id;
        19 | 20 | 41 | 43 => { let args = match id { 19 => { q::sobol_point_u64(n, &mut integers).unwrap(); vec![n, numeric(dim)] } 20 => { q::sobol::sobol_point_u64_with(&table, n, &mut integers).unwrap(); vec![numeric(dim), n, numeric(dim)] } 41 => { q::owen_sobol::lms_sobol_point_u64(n, seed, &mut integers).unwrap(); vec![n, seed, numeric(dim)] } _ => { q::sobol::interlaced_sobol_point_u64(n, 2, &mut integers).unwrap(); vec![n, numeric(2), numeric(dim)] } }; (args, integers) };
        21 | 22 => { let mut args = vec![numeric(dim), n.saturating_sub(1), numeric(dim)]; if id == 21 { q::sobol::sobol_point_with(&table, n.saturating_sub(1), &mut out).unwrap(); } else { out.resize(len * 2, T::ZERO); q::sobol::sobol_points_with(&table, n.saturating_sub(1), 2, &mut out).unwrap(); args.push(numeric(dim * 2)); args[2] = numeric(2); } (args, bits(&out)) };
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
