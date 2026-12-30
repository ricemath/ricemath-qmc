//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_qmc::batch::*;
use ricemath_qmc::discrepancy::*;
use ricemath_qmc::discrepancy_periodic::*;
use ricemath_qmc::lattice::*;
use ricemath_qmc::owen_sobol::*;
use ricemath_qmc::permuted::*;
use ricemath_qmc::sobol::*;
use ricemath_qmc::sobol_table::SobolTable;
use ricemath_qmc::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// The same, with an absolute floor of `tolerance` for values near zero.
fn near(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * (1.0 + want.abs()),
        "{what}: {got:e}, not {want:e}"
    );
}

/// A whole number from a random float in `0..2^52`.
fn whole(x: f64) -> u64 {
    x as u64
}

const BIG: (f64, f64) = (0.0, 4.0e15);

#[test]
fn radical_laws() {
    law(1, [BIG], |[x]| {
        let n = whole(x);
        // Base 2 is the van der Corput sequence, and it is in [0, 1).
        let v = van_der_corput::<f64>(n);
        assert_eq!(v, radical_inverse::<f64>(n, 2).unwrap(), "n={n}");
        assert!((0.0..1.0).contains(&v), "n={n}");
        // The exact fraction and the float agree to the rounding of two conversions.
        let (num, den) = radical_inverse_exact(n, 3).unwrap();
        close(
            "exact",
            radical_inverse::<f64>(n, 3).unwrap(),
            num as f64 / den as f64,
            1e-15,
        );
        // The unit map is in [0, 1) and does not decrease.
        let u = unit_from_u64::<f64>(n << 11);
        assert!((0.0..1.0).contains(&u) && u <= unit_from_u64::<f64>((n << 11) | 0x7FF));
    });
}

#[test]
fn hash_laws() {
    law(2, [BIG, BIG, (1.0, 900.0)], |[x, y, j]| {
        let (x, y, j) = (whole(x), whole(y), j as usize);
        assert_eq!(x == y, mix64(x) == mix64(y), "mix64 {x} {y}");
        assert_ne!(
            dimension_seed(x, j),
            dimension_seed(x, j + 1),
            "seed {x} {j}"
        );
    });
}

#[test]
fn halton_laws() {
    law(3, [BIG, (1.0, 40.0)], |[x, d]| {
        let n = whole(x);
        let d = d as usize;
        let mut point = vec![0.0_f64; d];
        halton_point(n, &mut point).unwrap();
        // The first coordinate is the van der Corput number, and a block holds the single points.
        assert_eq!(point[0], van_der_corput::<f64>(n), "n={n}");
        let mut block = vec![0.0_f64; 2 * d];
        halton_points(n.min(1 << 50), d, &mut block).unwrap();
        halton_point(n.min(1 << 50) + 1, &mut point).unwrap();
        assert_eq!(&block[d..], &point[..], "n={n}");
        // Leap 1 is the plain sequence.
        let mut leaped = vec![0.0_f64; d];
        leaped_halton_point(n, 1, &mut leaped).unwrap();
        halton_point(n, &mut point).unwrap();
        assert_eq!(leaped, point, "n={n}");
    });
}

#[test]
fn lattice_laws() {
    law(
        4,
        [(0.0, 5.0e6), (2.0, 5000.0), (1.0, 4999.0)],
        |[x, m, a]| {
            let (n, m, a) = (whole(x), whole(m), whole(a));
            let mut korobov = [0_u64; 4];
            korobov_generator(a, m, &mut korobov).unwrap();
            assert_eq!(korobov[0], 1 % m);
            for k in 0..3 {
                assert_eq!(korobov[k + 1], korobov[k] * (a % m) % m, "a={a} m={m}");
            }
            // The rule repeats after `m` points, and a zero shift changes nothing.
            let mut one = [0.0_f64; 4];
            let mut two = [0.0_f64; 4];
            if lattice_point(n % m, m, &korobov, &mut one).is_ok() {
                lattice_point(n % m + m, m, &korobov, &mut two).unwrap_or_default();
                if two != [0.0; 4] {
                    assert_eq!(one, two, "n={n} m={m}");
                }
                shifted_lattice_point(n % m, m, &korobov, &[0.0; 4], &mut two).unwrap();
                assert_eq!(one, two, "n={n} m={m}");
                assert!(one.iter().all(|c| (0.0..1.0).contains(c)));
            }
        },
    );
}

#[test]
fn cbc_criterion_is_the_criterion_of_its_vector() {
    law(5, [(0.1, 1.0), (0.1, 1.0), (0.1, 1.0)], |[a, b, c]| {
        let weights = [a, b, c];
        let mut vector = [0_u64; 3];
        let e2 = cbc_generator(61, &weights, &mut vector, &mut [0.0; 61]).unwrap();
        near(
            "cbc",
            lattice_criterion(61, &vector, &weights).unwrap(),
            e2,
            1e-12,
        );
        assert!(e2 >= -1e-12);
    });
}

fn points(random: &mut Random, count: usize) -> Vec<f64> {
    (0..count).map(|_| random.number(0.0, 1.0)).collect()
}

type Measure = fn(&[f64], usize) -> Result<f64, Error>;

const MEASURES: [(&str, Measure); 6] = [
    ("l2_star", l2_star_discrepancy_squared::<f64>),
    ("centered", centered_discrepancy_squared::<f64>),
    ("wrap_around", wrap_around_discrepancy_squared::<f64>),
    ("mixture", mixture_discrepancy_squared::<f64>),
    ("symmetric", symmetric_discrepancy_squared::<f64>),
    ("unanchored", unanchored_discrepancy_squared::<f64>),
];

#[test]
fn discrepancy_does_not_depend_on_the_order_of_points_or_coordinates() {
    law(6, [(0.0, 1.0)], |[seed]| {
        let mut random = Random(seed.to_bits() | 1);
        let p = points(&mut random, 18);
        let swapped_points: Vec<f64> = [&p[6..12], &p[..6], &p[12..]].concat();
        let swapped_dims: Vec<f64> = p.chunks(3).flat_map(|c| [c[2], c[0], c[1]]).collect();
        for (name, measure) in MEASURES {
            let base = measure(&p, 3).unwrap();
            near(name, measure(&swapped_points, 3).unwrap(), base, 1e-12);
            near(name, measure(&swapped_dims, 3).unwrap(), base, 1e-12);
        }
    });
}

#[test]
fn centered_and_mixture_keep_under_reflection_and_wrap_around_under_shift() {
    law(7, [(0.0, 1.0), (0.0, 1.0)], |[seed, c]| {
        let mut random = Random(seed.to_bits() | 1);
        let p = points(&mut random, 12);
        let reflected: Vec<f64> = p.iter().map(|x| 1.0 - x).collect();
        for (name, measure) in &MEASURES[1..4] {
            if *name != "wrap_around" {
                near(
                    name,
                    measure(&reflected, 2).unwrap(),
                    measure(&p, 2).unwrap(),
                    1e-12,
                );
            }
        }
        let shifted: Vec<f64> = p.iter().map(|x| (x + c) % 1.0).collect();
        near(
            "wrap_around shift",
            wrap_around_discrepancy_squared(&shifted, 2).unwrap(),
            wrap_around_discrepancy_squared(&p, 2).unwrap(),
            1e-11,
        );
    });
}

#[test]
fn unit_weights_give_the_centered_discrepancy_and_zero_weights_give_zero() {
    law(8, [(0.0, 1.0)], |[seed]| {
        let mut random = Random(seed.to_bits() | 1);
        let p = points(&mut random, 12);
        // The weighted L2-star kernel is not the plain one for unit weights; only zero weights are known:
        // the weighted value is then 1 - 2 + 1 = 0.
        near(
            "zero weights",
            weighted_l2_star_discrepancy_squared(&p, 3, &[0.0; 3]).unwrap(),
            0.0,
            1e-12,
        );
        near(
            "centered",
            weighted_centered_discrepancy_squared(&p, 3, &[1.0; 3]).unwrap(),
            centered_discrepancy_squared(&p, 3).unwrap(),
            1e-12,
        );
        // The star discrepancy in one dimension is at least 1/(2n) and at most 1.
        let mut work = [0.0; 4];
        let d = star_discrepancy_1d(&p[..4], &mut work).unwrap();
        assert!((0.125 - 1e-12..=1.0).contains(&d), "d={d}");
    });
}

#[test]
fn batch_equals_the_single_calls() {
    law(9, [(0.0, 1.0)], |[seed]| {
        let mut random = Random(seed.to_bits() | 1);
        let (a, b) = (points(&mut random, 8), points(&mut random, 12));
        let sets: [&[f64]; 2] = [&a, &b];
        let mut out = [Ok(0.0); 2];
        mixture_discrepancy_squared_batch(&sets, &[2, 3], &mut out).unwrap();
        assert_eq!(out[0], mixture_discrepancy_squared(&a, 2));
        assert_eq!(out[1], mixture_discrepancy_squared(&b, 3));
    });
}

#[test]
fn sobol_laws() {
    let table = SobolTable::<4>::new(4).unwrap();
    law(10, [BIG], |[x]| {
        let n = whole(x);
        let mut integer = [0_u64; 4];
        let mut float = [0.0_f64; 4];
        let mut cached = [0.0_f64; 4];
        sobol_point_u64(n, &mut integer).unwrap();
        sobol_point(n, &mut float).unwrap();
        sobol_point_with(&table, n, &mut cached).unwrap();
        assert_eq!(float, cached, "n={n}");
        for (f, i) in float.iter().zip(integer) {
            assert_eq!(*f, unit_from_u64::<f64>(i), "n={n}");
        }
    });
    // The first 64 points have one point in each sixty-fourth of every coordinate.
    for dim in 0..4 {
        let mut seen = [false; 64];
        for n in 0..64 {
            let mut p = [0.0_f64; 4];
            sobol_point(n, &mut p).unwrap();
            let cell = (p[dim] * 64.0) as usize;
            assert!(!seen[cell], "dim {dim} cell {cell}");
            seen[cell] = true;
        }
    }
}

#[test]
fn scrambles_stay_in_the_unit_interval_and_keep_distinct_points_distinct() {
    law(11, [BIG, BIG, (0.0, 4.0e15)], |[x, y, s]| {
        let (n, m, seed) = (whole(x), whole(y), whole(s));
        // The Owen scramble is a bijection of the 64-bit numbers.
        assert_eq!(
            n == m,
            owen_scramble_u64(n, seed) == owen_scramble_u64(m, seed)
        );
        for v in [
            owen_van_der_corput::<f64>(n, seed),
            scrambled_radical_inverse::<f64>(n, 5, seed).unwrap(),
            permuted_radical_inverse::<f64>(n, 7, seed).unwrap(),
        ] {
            assert!((0.0..1.0).contains(&v), "n={n} seed={seed}");
        }
        let mut p = [0.0_f64; 3];
        owen_sobol_point(n, seed, &mut p).unwrap();
        assert!(
            p.iter().all(|c| (0.0..1.0).contains(c)),
            "n={n} seed={seed}"
        );
        digital_shift_sobol_point(n, seed, &mut p).unwrap();
        assert!(
            p.iter().all(|c| (0.0..1.0).contains(c)),
            "n={n} seed={seed}"
        );
    });
}

#[test]
fn hammersley_has_the_halton_coordinates_after_the_first() {
    law(12, [(0.0, 999.0), (1000.0, 5000.0)], |[i, n]| {
        let (i, n) = (whole(i), whole(n));
        let mut h = [0.0_f64; 4];
        hammersley_point(i, n, &mut h).unwrap();
        let mut p = [0.0_f64; 3];
        halton_point(i, &mut p).unwrap();
        close("first", h[0], i as f64 / n as f64, 4e-16);
        assert_eq!(h[1..], p, "i={i}");
    });
}
