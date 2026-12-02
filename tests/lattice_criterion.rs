//! Replay the lattice criterion oracle and check its mathematical properties.
use ricemath_qmc::{
    Error, Float,
    lattice::{cbc_generator, lattice_criterion},
};

fn replay<T: Float>(data: &str) {
    let mut count = 0;
    for line in data
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function"))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let n = fields[1].parse::<u64>().unwrap();
        let generator: Vec<u64> = fields[2]
            .split(',')
            .filter(|x| !x.is_empty())
            .map(|x| x.parse().unwrap())
            .collect();
        let weights: Vec<T> = fields[3]
            .split(',')
            .filter(|x| !x.is_empty())
            .map(|x| T::from_f64(x.parse().unwrap()))
            .collect();
        match fields[4] {
            "error" => assert!(
                matches!(lattice_criterion(n, &generator, &weights), Err(Error::InvalidInput { name, .. }) if name == fields[5])
                    || matches!(lattice_criterion(n, &generator, &weights), Err(Error::LengthMismatch { name, .. }) if name == fields[5]),
                "{line}"
            ),
            "e2" => {
                let actual = lattice_criterion(n, &generator, &weights).unwrap().to_f64();
                let expected = fields[5].parse::<f64>().unwrap();
                let bound = fields[6].parse::<f64>().unwrap()
                    * T::EPSILON.to_f64()
                    * fields[7].parse::<f64>().unwrap();
                assert!((actual - expected).abs() <= bound, "{line}: {actual}");
            }
            _ => panic!("unknown row: {line}"),
        }
        count += 1;
    }
    assert!(count >= 8);
}

#[test]
fn oracle_f64() {
    replay::<f64>(include_str!("data/lattice_criterion.tsv"));
}
#[test]
fn oracle_f32() {
    replay::<f32>(include_str!("data/lattice_criterion_f32.tsv"));
}

#[test]
fn cbc_agreement_properties_and_errors() {
    for n in [2, 31, 64, 127] {
        let weights = [1.0_f64, 0.25, 0.0];
        let mut vector = [0_u64; 3];
        let mut work = vec![0.0; usize::try_from(n).unwrap()];
        let expected = cbc_generator(n, &weights, &mut vector, &mut work).unwrap();
        let actual = lattice_criterion(n, &vector, &weights).unwrap();
        assert!((actual - expected).abs() <= 2.0 * f64::EPSILON * expected.abs().max(1.0));
        assert!(actual >= -8.0 * f64::EPSILON);
        assert_eq!(
            lattice_criterion(n, &vector, &[0.0_f64; 3])
                .unwrap()
                .to_bits(),
            0.0_f64.to_bits()
        );
        let larger = lattice_criterion(n, &vector, &[2.0, 0.25, 0.0]).unwrap();
        assert!(larger + 64.0 * f64::EPSILON >= actual);
    }
    assert!(matches!(
        lattice_criterion(1, &[1], &[1.0]),
        Err(Error::InvalidInput {
            name: "n_points",
            ..
        })
    ));
}
