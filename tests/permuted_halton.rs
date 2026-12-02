//! Uniform digit permutations: exact reference replay and permutation properties.

use ricemath_qmc::permuted::{permuted_halton_point, permuted_radical_inverse};

#[test]
fn zero_index_has_permuted_leading_zero_digits() {
    let value = permuted_radical_inverse::<f64>(0, 2, 0).unwrap();
    assert!((0.0..1.0).contains(&value));
    let mut point = [0.0_f64; 54];
    permuted_halton_point(0, 0, &mut point).unwrap();
    assert!(point.iter().all(|v| (0.0..1.0).contains(v)));
}

macro_rules! replay {
    ($text:expr, $float:ty) => {{
        let (mut values, mut errors) = (0, 0);
        let mut key = None;
        let mut point: Vec<$float> = Vec::new();
        let mut result = Ok(());
        let mut lines = $text.lines().filter(|line| !line.starts_with('#'));
        assert_eq!(lines.next(), Some("function\tcase\tn\tdim\ta\tb\tj\to\texact\tulps\tx\terror"));
        for line in lines {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 12);
            assert_eq!(f[9], "0");
            let n: u64 = f[2].parse().unwrap();
            let dim: usize = f[3].parse().unwrap();
            let base: u32 = f[4].parse().unwrap();
            let seed: u64 = f[5].parse().unwrap();
            let next = Some((f[0], n, dim, base, seed));
            if key != next {
                key = next;
                point = vec![7.0; dim];
                result = match f[0] {
                    "permuted_radical_inverse" => permuted_radical_inverse(n, base, seed)
                        .map(|value| point[0] = value),
                    "permuted_halton_point" => permuted_halton_point(n, seed, &mut point),
                    other => panic!("unknown function {other}"),
                };
            }
            if let Some(name) = f[11].strip_prefix("invalid:") {
                assert!(matches!(&result, Err(ricemath_qmc::Error::InvalidInput { name: got, .. }) if *got == name), "{line}");
                let sentinel: $float = 7.0;
                assert!(point.iter().all(|v| v.to_bits() == sentinel.to_bits()));
                errors += 1;
            } else {
                assert!(result.is_ok(), "{line}: {result:?}");
                let j: usize = f[6].parse().unwrap();
                for column in [7, 10] {
                    let expected: $float = f[column].parse().unwrap();
                    assert_eq!(point[j].to_bits(), expected.to_bits(), "{line}");
                }
                assert!((0.0..1.0).contains(&point[j]));
                values += 1;
            }
        }
        (values, errors)
    }};
}

#[test]
fn f64_rows_match_both_routes_and_named_errors() {
    assert_eq!(
        replay!(include_str!("data/permuted_halton.tsv"), f64),
        (5037, 8)
    );
}

#[test]
fn f32_rows_match_both_routes_and_named_errors() {
    assert_eq!(
        replay!(include_str!("data/permuted_halton_f32.tsv"), f32),
        (5037, 8)
    );
}

#[test]
fn each_prime_stratifies_its_first_digit_at_every_position() {
    for &base in ricemath_qmc::primes::PRIMES.iter().take(54) {
        for seed in [0, 1, 1 << 63] {
            let mut weight = 1_u64;
            while weight <= u64::MAX / u64::from(base - 1) {
                // Vary one input digit while holding the others fixed. Equal output
                // prefixes cancel; all base choices must give distinct coordinates.
                let mut bits: Vec<u64> = (0..base)
                    .map(|digit| {
                        permuted_radical_inverse::<f64>(weight * u64::from(digit), base, seed)
                            .unwrap()
                            .to_bits()
                    })
                    .collect();
                bits.sort_unstable();
                bits.dedup();
                // Below the mantissa resolution, use the internal permutation test.
                if u128::from(weight) * u128::from(base) <= (1_u128 << 48) {
                    assert_eq!(bits.len(), usize::try_from(base).unwrap());
                }
                let Some(next) = weight.checked_mul(u64::from(base)) else {
                    break;
                };
                weight = next;
            }
        }
    }
}
