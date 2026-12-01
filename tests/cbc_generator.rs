//! CBC oracle replay and independent lattice-coordinate properties.
use ricemath_qmc::{
    Error, Float, MAX_DIMENSION,
    lattice::{cbc_generator, lattice_point},
};

fn replay<T: Float>(data: &str) {
    let mut count = 0;
    let mut previous = String::new();
    let mut out = Vec::new();
    let mut result = Ok(T::ZERO);
    let declared = data
        .lines()
        .find(|l| l.contains("; rows "))
        .unwrap()
        .rsplit_once("; rows ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();
    for line in data
        .lines()
        .filter(|l| !l.starts_with("#") && !l.starts_with("function"))
    {
        let fields: Vec<_> = line.split("\t").collect();
        assert_eq!(fields.len(), 8);
        assert_eq!(fields[0], "cbc_generator");
        let n = fields[1].parse::<u64>().unwrap();
        let weights: Vec<T> = fields[2]
            .split(",")
            .map(|x| T::from_f64(x.parse().unwrap()))
            .collect();
        let key = format!("{}:{}", fields[1], fields[2]);
        if key != previous {
            out = vec![0; weights.len()];
            let mut work = vec![T::ZERO; usize::try_from(n).unwrap()];
            result = cbc_generator(n, &weights, &mut out, &mut work);
            previous = key;
        }
        match fields[3] {
            "error" => assert!(
                matches!(&result, Err(Error::InvalidInput { name, .. }) if *name == fields[5])
            ),
            "z" => assert_eq!(
                out[fields[4].parse::<usize>().unwrap()],
                fields[5].parse::<u64>().unwrap(),
                "{line}"
            ),
            "e2" => {
                let expected = fields[5].parse::<f64>().unwrap();
                let bound = fields[6].parse::<f64>().unwrap()
                    * T::EPSILON.to_f64()
                    * fields[7].parse::<f64>().unwrap();
                assert!(
                    (result.as_ref().unwrap().to_f64() - expected).abs() <= bound,
                    "{line}"
                );
            }
            _ => panic!("unknown variant"),
        }
        count += 1;
    }
    assert_eq!(count, declared);
    assert!(count > 1000);
}

#[test]
fn oracle_f64() {
    replay::<f64>(include_str!("data/cbc.tsv"));
}
#[test]
fn oracle_f32() {
    replay::<f32>(include_str!("data/cbc_f32.tsv"));
}

#[test]
fn direct_coordinates_and_zero_weights() {
    for n in [2, 3, 31, 64, 127] {
        let weights = [1.0, 0.25, 0.0, 0.0625];
        let mut out = [0; 4];
        let mut work = vec![0.0; usize::try_from(n).unwrap()];
        let e2 = cbc_generator(n, &weights, &mut out, &mut work).unwrap();
        let mut sum = 0.0;
        for k in 0..n {
            let mut point = [0.0; 4];
            lattice_point(k, n, &out, &mut point).unwrap();
            let product = point.iter().zip(weights).fold(1.0, |p, (&x, w)| {
                p * (1.0 + w * (6.0 * x * x - 6.0 * x + 1.0))
            });
            assert!((product - work[usize::try_from(k).unwrap()]).abs() <= 64.0 * f64::EPSILON);
            sum += product;
        }
        assert!((e2 - (sum / <f64 as Float>::from_u64(n) - 1.0)).abs() <= 64.0 * f64::EPSILON);
        assert_eq!(out[2], 1);
        let zero = cbc_generator(n, &[0.0; 4], &mut out, &mut work).unwrap();
        assert_eq!(zero.to_bits(), 0.0_f64.to_bits());
        assert_eq!(out, [1; 4]);
    }
}

#[test]
fn validation_is_atomic_and_boundaries_work() {
    let mut out = [7; 2];
    let mut work = [9.0; 2];
    for weights in [[1.0, -1.0], [1.0, f64::NAN], [1.0, f64::INFINITY]] {
        assert!(cbc_generator(2, &weights, &mut out, &mut work).is_err());
        assert_eq!(out, [7; 2]);
        assert_eq!(work, [9.0; 2]);
    }
    assert!(matches!(
        cbc_generator(2, &[1.0], &mut out, &mut work),
        Err(Error::LengthMismatch {
            name: "out",
            expected: 1,
            got: 2
        })
    ));
    assert!(matches!(
        cbc_generator(3, &[1.0; 2], &mut out, &mut work),
        Err(Error::LengthMismatch {
            name: "work",
            expected: 3,
            got: 2
        })
    ));
    assert!(cbc_generator(2, &[], &mut [], &mut work).is_err());
    assert!(cbc_generator(2, &[1.0; MAX_DIMENSION + 1], &mut [], &mut work).is_err());
    let mut vector = [0; MAX_DIMENSION];
    assert!(cbc_generator(2, &[0.0; MAX_DIMENSION], &mut vector, &mut work).is_ok());
    let mut large = vec![0.0; 1 << 20];
    assert!(cbc_generator(1 << 20, &[-0.0], &mut [0], &mut large).is_ok());
}
