//! Checks the worked examples on the user page.

use std::path::Path;
use std::process::Command;

#[test]
fn worked_example_blocks_match_results() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page_path = root.join("docs/pages/examples.md");
    if !page_path.is_file() {
        eprintln!("docs/pages is not included in this unpacked crate");
        return;
    }
    let page = std::fs::read_to_string(page_path).unwrap();
    let examples: Vec<_> = page.split("\n## ").skip(1).collect();
    assert!(examples.len() >= 3);
    let rust_results = ["7/9", "[0.375, 0.125]", "0.024197048611"];
    let rust_calls = [
        "radical_inverse_exact(5, 3)",
        "lattice_point(3, 8, &[1, 3], &mut point)",
        "centered_discrepancy_squared(&points, 2)",
    ];
    for ((example, expected), rust_call) in examples.iter().zip(rust_results).zip(rust_calls) {
        let mut blocks = Vec::new();
        let mut current: Option<(String, Vec<&str>)> = None;
        for line in example.lines() {
            if let Some(kind) = line.strip_prefix("```") {
                if let Some((kind, lines)) = current.take() {
                    blocks.push((kind, lines.join("\n")));
                } else {
                    current = Some((kind.to_owned(), Vec::new()));
                }
            } else if let Some((_, lines)) = current.as_mut() {
                lines.push(line);
            }
        }
        assert_eq!(
            blocks.len(),
            3,
            "each example needs Rust, Python, and result blocks"
        );
        assert_eq!(blocks[0].0, "rust");
        assert!(blocks[0].1.contains(rust_call), "Rust example call changed");
        assert_eq!(blocks[1].0, "python");
        assert_eq!(blocks[2].0, "text");
        assert_eq!(blocks[2].1.trim(), expected, "printed result text differs");
        let python = Command::new("python3").args(["-c", &blocks[1].1]).output();
        let Ok(python) = python else {
            eprintln!("python3 is unavailable; Python example execution skipped");
            return;
        };
        assert!(
            python.status.success(),
            "Python example failed: {}",
            String::from_utf8_lossy(&python.stderr)
        );
        assert_eq!(String::from_utf8(python.stdout).unwrap().trim(), expected);
    }
    let first = ricemath_qmc::radical_inverse_exact(5, 3).unwrap();
    assert_eq!(format!("{}/{}", first.0, first.1), rust_results[0]);
    let mut lattice = [0.0_f64; 2];
    ricemath_qmc::lattice_point(3, 8, &[1, 3], &mut lattice).unwrap();
    assert_eq!(format!("{lattice:?}"), rust_results[1]);
    let mut points = [0.0_f64; 16];
    ricemath_qmc::halton_points(0, 2, &mut points).unwrap();
    let score = ricemath_qmc::centered_discrepancy_squared(&points, 2).unwrap();
    assert_eq!(format!("{score:.12}"), rust_results[2]);
}
