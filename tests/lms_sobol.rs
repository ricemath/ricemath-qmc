//! Digital shift and LMS Sobol points against `tests/data/lms_sobol.tsv` and `lms_sobol_f32.tsv`.

use ricemath_qmc::Error;
use ricemath_qmc::owen_sobol::{digital_shift_sobol_point, lms_sobol_point, lms_sobol_point_u64};
use ricemath_qmc::sobol::sobol_point_u64;

const F64_ROWS: &str = include_str!("data/lms_sobol.tsv");
const F32_ROWS: &str = include_str!("data/lms_sobol_f32.tsv");

/// One row; `j` is `None` in an error row.
struct Row<'a> {
    function: &'a str,
    n: u64,
    dim: usize,
    seed: u64,
    j: Option<usize>,
    o: &'a str,
    x: &'a str,
    error: &'a str,
}

fn rows(text: &str) -> Vec<Row<'_>> {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\tcase\tn\tdim\ta\tb\tj\to\texact\tulps\tx\terror")
    );
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 12, "{line}");
            assert_eq!(f[9], "0", "{line}");
            Row {
                function: f[0],
                n: f[2].parse().unwrap(),
                dim: f[3].parse().unwrap(),
                seed: f[4].parse().unwrap(),
                j: f[6].parse().ok(),
                o: f[7],
                x: f[10],
                error: f[11],
            }
        })
        .collect()
}

/// Check every row of a file; returns the counts of u64, float and error rows.
macro_rules! check_file {
    ($text:expr, $float:ty, $eps:expr) => {{
        let (mut integers, mut floats, mut errors) = (0, 0, 0);
        // One call per point: its rows are consecutive and share the output.
        let mut key = None;
        let mut fixed = Vec::new();
        let mut unit: Vec<$float> = Vec::new();
        let mut result = Ok(());
        for row in rows($text) {
            let next = Some((row.function, row.n, row.dim, row.seed));
            if key != next {
                key = next;
                fixed = vec![7_u64; row.dim];
                unit = vec![7.0; row.dim];
                result = match row.function {
                    "lms_sobol_point_u64" => lms_sobol_point_u64(row.n, row.seed, &mut fixed),
                    "lms_sobol_point" => lms_sobol_point(row.n, row.seed, &mut unit),
                    "digital_shift_sobol_point" => {
                        digital_shift_sobol_point(row.n, row.seed, &mut unit)
                    }
                    other => panic!("unknown function {other}"),
                };
            }
            let Some(j) = row.j else {
                let name = row.error.strip_prefix("invalid:").unwrap();
                match result.clone() {
                    Err(Error::InvalidInput { name: got, .. }) => assert_eq!(got, name),
                    other => panic!("dim={}: {other:?}", row.dim),
                }
                assert!(fixed.iter().all(|&v| v == 7));
                let untouched: $float = 7.0;
                assert!(unit.iter().all(|&v| v.to_bits() == untouched.to_bits()));
                errors += 1;
                continue;
            };
            assert!(result.is_ok(), "{:?}", result);
            let at = format!(
                "{} n={} dim={} seed={} j={j}",
                row.function, row.n, row.dim, row.seed
            );
            if row.function == "lms_sobol_point_u64" {
                assert_eq!(fixed[j], row.o.parse::<u64>().unwrap(), "{at}");
                assert_eq!(fixed[j], row.x.parse::<u64>().unwrap(), "{at}");
                integers += 1;
            } else {
                let expected: $float = row.o.parse().unwrap();
                assert_eq!(unit[j].to_bits(), expected.to_bits(), "{at}");
                assert!((0.0..1.0).contains(&unit[j]), "{at}");
                let x: f64 = row.x.parse().unwrap();
                assert!((f64::from(unit[j]) - x).abs() <= 2.0 * $eps, "{at}");
                floats += 1;
            }
        }
        (integers, floats, errors)
    }};
}

#[test]
fn f64_file_matches_bit_for_bit() {
    assert_eq!(check_file!(F64_ROWS, f64, f64::EPSILON), (3234, 6468, 9));
}

#[test]
fn f32_file_matches_bit_for_bit() {
    assert_eq!(
        check_file!(F32_ROWS, f32, f64::from(f32::EPSILON)),
        (0, 6468, 6)
    );
}

#[test]
fn error_rows_leave_every_output_type_unchanged() {
    for dim in [0_usize, 1001, 2000] {
        let mut fixed = vec![7_u64; dim];
        let mut wide = vec![7.0_f64; dim];
        let mut narrow = vec![7.0_f32; dim];
        for result in [
            lms_sobol_point_u64(3, 1, &mut fixed),
            lms_sobol_point(3, 1, &mut wide),
            digital_shift_sobol_point(3, 1, &mut narrow),
        ] {
            assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "out", .. })
            ));
        }
        assert!(fixed.iter().all(|&v| v == 7));
        assert!(wide.iter().all(|&v| v.to_bits() == 7.0_f64.to_bits()));
        assert!(narrow.iter().all(|&v| v.to_bits() == 7.0_f32.to_bits()));
    }
}

/// Count the points of each cell of a grid; true when every cell holds `per` points.
fn boxes_hold(points: &[[f64; 2]], a: u32, b: u32, per: usize) -> bool {
    let mut counts = vec![0_usize; 1 << (a + b)];
    for p in points {
        let cell_x = (p[0] * f64::from(1_u32 << a)) as usize;
        let cell_y = (p[1] * f64::from(1_u32 << b)) as usize;
        counts[cell_x * (1 << b) + cell_y] += 1;
    }
    counts.iter().all(|&c| c == per)
}

/// The least `t` for which `points` (2^m of them) are a `(t, m, 2)`-net.
fn least_t(points: &[[f64; 2]], m: u32) -> u32 {
    (0..=m)
        .find(|&t| (0..=m - t).all(|a| boxes_hold(points, a, m - t - a, 1 << t)))
        .unwrap()
}

#[test]
fn stratification_and_net_property() {
    for seed in [0_u64, 1, 987_654_321] {
        for m in 1..=10_u32 {
            let count = 1_u64 << m;
            let mut plain = Vec::new();
            let mut shifted = Vec::new();
            let mut scrambled = Vec::new();
            for n in 0..count {
                let mut x = [0_u64; 2];
                sobol_point_u64(n, &mut x).unwrap();
                plain.push(x.map(|v| v as f64 / 2.0_f64.powi(64)));
                let (mut d, mut l) = ([0.0_f64; 2], [0.0_f64; 2]);
                digital_shift_sobol_point(n, seed, &mut d).unwrap();
                lms_sobol_point(n, seed, &mut l).unwrap();
                assert!(d.iter().chain(&l).all(|y| (0.0..1.0).contains(y)));
                shifted.push(d);
                scrambled.push(l);
            }
            for set in [&shifted, &scrambled] {
                for j in 0..2 {
                    let column: Vec<[f64; 2]> = set.iter().map(|p| [p[j], 0.0]).collect();
                    assert!(boxes_hold(&column, m, 0, 1), "m={m} j={j}");
                }
            }
            let t = least_t(&plain, m);
            for set in [&shifted, &scrambled] {
                for a in 0..=m - t {
                    assert!(
                        boxes_hold(set, a, m - t - a, 1 << t),
                        "m={m} a={a} seed={seed}"
                    );
                }
            }
        }
    }
}
