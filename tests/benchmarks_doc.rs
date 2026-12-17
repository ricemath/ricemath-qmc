//! The table format of `docs/benchmarks.md` and the `simd` lines of `README.md`.
use std::fs;

const FUNCTIONS: [&str; 4] = [
    "l2_star_discrepancy_squared",
    "centered_discrepancy_squared",
    "wrap_around_discrepancy_squared",
    "mixture_discrepancy_squared",
];

fn read(path: &str) -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    fs::read_to_string(format!("{root}/{path}")).expect("file is readable")
}

#[test]
fn table_has_three_sizes_for_each_function() {
    let text = read("docs/benchmarks.md");
    let rows: Vec<Vec<&str>> = text
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| function") && !l.starts_with("| ---"))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 12);
    for name in FUNCTIONS {
        let sizes: Vec<&str> = rows.iter().filter(|r| r[0] == name).map(|r| r[1]).collect();
        assert_eq!(sizes, ["64", "1000", "100000"], "{name}");
    }
    for row in &rows {
        assert_eq!(row.len(), 5);
        for cell in &row[2..] {
            assert!(cell.parse::<f64>().is_ok_and(|v| v > 0.0), "cell {cell}");
        }
    }
    assert!(text.contains(
        "| function | elements | scalar loop | batch scalar kernel | batch avx2 kernel |"
    ));
    assert!(text.contains("cargo bench --offline --bench batch --features simd"));
}

#[test]
fn readme_shows_the_feature_and_same_bits() {
    let text = read("README.md");
    assert!(text.contains("--features simd"));
    assert!(text.contains("same bits"));
}
