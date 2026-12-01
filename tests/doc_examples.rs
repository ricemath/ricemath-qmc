//! Executable README examples and public function index coverage.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_qmc::Error> {
    use ricemath_qmc::{Error, centered_discrepancy_squared, halton_points};
    let dim = 2;
    let mut points = [0.0_f64; 16];
    halton_points(0, dim, &mut points)?;
    assert!(points.iter().all(|x| (0.0..1.0).contains(x)));
    let squared = centered_discrepancy_squared(&points, dim)?;
    assert!(squared.is_finite());
    assert!(squared >= 0.0);
    assert_eq!(points.len() / dim, 8);
    Ok::<(), Error>(())
}

#[test]
fn readme_function_index_covers_root_exports() {
    // Given root re-exports, when reading the index, then every function has a row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    for statement in root.split(';') {
        let Some((_, export)) = statement.rsplit_once("\npub use ") else {
            continue;
        };
        let Some((_, names)) = export.rsplit_once("::") else {
            continue;
        };
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                assert!(
                    readme.contains(&format!("| `{name}` |")),
                    "missing public function in README index: {name}"
                );
            }
        }
    }
}
