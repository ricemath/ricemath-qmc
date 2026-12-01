//! Executable README and guide examples, with public function index coverage.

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

#[test]
fn readme_rust_blocks_match_executable_tests() {
    // Given README Rust blocks, when compared with tests, then their bodies match.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let example = source
        .lines()
        .skip_while(|line| !line.starts_with("fn readme_quick_start_block_1("))
        .skip(1)
        .take_while(|line| *line != "}")
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default().trim_end();
        assert_eq!(body, example);
        assert_eq!(body.lines().count(), 10);
        count += 1;
    }
    assert_eq!(count, 1);
}

#[test]
fn guide_rust_blocks_match_executable_tests() {
    // Given each guide, when its Rust blocks are read, then each matches a runnable test.
    let guides = [
        ("compute_radical_inverse", include_str!("../docs/guide/compute-radical-inverse.md")),
        ("generate_halton_and_hammersley_points", include_str!("../docs/guide/generate-halton-and-hammersley-points.md")),
        ("generate_sobol_points", include_str!("../docs/guide/generate-sobol-points.md")),
        ("generate_rank_1_lattice_points", include_str!("../docs/guide/generate-rank-1-lattice-points.md")),
    ];
    let source = include_str!("doc_examples.rs");
    for (page, guide) in guides {
        assert!(guide.lines().count() <= 70, "guide too long: {page}");
        let mut count = 0;
        for (index, block) in guide.split("```rust\n").skip(1).enumerate() {
            let name = format!("fn {page}_block_{}(", index + 1);
            let example = source.lines()
                .skip_while(|line| !line.starts_with(&name))
                .skip(1)
                .take_while(|line| *line != "}")
                .map(|line| line.strip_prefix("    ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(block.split("```").next().unwrap_or_default().trim_end(), example);
            count += 1;
        }
        assert!(count > 0, "guide needs a runnable example: {page}");
    }
}
