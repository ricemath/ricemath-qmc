//! Digit-interlaced Sobol points against `tests/data/interlaced.tsv` and `interlaced_f32.tsv`.

use ricemath_qmc::sobol::{interlaced_sobol_point, interlaced_sobol_point_u64, sobol_point_u64};
use ricemath_qmc::{Error, unit_from_u64};

const F64_ROWS: &str = include_str!("data/interlaced.tsv");
const F32_ROWS: &str = include_str!("data/interlaced_f32.tsv");

/// One row; `j` is `None` in an error row.
struct Row<'a> {
    function: &'a str,
    n: u64,
    dim: usize,
    alpha: u32,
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
                alpha: f[4].parse().unwrap(),
                j: f[6].parse().ok(),
                o: f[7],
                x: f[10],
                error: f[11],
            }
        })
        .collect()
}

fn check_error(result: Result<(), Error>, row: &Row<'_>) {
    let name = row.error.strip_prefix("invalid:").unwrap();
    match result {
        Err(Error::InvalidInput { name: got, .. }) => assert_eq!(got, name),
        other => panic!("n={} dim={} alpha={}: {other:?}", row.n, row.dim, row.alpha),
    }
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
            let next = Some((row.function, row.n, row.dim, row.alpha));
            if key != next {
                key = next;
                fixed = vec![7_u64; row.dim];
                unit = vec![7.0; row.dim];
                result = match row.function {
                    "interlaced_sobol_point_u64" => {
                        interlaced_sobol_point_u64(row.n, row.alpha, &mut fixed)
                    }
                    "interlaced_sobol_point" => interlaced_sobol_point(row.n, row.alpha, &mut unit),
                    other => panic!("unknown function {other}"),
                };
            }
            let Some(j) = row.j else {
                check_error(result.clone(), &row);
                assert!(fixed.iter().all(|&v| v == 7));
                let untouched: $float = 7.0;
                assert!(unit.iter().all(|&v| v.to_bits() == untouched.to_bits()));
                errors += 1;
                continue;
            };
            assert!(result.is_ok(), "{:?}", result);
            let at = format!("n={} dim={} alpha={} j={j}", row.n, row.dim, row.alpha);
            if row.function == "interlaced_sobol_point_u64" {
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
    assert_eq!(check_file!(F64_ROWS, f64, f64::EPSILON), (4312, 4312, 18));
}

#[test]
fn f32_file_matches_bit_for_bit() {
    assert_eq!(
        check_file!(F32_ROWS, f32, f64::from(f32::EPSILON)),
        (0, 4312, 9)
    );
}

#[test]
fn alpha_one_is_the_sobol_point() {
    for n in [0, 1, 2, 3, 255, 256, 12345, 1 << 53, u64::MAX - 1, u64::MAX] {
        let mut plain = [0_u64; 1000];
        let mut interlaced = [0_u64; 1000];
        sobol_point_u64(n, &mut plain).unwrap();
        interlaced_sobol_point_u64(n, 1, &mut interlaced).unwrap();
        assert_eq!(plain, interlaced, "n={n}");
    }
}

#[test]
fn bit_b_of_component_i_goes_to_bit_alpha_b_plus_i() {
    for alpha in 1..=4_usize {
        for n in [1, 6, 12345, 1 << 40, u64::MAX] {
            let mut plain = [0_u64; 20];
            sobol_point_u64(n, &mut plain[..5 * alpha]).unwrap();
            let mut out = [0_u64; 5];
            interlaced_sobol_point_u64(n, u32::try_from(alpha).unwrap(), &mut out).unwrap();
            for (j, &y) in out.iter().enumerate() {
                for position in 0..64 {
                    let component = plain[j * alpha + position % alpha];
                    let bit = (component >> (63 - position / alpha)) & 1;
                    assert_eq!((y >> (63 - position)) & 1, bit, "n={n} alpha={alpha} j={j}");
                }
            }
        }
    }
}

/// Only output coordinate 0: its components, Sobol coordinates 0 and 1, form a (0, 2m, 2)-net.
/// The property is not claimed for the other output coordinates.
#[test]
fn alpha_two_stratifies_output_coordinate_zero() {
    for m in 1..=4_u32 {
        let count = 1_u64 << (2 * m);
        let mut cells: Vec<u64> = (0..count)
            .map(|n| {
                let mut out = [0_u64; 1];
                interlaced_sobol_point_u64(n, 2, &mut out).unwrap();
                out[0] >> (64 - 2 * m)
            })
            .collect();
        cells.sort_unstable();
        assert_eq!(cells, (0..count).collect::<Vec<_>>(), "m={m}");
    }
}

#[test]
fn every_coordinate_is_in_the_unit_interval() {
    for alpha in 1..=4 {
        for n in [0, 1, 1000, u64::MAX] {
            let mut fixed = [0_u64; 250];
            let mut unit = [0.0_f64; 250];
            interlaced_sobol_point_u64(n, alpha, &mut fixed).unwrap();
            interlaced_sobol_point(n, alpha, &mut unit).unwrap();
            for (&v, &y) in fixed.iter().zip(&unit) {
                assert!((0.0..1.0).contains(&y));
                assert_eq!(y.to_bits(), unit_from_u64::<f64>(v).to_bits());
            }
        }
    }
}

#[test]
fn huge_alpha_is_an_alpha_error() {
    let mut out = [0_u64; 1];
    let result = interlaced_sobol_point_u64(0, u32::MAX, &mut out);
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "alpha", .. })
    ));
}

#[test]
fn maximum_dimensions_match_fixed_point_conversion() {
    for alpha in 1..=4 {
        let dim = 1000 / usize::try_from(alpha).unwrap();
        let mut fixed = vec![0_u64; dim];
        let mut wide = vec![0.0_f64; dim];
        let mut narrow = vec![0.0_f32; dim];
        interlaced_sobol_point_u64(u64::MAX, alpha, &mut fixed).unwrap();
        interlaced_sobol_point(u64::MAX, alpha, &mut wide).unwrap();
        interlaced_sobol_point(u64::MAX, alpha, &mut narrow).unwrap();
        for ((&value, &f64_value), &f32_value) in fixed.iter().zip(&wide).zip(&narrow) {
            assert_eq!(f64_value.to_bits(), unit_from_u64::<f64>(value).to_bits());
            assert_eq!(f32_value.to_bits(), unit_from_u64::<f32>(value).to_bits());
            assert!((0.0..1.0).contains(&f64_value));
            assert!((0.0..1.0).contains(&f32_value));
        }
    }
}

#[test]
fn errors_preserve_every_output_type_and_check_alpha_first() {
    for (alpha, dim, name) in [(0, 0, "alpha"), (5, 1001, "alpha"), (u32::MAX, 1, "alpha")]
        .into_iter()
        .chain((1..=4).flat_map(|alpha| {
            [
                (alpha, 0, "out"),
                (alpha, 1000 / usize::try_from(alpha).unwrap() + 1, "out"),
            ]
        }))
    {
        let mut fixed = vec![7_u64; dim];
        let mut wide = vec![7.0_f64; dim];
        let mut narrow = vec![7.0_f32; dim];
        for result in [
            interlaced_sobol_point_u64(u64::MAX, alpha, &mut fixed),
            interlaced_sobol_point(u64::MAX, alpha, &mut wide),
            interlaced_sobol_point(u64::MAX, alpha, &mut narrow),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
        }
        assert!(fixed.iter().all(|&v| v == 7));
        assert!(wide.iter().all(|&v| v.to_bits() == 7.0_f64.to_bits()));
        assert!(narrow.iter().all(|&v| v.to_bits() == 7.0_f32.to_bits()));
    }
}
