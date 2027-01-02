//! Executable README and guide examples, with public function index coverage.

#[path = "generated_forms/mod.rs"]
mod generated_forms;

// BEGIN GENERATED EXAMPLES
fn example_quick_start_result() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, centered_discrepancy_squared, halton_points};
        let dim = 2;
        let mut points = [0.0_f64; 16];
        halton_points(0, dim, &mut points)?;
        assert!(points.iter().all(|x| (0.0..1.0).contains(x)));
        let squared = centered_discrepancy_squared(&points, dim)?;
        assert!(squared.is_finite());
        assert!(squared >= 0.0);
        let count = points.len() / dim;
        assert_eq!(count, 8);
        println!("{count} points, squared discrepancy {squared:.6}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_quick_start_error() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, radical_inverse};
        match radical_inverse::<f64>(5, 1) {
            Ok(x) => println!("value {x}"),
            Err(error) => println!("error: {error}"),
        }
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_radical_inverse() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, radical_inverse};
        let x = radical_inverse::<f64>(5, 3)?;
        println!("{x}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_radical_inverse_exact() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, radical_inverse_exact};
        let (num, den) = radical_inverse_exact(5, 3)?;
        println!("{num}/{den}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_van_der_corput() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, van_der_corput};
        let x: f64 = van_der_corput(5);
        println!("{x}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_unit_from_u64() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, unit_from_u64};
        let x: f64 = unit_from_u64(1 << 63);
        println!("{x}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_nth_prime() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, nth_prime};
        let prime = nth_prime(9)?;
        println!("{prime}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_halton_point() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, halton_point};
        let mut point = [0.0_f64; 3];
        halton_point(5, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_halton_points() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, halton_points};
        let mut points = [0.0_f64; 6];
        halton_points(0, 2, &mut points)?;
        println!("{points:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_hammersley_point() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, hammersley_point};
        let mut point = [0.0_f64; 2];
        hammersley_point(3, 8, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_leaped_halton_point() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, leaped_halton_point};
        let mut point = [0.0_f64; 2];
        leaped_halton_point(3, 5, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_sobol_point_u64() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, sobol_point_u64};
        let mut point = [0_u64; 2];
        sobol_point_u64(3, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_sobol_point() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, sobol_point};
        let mut point = [0.0_f64; 2];
        sobol_point(3, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_soboltable_new() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, sobol_point_with, sobol_table::SobolTable};
        let table = SobolTable::<4>::new(3)?;
        let mut point = [0.0_f64; 3];
        sobol_point_with(&table, 3, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_sobol_point_u64_with() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    #[rustfmt::skip]
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{
            Error, sobol_point_u64_with, sobol_table::SobolTable,
        };
        let table = SobolTable::<4>::new(3)?;
        let mut point = [0_u64; 3];
        sobol_point_u64_with(&table, 3, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_sobol_point_with() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, sobol_point_with, sobol_table::SobolTable};
        let table = SobolTable::<4>::new(3)?;
        let mut point = [0.0_f64; 2];
        sobol_point_with(&table, 5, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_sobol_points_with() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, sobol_points_with, sobol_table::SobolTable};
        let table = SobolTable::<2>::new(2)?;
        let mut points = [0.0_f64; 8];
        sobol_points_with(&table, 0, 4, &mut points)?;
        println!("{points:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_lattice_point() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, lattice_point};
        let mut point = [0.0_f64; 2];
        lattice_point(3, 8, &[1, 3], &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_korobov_generator() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, korobov_generator};
        let mut generator = [0_u64; 4];
        korobov_generator(3, 17, &mut generator)?;
        println!("{generator:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_shifted_lattice_point() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, shifted_lattice_point};
        let mut point = [0.0_f64; 2];
        shifted_lattice_point(3, 8, &[1, 3], &[0.25, 0.5], &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_mix64() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, mix64};
        let mixed = mix64(1);
        println!("{mixed}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_dimension_seed() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, dimension_seed};
        let seed = dimension_seed(42, 2);
        println!("{seed}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_scrambled_radical_inverse() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, scrambled_radical_inverse};
        let x = scrambled_radical_inverse::<f64>(5, 3, 42)?;
        println!("{x}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_scrambled_halton_point() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, scrambled_halton_point};
        let mut point = [0.0_f64; 3];
        scrambled_halton_point(5, 42, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_owen_scramble_u64() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, owen_scramble_u64};
        let scrambled = owen_scramble_u64(1 << 63, 42);
        println!("{scrambled}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_owen_van_der_corput() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, owen_van_der_corput};
        let x: f64 = owen_van_der_corput(5, 42);
        println!("{x}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_owen_sobol_point() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, owen_sobol_point};
        let mut point = [0.0_f64; 3];
        owen_sobol_point(5, 42, &mut point)?;
        println!("{point:?}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_l2_star_discrepancy_squared() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    #[rustfmt::skip]
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, l2_star_discrepancy_squared};
        let points = [
            0.125_f64, 0.125, 0.625, 0.375, 0.375, 0.875, 0.875, 0.625,
        ];
        let squared = l2_star_discrepancy_squared(&points, 2)?;
        println!("{squared:.6}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_centered_discrepancy_squared() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    #[rustfmt::skip]
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, centered_discrepancy_squared};
        let points = [
            0.125_f64, 0.125, 0.625, 0.375, 0.375, 0.875, 0.875, 0.625,
        ];
        let squared = centered_discrepancy_squared(&points, 2)?;
        println!("{squared:.6}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_wrap_around_discrepancy_squared() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    #[rustfmt::skip]
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, wrap_around_discrepancy_squared};
        let points = [
            0.125_f64, 0.125, 0.625, 0.375, 0.375, 0.875, 0.875, 0.625,
        ];
        let squared = wrap_around_discrepancy_squared(&points, 2)?;
        println!("{squared:.6}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

fn example_mixture_discrepancy_squared() -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            writeln!(out, $($arg)*).unwrap();
        }};
    }
    #[rustfmt::skip]
    let mut run = || -> Result<(), ricemath_qmc::Error> {
        // README example begins
        use ricemath_qmc::{Error, mixture_discrepancy_squared};
        let points = [
            0.125_f64, 0.125, 0.625, 0.375, 0.375, 0.875, 0.875, 0.625,
        ];
        let squared = mixture_discrepancy_squared(&points, 2)?;
        println!("{squared:.6}");
        Ok::<(), Error>(())
        // README example ends
    };
    run().unwrap();
    out
}

type Example = (&'static str, fn() -> String);
const EXAMPLES: &[Example] = &[
    ("quick_start_result", example_quick_start_result),
    ("quick_start_error", example_quick_start_error),
    ("radical_inverse", example_radical_inverse),
    ("radical_inverse_exact", example_radical_inverse_exact),
    ("van_der_corput", example_van_der_corput),
    ("unit_from_u64", example_unit_from_u64),
    ("nth_prime", example_nth_prime),
    ("halton_point", example_halton_point),
    ("halton_points", example_halton_points),
    ("hammersley_point", example_hammersley_point),
    ("leaped_halton_point", example_leaped_halton_point),
    ("sobol_point_u64", example_sobol_point_u64),
    ("sobol_point", example_sobol_point),
    ("soboltable_new", example_soboltable_new),
    ("sobol_point_u64_with", example_sobol_point_u64_with),
    ("sobol_point_with", example_sobol_point_with),
    ("sobol_points_with", example_sobol_points_with),
    ("lattice_point", example_lattice_point),
    ("korobov_generator", example_korobov_generator),
    ("shifted_lattice_point", example_shifted_lattice_point),
    ("mix64", example_mix64),
    ("dimension_seed", example_dimension_seed),
    (
        "scrambled_radical_inverse",
        example_scrambled_radical_inverse,
    ),
    ("scrambled_halton_point", example_scrambled_halton_point),
    ("owen_scramble_u64", example_owen_scramble_u64),
    ("owen_van_der_corput", example_owen_van_der_corput),
    ("owen_sobol_point", example_owen_sobol_point),
    (
        "l2_star_discrepancy_squared",
        example_l2_star_discrepancy_squared,
    ),
    (
        "centered_discrepancy_squared",
        example_centered_discrepancy_squared,
    ),
    (
        "wrap_around_discrepancy_squared",
        example_wrap_around_discrepancy_squared,
    ),
    (
        "mixture_discrepancy_squared",
        example_mixture_discrepancy_squared,
    ),
];
// END GENERATED EXAMPLES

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
            // Generated forms inherit the plain function's documentation.
            if name.starts_with(|c: char| c.is_ascii_lowercase())
                && !generated_forms::names().contains(name)
            {
                assert!(
                    readme.contains(&format!("- [`{name}`](#{name}):")),
                    "missing public function in README index: {name}"
                );
            }
        }
    }
}

/// The body of the README example `name`: the lines of its test between the two marker comments.
fn tested_body(name: &str) -> String {
    let source = include_str!("doc_examples.rs");
    let start = format!("fn example_{name}() -> String {{");
    source
        .lines()
        .skip_while(|line| *line != start)
        .skip_while(|line| !line.contains("// README example begins"))
        .skip(1)
        .take_while(|line| !line.contains("// README example ends"))
        .map(|line| line.strip_prefix("        ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn readme_examples_run_and_print_the_text_below_them() {
    use core::fmt::Write as _;
    // Given each README Rust example, when its tested copy runs, then the copy has the same
    // text and prints the text block that follows the example.
    let readme = include_str!("../README.md");
    let pairs: Vec<(&str, &str)> = readme
        .split("```rust\n")
        .skip(1)
        .map(|block| {
            let (code, rest) = block.split_once("\n```\n").unwrap();
            let shown = rest
                .strip_prefix("\n```text\n")
                .expect("a text block follows");
            (code, shown.split("```").next().unwrap_or_default())
        })
        .collect();
    assert_eq!(
        pairs.len(),
        EXAMPLES.len(),
        "one tested copy for each README example"
    );
    let mut wrong = String::new();
    for ((code, shown), (name, run)) in pairs.iter().zip(EXAMPLES) {
        assert_eq!(
            *code,
            tested_body(name),
            "README example {name} differs from its test"
        );
        let printed = run();
        if printed != *shown {
            let _ = writeln!(wrong, "<<{name}>>{printed}<<end>>");
        }
    }
    assert!(
        wrong.is_empty(),
        "printed text differs from the README:\n{wrong}"
    );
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

/// The README links to repository files with this absolute address.
const REPOSITORY_BLOB: &str = "https://github.com/ricemath/ricemath-qmc/blob/main/";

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
            let is_readme = page.file_name().is_some_and(|name| name == "README.md");
            let (target, base) = match target.strip_prefix(REPOSITORY_BLOB) {
                Some(local) if is_readme => (local, root),
                _ if is_readme && (target.starts_with("https://") || target.starts_with('#')) => {
                    continue;
                }
                _ => (target, page.parent().unwrap()),
            };
            assert!(
                !target.contains("://"),
                "external link in {}",
                page.display()
            );
            let file = target.split('#').next().unwrap();
            let resolved = base.join(file).canonicalize();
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
        let link = line.split("/blob/main/docs/guide/").nth(1).unwrap();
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
