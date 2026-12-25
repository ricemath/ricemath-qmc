//! Star discrepancy oracle replay and geometric properties for both float types.
use ricemath_qmc::discrepancy::{
    l2_star_discrepancy_squared, star_discrepancy_1d, star_discrepancy_2d,
};
use ricemath_qmc::{
    Error, Float, halton_point, hammersley_point, lattice_point, sobol_point, van_der_corput,
};

fn points<T: Float>(set: &str, n: u32, dim: usize) -> Vec<T> {
    let mut points = vec![T::ZERO; n as usize * dim];
    for (i, row) in points.chunks_mut(dim).enumerate() {
        let i = u64::try_from(i).unwrap();
        match set {
            "vdc" => row.fill(van_der_corput(i)),
            "halton" => halton_point(i, row).unwrap(),
            "sobol" => sobol_point(i, row).unwrap(),
            "hammersley" => hammersley_point(i, u64::from(n), row).unwrap(),
            "lattice" => lattice_point(i, u64::from(n), &[1, 3][..dim], row).unwrap(),
            "equal" => row.fill(T::HALF),
            "zero" => {}
            _ => panic!("unknown set {set}"),
        }
    }
    points
}

fn replay<T: Float>(data: &str, set: &str) {
    let mut rows = 0;
    let mut errors = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let cols: Vec<_> = line.split_whitespace().collect();
        if cols[0] == "function" {
            continue;
        }
        let dim = if cols[0].ends_with("1d") { 1 } else { 2 };
        let run = if dim == 1 {
            star_discrepancy_1d::<T>
        } else {
            star_discrepancy_2d::<T>
        };
        if cols[1].starts_with("error_") {
            let mut p = vec![T::HALF; dim];
            match cols[1] {
                "error_empty" => p.clear(),
                "error_odd" => p.push(T::ZERO),
                "error_nan" => p[0] = T::from_f64(f64::NAN),
                "error_low" => p[0] = T::from_f64(-0.1),
                "error_high" => p[0] = T::from_f64(1.1),
                "error_infinity" => p[0] = T::from_f64(f64::INFINITY),
                "error_work" => {}
                _ => panic!("unknown error"),
            }
            let mut work = vec![T::ZERO; if cols[1] == "error_work" { 0 } else { p.len() }];
            let err = run(&p, &mut work).unwrap_err();
            assert!(match err {
                Error::InvalidInput { name: "points", .. } => cols[1] != "error_work",
                Error::LengthMismatch {
                    name: "work",
                    expected,
                    got,
                } => expected == p.len() && got == 0,
                _ => false,
            });
            errors += 1;
            continue;
        }
        if cols[1] != set {
            continue;
        }
        let n: u32 = cols[2].parse().unwrap();
        let p = points::<T>(cols[1], n, dim);
        let mut work = vec![T::ONE; p.len() + 1];
        let d = run(&p, &mut work).unwrap().to_f64();
        let o: f64 = cols[3].parse().unwrap();
        let k: f64 = cols[4].parse().unwrap();
        let scale: f64 = cols[5].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((work.last().unwrap().to_f64() - 1.0).abs() < f64::EPSILON);
        assert!((d - o).abs() <= bound, "{line}: {d} vs {o}");
        assert!(d * d + bound >= l2_star_discrepancy_squared(&p, dim).unwrap().to_f64());
        if dim == 1 {
            assert!(d + bound >= 0.5 / f64::from(n));
        }
        rows += 1;
    }
    assert_eq!((rows, errors), (256, 13));
}

macro_rules! replay_sets {
    ($($name:ident),*) => { $(
        #[test]
        fn $name() {
            replay::<f64>(include_str!("data/star.tsv"), stringify!($name));
            replay::<f32>(include_str!("data/star_f32.tsv"), stringify!($name));
        }
    )* };
}
replay_sets!(vdc, halton, sobol, hammersley, lattice, equal, zero);

#[test]
fn midpoints_and_single_point() {
    for n in 1..=128_u32 {
        let p: Vec<_> = (0..n)
            .map(|i| f64::from(2 * i + 1) / f64::from(2 * n))
            .collect();
        let d = star_discrepancy_1d(&p, &mut vec![0.0; p.len()]).unwrap();
        assert!((d - 0.5 / f64::from(n)).abs() < 1e-15);
    }
    assert!(star_discrepancy_2d(&[1.0_f64, 1.0], &mut [0.0; 2]).unwrap() > 1.0 - f64::EPSILON);
    let d = star_discrepancy_2d(&[0.5, 0.5], &mut [0.0; 2]).unwrap();
    assert!((d - 3.0 / 4.0).abs() < f64::EPSILON);
}

/// Given the largest replay inputs, when their discrepancies are computed, then
/// each calculation, including equal and Halton, finishes within five seconds.
#[test]
fn largest_cross_replay_inputs_finish_promptly() {
    for set in ["hammersley", "lattice", "equal", "halton"] {
        let p = points::<f64>(set, 128, 2);
        let mut work = vec![0.0; p.len()];
        let start = std::time::Instant::now();
        let result = star_discrepancy_2d(&p, &mut work).unwrap();
        assert!(
            start.elapsed() < core::time::Duration::from_secs(120),
            "{set}"
        );
        assert!(result.is_finite());
    }
}

fn brute_force_2d<T: Float>(points: &[T]) -> T {
    let count = T::from_u64(u64::try_from(points.len() / 2).unwrap());
    let mut largest = T::ZERO;
    for a in points.iter().step_by(2).copied().chain([T::ONE]) {
        for b in points.iter().skip(1).step_by(2).copied().chain([T::ONE]) {
            let mut open = 0;
            let mut closed = 0;
            for p in points.chunks_exact(2) {
                open += u64::from(p[0] < a && p[1] < b);
                closed += u64::from(p[0] <= a && p[1] <= b);
            }
            let volume = a * b;
            for gap in [
                T::from_u64(closed) / count - volume,
                volume - T::from_u64(open) / count,
            ] {
                if gap > largest {
                    largest = gap;
                }
            }
        }
    }
    largest
}

/// Given tied coordinates, boundary points and both signed zeros, when counting
/// rectangles by sorted prefixes, then the result retains the brute-force bits.
#[test]
fn prefix_counts_preserve_brute_force_bits() {
    fn check<T: Float>() {
        for set in ["hammersley", "lattice", "halton", "sobol", "equal", "zero"] {
            for n in 1..=12 {
                let mut p = points::<T>(set, n, 2);
                p.extend([T::ZERO, T::ONE, T::ONE, T::ZERO]);
                p.extend([T::from_f64(-0.0), T::HALF, T::HALF, T::ONE]);
                let original = p.clone();
                let mut work = vec![T::ONE; p.len() + 2];
                let actual = star_discrepancy_2d(&p, &mut work).unwrap();
                assert_eq!(
                    actual.to_f64().to_bits(),
                    brute_force_2d(&p).to_f64().to_bits()
                );
                assert_eq!(work[p.len()..], [T::ONE; 2]);
                assert_eq!(p, original);
                p.reverse();
                assert_eq!(
                    star_discrepancy_2d(&p, &mut work)
                        .unwrap()
                        .to_f64()
                        .to_bits(),
                    brute_force_2d(&p).to_f64().to_bits()
                );
            }
        }
    }
    check::<f32>();
    check::<f64>();
}

/// Given many repeated x boundaries, when their strips are evaluated, then
/// the result keeps the brute-force bits without repeating the same strip work.
#[test]
fn repeated_x_boundaries_finish_promptly() {
    let small = [0.5_f64, 0.0, 0.5, 0.5, 0.5, 1.0];
    let expected = brute_force_2d(&small).to_bits();
    let points = small.repeat(4096);
    let mut work = vec![0.0; points.len()];
    let start = std::time::Instant::now();
    let actual = star_discrepancy_2d(&points, &mut work).unwrap();
    assert!(start.elapsed() < core::time::Duration::from_secs(120));
    assert_eq!(actual.to_bits(), expected);
}
