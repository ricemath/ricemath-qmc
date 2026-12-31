//! Exact inputs preserve the plain discrepancy and lattice results.

use ricemath_qmc::{Error, centered_discrepancy_squared_ratio, l2_star_discrepancy_squared_ratio};

#[test]
fn given_integer_widths_when_converted_then_plain_bits_are_preserved() {
    let expected = ricemath_qmc::centered_discrepancy_squared(&[0.0_f64, 1.0], 1);
    assert_eq!(
        centered_discrepancy_squared_ratio(&[0_i32, 1], 1, &mut [0.0; 2]),
        expected
    );
    assert_eq!(
        centered_discrepancy_squared_ratio(&[0_u32, 1], 1, &mut [0.0; 2]),
        expected
    );
    assert_eq!(
        centered_discrepancy_squared_ratio(&[0_i64, 1], 1, &mut [0.0; 2]),
        expected
    );
    assert_eq!(
        centered_discrepancy_squared_ratio(&[0_u64, 1], 1, &mut [0.0; 2]),
        expected
    );
}

#[test]
fn given_invalid_exact_inputs_when_converted_then_the_argument_is_named() {
    for result in [
        l2_star_discrepancy_squared_ratio(&[(1, 0)], 1, &mut [0.0]),
        l2_star_discrepancy_squared_ratio(&[9_007_199_254_740_993_i64], 1, &mut [0.0]),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "points", .. })
        ));
    }
    let result = l2_star_discrepancy_squared_ratio(&[(1, 2)], 1, &mut []);
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

#[test]
fn given_exact_ratios_when_discrepancies_run_then_plain_bits_are_preserved() {
    let points = [(1, 3), (2, 3)];
    let plain = [1.0_f64 / 3.0, 2.0 / 3.0];
    let mut work = [0.0; 4];
    for (ratio, plain) in [
        (
            l2_star_discrepancy_squared_ratio(&points, 1, &mut work),
            ricemath_qmc::l2_star_discrepancy_squared(&plain, 1),
        ),
        (
            centered_discrepancy_squared_ratio(&points, 1, &mut work),
            ricemath_qmc::centered_discrepancy_squared(&plain, 1),
        ),
        (
            ricemath_qmc::mixture_discrepancy_squared_ratio(&points, 1, &mut work),
            ricemath_qmc::mixture_discrepancy_squared(&plain, 1),
        ),
        (
            ricemath_qmc::wrap_around_discrepancy_squared_ratio(&points, 1, &mut work),
            ricemath_qmc::wrap_around_discrepancy_squared(&plain, 1),
        ),
        (
            ricemath_qmc::symmetric_discrepancy_squared_ratio(&points, 1, &mut work),
            ricemath_qmc::discrepancy::symmetric_discrepancy_squared(&plain, 1),
        ),
        (
            ricemath_qmc::unanchored_discrepancy_squared_ratio(&points, 1, &mut work),
            ricemath_qmc::discrepancy::unanchored_discrepancy_squared(&plain, 1),
        ),
        (
            ricemath_qmc::weighted_l2_star_discrepancy_squared_ratio(
                &points,
                1,
                &[(2, 3)],
                &mut work,
            ),
            ricemath_qmc::discrepancy::weighted_l2_star_discrepancy_squared(
                &plain,
                1,
                &[2.0 / 3.0],
            ),
        ),
        (
            ricemath_qmc::weighted_centered_discrepancy_squared_ratio(
                &points,
                1,
                &[(2, 3)],
                &mut work,
            ),
            ricemath_qmc::discrepancy::weighted_centered_discrepancy_squared(
                &plain,
                1,
                &[2.0 / 3.0],
            ),
        ),
        (
            ricemath_qmc::lattice_criterion_ratio(4, &[1, 3], &points, &mut work),
            ricemath_qmc::lattice::lattice_criterion(4, &[1, 3], &plain),
        ),
    ] {
        assert_eq!(ratio.unwrap().to_bits(), plain.unwrap().to_bits());
    }
}

#[test]
fn given_assigned_modules_when_lists_are_read_then_every_form_is_accounted_for() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !root.is_dir() {
        println!("skipped: docs/number-forms/ is absent in the crate package");
        return;
    }
    for module in [
        "discrepancy",
        "discrepancy_periodic",
        "halton",
        "hash",
        "lattice",
        "owen",
        "owen_sobol",
        "permuted",
        "radical",
        "sobol",
    ] {
        let text = std::fs::read_to_string(root.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        assert_eq!(lines.next().unwrap().split('\t').count(), 9);
        let rows: Vec<_> = lines.filter(|line| !line.starts_with('#')).collect();
        assert!(!rows.is_empty(), "{module}");
        for row in rows {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {row}");
            assert!(!cells.contains(&"?"), "{module}: {row}");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: {row}");
            }
            if cells[4] != "-" {
                assert!(!cells[7].is_empty(), "{module}: {row}");
            }
        }
    }
}
