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
    assert!((plain - weighted).abs() > 1e-6, "{} {}", plain, weighted);
    let c = centered_discrepancy_squared(&points, 2).unwrap();
    let wc = weighted_centered_discrepancy_squared(&points, 2, &[1.0, 1.0]).unwrap();
    assert!((c - wc).abs() < 1e-12, "{} {}", c, wc);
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
