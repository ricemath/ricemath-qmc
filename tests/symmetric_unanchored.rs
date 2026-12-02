//! Exact-oracle replay, error precedence and L2 discrepancy properties for both float types.
use ricemath_qmc::discrepancy::{symmetric_discrepancy_squared, unanchored_discrepancy_squared};
use ricemath_qmc::{Error, Float, halton_point, lattice_point, sobol_point};

fn points<T: Float>(set: &str, n: u32, dim: usize) -> Vec<T> {
    let mut p = vec![T::ZERO; usize::try_from(n).unwrap() * dim];
    let generators: Vec<_> = (0..dim)
        .map(|j| 2 * u64::try_from(j).unwrap() + 1)
        .collect();
    let mut seed = 42_u32;
    for (i, row) in p.chunks_mut(dim).enumerate() {
        let index = u64::try_from(i).unwrap();
        match set {
            "halton" => halton_point(index, row).unwrap(),
            "sobol" => sobol_point(index, row).unwrap(),
            "lattice" => lattice_point(index, u64::from(n), &generators, row).unwrap(),
            "uniform" => {
                for x in row {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    *x = T::from_u64(u64::from(seed >> 16)) / T::from_f64(65_536.0);
                }
            }
            "one" => row.fill(T::ONE),
            "corners" => row.fill(if i % 2 == 0 { T::ZERO } else { T::ONE }),
            "zero" => {}
            _ => panic!("unknown set {set}"),
        }
    }
    p
}

fn replay<T: Float>(data: &str) {
    let (mut rows, mut errors) = (0, 0);
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cols: Vec<_> = line.split_whitespace().collect();
        assert_eq!(cols.len(), 6, "{line}");
        let run = match cols[0] {
            "symmetric_discrepancy_squared" => symmetric_discrepancy_squared::<T>,
            "unanchored_discrepancy_squared" => unanchored_discrepancy_squared::<T>,
            _ => panic!("unknown function"),
        };
        if let Some(case) = cols[1].strip_prefix("error_") {
            let (p, dim, name) = match case {
                "dim" => (vec![T::from_f64(f64::NAN)], 0, "dim"),
                "empty" => (vec![], 1, "points"),
                "short" => (vec![T::HALF], 2, "points"),
                "odd" => (vec![T::HALF; 3], 2, "points"),
                "nan" => (vec![T::from_f64(f64::NAN)], 1, "points"),
                "low" => (vec![T::from_f64(-0.1)], 1, "points"),
                "high" => (vec![T::from_f64(1.1)], 1, "points"),
                "infinity" => (vec![T::from_f64(f64::INFINITY)], 1, "points"),
                "negative_infinity" => (vec![T::from_f64(f64::NEG_INFINITY)], 1, "points"),
                _ => panic!("unknown error"),
            };
            assert!(
                matches!(run(&p, dim), Err(Error::InvalidInput { name: got, .. }) if got == name)
            );
            errors += 1;
            continue;
        }
        let (set, dim) = cols[1].split_once(':').unwrap();
        let dim = dim.parse().unwrap();
        let p = points::<T>(set, cols[2].parse().unwrap(), dim);
        let y = run(&p, dim).unwrap().to_f64();
        let o: f64 = cols[3].parse().unwrap();
        let k: f64 = cols[4].parse().unwrap();
        let scale: f64 = cols[5].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(k >= 16.0 && scale >= 1.0);
        assert!((y - o).abs() <= bound, "{line}: {y} vs {o}");
        assert!(y >= -bound, "{line}: {y}");
        if cols[0] == "symmetric_discrepancy_squared" {
            let reflected: Vec<_> = p.iter().map(|&x| T::ONE - x).collect();
            let z = run(&reflected, dim).unwrap().to_f64();
            assert!(
                (y - z).abs() <= 2.0 * bound,
                "reflection: {line}: {y} vs {z}"
            );
        }
        rows += 1;
    }
    assert_eq!((rows, errors), (290, 18));
}

#[test]
fn replay_f64_and_properties() {
    replay::<f64>(include_str!("data/symmetric_unanchored.tsv"));
}

#[test]
fn replay_f32_and_properties() {
    replay::<f32>(include_str!("data/symmetric_unanchored_f32.tsv"));
}

fn single_point<T: Float>() {
    for i in 0..=256_u32 {
        let x = T::from_u64(u64::from(i)) / T::from_f64(256.0);
        let y = unanchored_discrepancy_squared(&[x], 1).unwrap().to_f64();
        assert!((y - 1.0 / 12.0).abs() <= 16.0 * T::EPSILON.to_f64());
    }
}

#[test]
fn unanchored_single_point_is_one_twelfth() {
    single_point::<f64>();
    single_point::<f32>();
}
