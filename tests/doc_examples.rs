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
    let guide_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    let guides = std::fs::read_dir(guide_dir).unwrap();
    let source = include_str!("doc_examples.rs");
    for entry in guides {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let page = path
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .replace('-', "_");
        let guide = std::fs::read_to_string(&path).unwrap();
        assert!(guide.lines().count() <= 70, "guide too long: {page}");
        let mut count = 0;
        for (index, block) in guide.split("```rust\n").skip(1).enumerate() {
            let name = format!("fn {page}_block_{}(", index + 1);
            let example = source
                .lines()
                .skip_while(|line| !line.starts_with(&name))
                .skip(1)
                .take_while(|line| *line != "}")
                .map(|line| line.strip_prefix("    ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(
                block.split("```").next().unwrap_or_default().trim_end(),
                example
            );
            count += 1;
        }
        if page != "index" {
            assert!(count > 0, "guide needs a runnable example: {page}");
        }
    }
}

#[test]
fn compute_radical_inverse_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_qmc::{radical_inverse, radical_inverse_exact, van_der_corput};
    use std::io::Write;
    let n = 6_u64; // Dimensionless, zero-based index.
    let base = 2_u32; // Integer radix.
    let (num, den) = radical_inverse_exact(n, base)?;
    let x = radical_inverse::<f64>(n, base)?;
    assert_eq!(x.to_bits(), van_der_corput::<f64>(n).to_bits());
    assert!(van_der_corput::<f32>(u64::MAX) < 1.0);
    assert!(radical_inverse::<f64>(n, 1).is_err());
    let mut output = std::io::stdout().lock();
    writeln!(
        output,
        "radical inverse = {num}/{den} = {x} (dimensionless)"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn generate_halton_and_hammersley_points_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_qmc::{halton_point, halton_points, hammersley_point, leaped_halton_point};
    use std::io::Write;
    let dim = 2; // Coordinates per point, dimensionless.
    let mut points = [0.0_f64; 8]; // Four rows of two coordinates.
    halton_points(0, dim, &mut points)?;
    let mut point = [0.0_f64; 2];
    halton_point(1, &mut point)?;
    assert_eq!(points.get(2..4), Some(point.as_slice()));
    leaped_halton_point(1, 1, &mut point)?;
    assert_eq!(points.get(2..4), Some(point.as_slice()));
    hammersley_point(1, 4, &mut point)?;
    assert!(hammersley_point(4, 4, &mut point).is_err());
    halton_points::<f64>(u64::MAX, dim, &mut [])?;
    let mut output = std::io::stdout().lock();
    writeln!(
        output,
        "Halton rows = {points:?}; Hammersley = {point:?} (dimensionless)"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn generate_sobol_points_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_qmc::{sobol_point, sobol_point_u64, unit_from_u64};
    use std::io::Write;
    let n = 6_u64; // Dimensionless, natural-order index.
    let mut fixed = [0_u64; 2]; // Each integer represents coordinate * 2^64.
    let mut point = [0.0_f64; 2];
    sobol_point_u64(n, &mut fixed)?;
    sobol_point(n, &mut point)?;
    for (bits, x) in fixed.iter().zip(point.iter()) {
        assert_eq!(unit_from_u64::<f64>(*bits).to_bits(), x.to_bits());
    }
    assert!(sobol_point::<f64>(n, &mut []).is_err());
    assert!(unit_from_u64::<f32>(u64::MAX) < 1.0);
    let mut output = std::io::stdout().lock();
    writeln!(
        output,
        "Sobol fixed = {fixed:?}; coordinates = {point:?} (dimensionless)"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn generate_rank_1_lattice_points_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_qmc::{korobov_generator, lattice_point, shifted_lattice_point};
    use std::io::Write;
    let n_points = 8_u64; // Dimensionless point count and modulus.
    let a = 3_u64; // Dimensionless Korobov multiplier.
    let mut generator = [0_u64; 2];
    korobov_generator(a, n_points, &mut generator)?;
    let mut point = [0.0_f64; 2];
    let mut shifted = [0.0_f64; 2];
    lattice_point(1, n_points, &generator, &mut point)?;
    lattice_point(1 + n_points, n_points, &generator, &mut shifted)?;
    assert_eq!(point, shifted);
    shifted_lattice_point(1, n_points, &generator, &[0.5, 0.25], &mut shifted)?;
    assert!(shifted.iter().all(|x| (0.0..1.0).contains(x)));
    assert!(lattice_point(1, 0, &generator, &mut point).is_err());
    let mut output = std::io::stdout().lock();
    writeln!(
        output,
        "generator = {generator:?}; lattice = {point:?}; shifted = {shifted:?}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given README and guides, when following each inline link, then its local target exists.
    // Canonical root: on Windows canonicalize() adds the \\?\ prefix, so compare canonical forms.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    let root = root.as_path();
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path()),
    );
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            assert!(
                !target.contains("://"),
                "external link in {}",
                page.display()
            );
            let file = target.split('#').next().unwrap();
            let resolved = page.parent().unwrap().join(file).canonicalize();
            assert!(
                resolved.as_ref().is_ok_and(|path| path.starts_with(root)),
                "unresolved repository link in {}: {target}",
                page.display()
            );
        }
    }
}

#[test]
fn guide_index_covers_readme_task_groups_and_questions() {
    // Given README task groups, when opening the guide index, then each has a page and question map.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let groups = readme.split("## What you can calculate\n").nth(1).unwrap();
    let groups = groups.split("\n## ").next().unwrap();
    let questions = index.split("## Which function do I need?").nth(1).unwrap();
    for line in groups.lines().filter(|line| line.starts_with("- [")) {
        let link = line.split("](docs/guide/").nth(1).unwrap();
        let target = link.split(')').next().unwrap();
        assert!(root.join("docs/guide").join(target).is_file());
        assert!(
            index.contains(&format!("]({target})")),
            "unlisted group: {target}"
        );
        assert!(
            questions.contains(&format!("]({target})")),
            "unmapped group: {target}"
        );
    }
}

#[test]
fn scramble_quasi_monte_carlo_points_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_qmc::{
        dimension_seed, owen_scramble_u64, owen_sobol_point, owen_van_der_corput,
        scrambled_halton_point, scrambled_radical_inverse, unit_from_u64,
    };
    use std::io::Write;
    let n = 6_u64; // Dimensionless sequence index.
    let seed = 77_u64; // Reuse this key across the sequence.
    let mut halton = [0.0_f64; 2];
    let mut sobol = [0.0_f64; 2];
    scrambled_halton_point(n, seed, &mut halton)?;
    owen_sobol_point(n, seed, &mut sobol)?;
    let first = scrambled_radical_inverse::<f64>(n, 2, dimension_seed(seed, 0))?;
    assert_eq!(halton[0].to_bits(), first.to_bits());
    let fixed = owen_scramble_u64(n.reverse_bits(), seed);
    let x = unit_from_u64::<f64>(fixed);
    assert_eq!(x.to_bits(), owen_van_der_corput::<f64>(n, seed).to_bits());
    assert!(halton.iter().all(|x| (0.0..1.0).contains(x)));
    assert!(sobol.iter().all(|x| (0.0..1.0).contains(x)));
    assert!(scrambled_radical_inverse::<f64>(n, 4, seed).is_err());
    let mut output = std::io::stdout().lock();
    writeln!(
        output,
        "scrambled Halton = {halton:?}; Owen Sobol = {sobol:?}; Owen VDC = {x}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn compute_point_set_discrepancy_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_qmc::{
        centered_discrepancy_squared, halton_points, l2_star_discrepancy_squared,
        mixture_discrepancy_squared, wrap_around_discrepancy_squared,
    };
    use std::io::Write;
    let dim = 2; // Coordinates per point, not the number of points.
    let mut points = [0.0_f64; 16]; // Eight contiguous rows.
    halton_points(0, dim, &mut points)?;
    let l2_star = l2_star_discrepancy_squared(&points, dim)?;
    let centered = centered_discrepancy_squared(&points, dim)?;
    let wrap_around = wrap_around_discrepancy_squared(&points, dim)?;
    let mixture = mixture_discrepancy_squared(&points, dim)?;
    assert!(
        [l2_star, centered, wrap_around, mixture]
            .iter()
            .all(|x| x.is_finite())
    );
    assert!(l2_star_discrepancy_squared(&points, 0).is_err());
    assert!(centered_discrepancy_squared(&points[..3], dim).is_err());
    assert!(wrap_around_discrepancy_squared(&[f64::NAN], 1).is_err());
    assert!(mixture_discrepancy_squared(&[0.0_f64, 1.0], 1)?.is_finite());
    let mut output = std::io::stdout().lock();
    writeln!(
        output,
        "squared discrepancies: L2-star={l2_star}, centered={centered}, wrap-around={wrap_around}, mixture={mixture}"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}
