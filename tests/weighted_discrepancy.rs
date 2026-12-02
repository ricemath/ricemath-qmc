//! Replay represented-input exact references and product-weight properties for both types.
use ricemath_qmc::discrepancy::{
    centered_discrepancy_squared, l2_star_discrepancy_squared,
    weighted_centered_discrepancy_squared, weighted_l2_star_discrepancy_squared,
};
use ricemath_qmc::{Error, Float, halton_point, sobol_point};

fn points<T: Float>(set: &str, n: usize, dim: usize) -> Vec<T> {
    let mut p = vec![T::ZERO; n * dim];
    let mut seed = 42_u32;
    for (i, row) in p.chunks_mut(dim).enumerate() {
        match set {
            "halton" => halton_point(u64::try_from(i).unwrap(), row).unwrap(),
            "sobol" => sobol_point(u64::try_from(i).unwrap(), row).unwrap(),
            "uniform" => {
                for x in row {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    *x = T::from_u64(u64::from(seed >> 16)) / T::from_f64(65_536.0);
                }
            }
            "corners" => row.fill(if i % 2 == 0 { T::ZERO } else { T::ONE }),
            _ => panic!("unknown set"),
        }
    }
    p
}

fn weights<T: Float>(name: &str, dim: usize) -> Vec<T> {
    (1..=dim)
        .map(|j| {
            T::from_f64(match name {
                "one" => 1.0,
                "zero" => 0.0,
                "large" => 16.0,
                "decay" => 1.0 / f64::from(u32::try_from(j * j).unwrap()),
                _ => panic!("unknown weights"),
            })
        })
        .collect()
}

fn replay<T: Float>(data: &str) {
    let (mut rows, mut errors) = (0, 0);
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let c: Vec<_> = line.split_whitespace().collect();
        let run = match c[0] {
            "weighted_l2_star_discrepancy_squared" => weighted_l2_star_discrepancy_squared::<T>,
            "weighted_centered_discrepancy_squared" => weighted_centered_discrepancy_squared::<T>,
            _ => panic!("unknown function"),
        };
        if c[1].starts_with("error_") {
            let p = vec![T::from_f64(c[2].parse().unwrap()); c[5].parse().unwrap()];
            let w = vec![T::from_f64(c[4].parse().unwrap()); c[6].parse().unwrap()];
            let dim = c[3].parse().unwrap();
            match run(&p, dim, &w).unwrap_err() {
                Error::LengthMismatch {
                    name,
                    expected,
                    got,
                } => {
                    assert_eq!((name, expected, got), (c[7], dim, w.len()));
                    assert_eq!(c[8], "length");
                }
                Error::InvalidInput { name, .. } => assert_eq!((name, c[8]), (c[7], "invalid")),
                _ => panic!("unexpected error"),
            }
            errors += 1;
            continue;
        }
        let dim = c[3].parse().unwrap();
        let p = points::<T>(c[1], c[2].parse().unwrap(), dim);
        let w = weights::<T>(c[4], dim);
        let y = run(&p, dim, &w).unwrap().to_f64();
        let o: f64 = c[5].parse().unwrap();
        let x: f64 = c[6].parse().unwrap();
        let k: f64 = c[7].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * c[8].parse::<f64>().unwrap();
        assert!(k >= 16.0 && (y - o).abs() <= bound, "{line}: {y}");
        assert!((y - x).abs() <= bound + (x - o).abs() && y >= -bound);
        let mut increased = w.clone();
        let first = increased.first_mut().unwrap();
        *first = *first + T::ONE;
        assert!(run(&p, dim, &increased).unwrap().to_f64() >= y - 4.0 * bound);
        if c[4] == "one" && c[0] == "weighted_centered_discrepancy_squared" {
            assert!(
                (y - centered_discrepancy_squared(&p, dim).unwrap().to_f64()).abs() <= 4.0 * bound
            );
        }
        rows += 1;
    }
    assert_eq!((rows, errors), (528, 20));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/weighted_discrepancy.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/weighted_discrepancy_f32.tsv"));
}

fn projection<T: Float>() {
    let p = points::<T>("uniform", 7, 3);
    let first: Vec<_> = p.chunks(3).map(|r| *r.first().unwrap()).collect();
    for g in [0.0, 0.25, 1.0, 16.0] {
        let w = [T::from_f64(g), T::ZERO, T::ZERO];
        for centered in [false, true] {
            let (y, d) = if centered {
                (
                    weighted_centered_discrepancy_squared(&p, 3, &w),
                    centered_discrepancy_squared(&first, 1),
                )
            } else {
                (
                    weighted_l2_star_discrepancy_squared(&p, 3, &w),
                    l2_star_discrepancy_squared(&first, 1),
                )
            };
            assert!(
                (y.unwrap().to_f64() - g * d.unwrap().to_f64()).abs()
                    <= 256.0 * T::EPSILON.to_f64()
            );
        }
    }
}
#[test]
fn single_coordinate_projection() {
    projection::<f64>();
    projection::<f32>();
}
