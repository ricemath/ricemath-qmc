//! The assigned list APIs have explicit reasons for their uncertainty forms.
#![cfg(test)]

use std::path::Path;

const FUNCTIONS: &[(&str, &str)] = &[
    ("discrepancy", "centered_discrepancy_squared"),
    ("discrepancy", "l2_star_discrepancy_squared"),
    ("discrepancy", "star_discrepancy_1d"),
    ("discrepancy", "star_discrepancy_2d"),
    ("discrepancy", "symmetric_discrepancy_squared"),
    ("discrepancy", "unanchored_discrepancy_squared"),
    ("discrepancy", "weighted_centered_discrepancy_squared"),
    ("discrepancy", "weighted_l2_star_discrepancy_squared"),
    ("discrepancy_periodic", "mixture_discrepancy_squared"),
    ("discrepancy_periodic", "wrap_around_discrepancy_squared"),
    ("lattice", "cbc_generator"),
    ("lattice", "lattice_criterion"),
    ("lattice", "shifted_lattice_point"),
];

#[test]
fn given_assigned_functions_when_lists_are_read_then_no_reason_is_to_do() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !root.is_dir() {
        println!("skipped: docs/number-forms/ is absent in the crate package");
        return;
    }
    for &(module, name) in FUNCTIONS {
        let text = std::fs::read_to_string(root.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let header = lines.next().unwrap();
        let reason_column = header
            .split('\t')
            .position(|cell| cell == "reason")
            .unwrap();
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: missing function row"));
        let reason = row.split('\t').nth(reason_column).unwrap();
        assert!(
            !reason.to_ascii_lowercase().contains("to do"),
            "{module}::{name}: {reason}"
        );
        assert!(
            reason.contains("uncertain: list input, use Monte Carlo of the caller"),
            "{module}::{name}: missing uncertainty reason: {reason}"
        );
    }
}
