//! Exact oracle replay and extensibility properties for embedded lattice sequences.
use ricemath_qmc::lattice::{embedded_lattice_point, embedded_lattice_point_u64, lattice_point};
use ricemath_qmc::{Error, Float};

fn replay<T: Float>(data: &str) {
    let declared: usize = data
        .lines()
        .find(|l| l.starts_with("# bits "))
        .unwrap()
        .split("rows ")
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let mut count = 0;
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 11);
        assert_eq!(f[0], "embedded_lattice_point");
        let i = f[1].parse().unwrap();
        let m = f[2].parse().unwrap();
        let g: Vec<u64> = if f[3] == "-" {
            vec![]
        } else {
            f[3].split(',').map(|s| s.parse().unwrap()).collect()
        };
        let dim: usize = f[4].parse().unwrap();
        let mut out = vec![T::ONE; dim];
        let mut integers = vec![u64::MAX; dim];
        let result = embedded_lattice_point(i, m, &g, &mut out);
        let integer_result = embedded_lattice_point_u64(i, m, &g, &mut integers);
        if f[5] == "error" {
            assert_eq!(result, integer_result);
            match result.unwrap_err() {
                Error::InvalidInput { name, .. } => assert_eq!(name, f[7]),
                Error::LengthMismatch {
                    name,
                    expected,
                    got,
                } => {
                    assert_eq!(name, f[7]);
                    assert_eq!((expected, got), (dim, g.len()));
                }
                other => panic!("unexpected error: {other}"),
            }
            assert!(
                out.iter()
                    .all(|v| v.to_f64().to_bits() == 1.0_f64.to_bits())
            );
            assert_eq!(integers, vec![u64::MAX; dim]);
        } else {
            result.unwrap();
            integer_result.unwrap();
            assert_eq!(f[5], "point");
            assert_eq!(f[10], "0");
            let j: usize = f[6].parse().unwrap();
            for value in [f[7], f[8]] {
                assert_eq!(
                    out[j].to_f64().to_bits(),
                    value.parse::<f64>().unwrap().to_bits(),
                    "{line}"
                );
            }
            assert_eq!(integers[j], f[9].parse::<u64>().unwrap(), "{line}");
        }
        count += 1;
    }
    assert_eq!(count, declared);
    assert!(count > 9000);
}

#[test]
fn oracle_f64() {
    replay::<f64>(include_str!("data/embedded_lattice.tsv"));
}
#[test]
fn oracle_f32() {
    replay::<f32>(include_str!("data/embedded_lattice_f32.tsv"));
}

fn properties<T: Float>() {
    let g = [1, 3, 0, 2, u64::MAX, 1 << 63, 123_456_789, (1 << 63) + 7];
    for m_max in [8, 10, 32, 63] {
        for m in 1..=8 {
            let mut embedded = Vec::new();
            let mut rule = Vec::new();
            for i in 0..(1 << m) {
                let mut point = [T::ZERO; 8];
                let mut periodic = point;
                let mut integers = [0; 8];
                embedded_lattice_point(i, m_max, &g, &mut point).unwrap();
                embedded_lattice_point(i + (1 << m_max), m_max, &g, &mut periodic).unwrap();
                embedded_lattice_point_u64(i, m_max, &g, &mut integers).unwrap();
                assert_eq!(point, periodic);
                let mut repeated = [0; 8];
                embedded_lattice_point_u64(i + (1 << m_max), m_max, &g, &mut repeated).unwrap();
                assert_eq!(integers, repeated);
                for (&num, &value) in integers.iter().zip(&point) {
                    // Prefix numerators have at most eight significant bits, exact in both types.
                    let exact = T::from_u64(num).to_f64() / T::from_u64(1 << m_max).to_f64();
                    assert_eq!(value.to_f64().to_bits(), exact.to_bits());
                    assert!(value >= T::ZERO && value < T::ONE);
                }
                embedded.push(point.map(|x| x.to_f64().to_bits()));
                lattice_point(i, 1 << m, &g, &mut point).unwrap();
                rule.push(point.map(|x| x.to_f64().to_bits()));
            }
            embedded.sort_unstable();
            rule.sort_unstable();
            assert_eq!(embedded, rule);
        }
    }
}

#[test]
fn embedded_prefixes_period_and_integer_agreement() {
    properties::<f64>();
    properties::<f32>();
}
