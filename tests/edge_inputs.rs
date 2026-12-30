//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_qmc::batch::*;
use ricemath_qmc::discrepancy::*;
use ricemath_qmc::discrepancy_periodic::*;
use ricemath_qmc::lattice::*;
use ricemath_qmc::owen_sobol::*;
use ricemath_qmc::permuted::*;
use ricemath_qmc::sobol::*;
use ricemath_qmc::sobol_table::SobolTable;
use ricemath_qmc::*;
use std::panic::catch_unwind;

// not here: batch_kernel: it has no argument
// not here: sobol_table_init: C name of SobolTable::new, which is in `tables`
// not here: error_kind: C only
// not here: error_kind_name: C only
// not here: version: C only, it has no argument

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Whole numbers: 0, 1, the smallest and largest values of the types, and `-1` (all bits set) as a count.
const WHOLE: [u64; 9] = [
    0,
    1,
    2,
    3,
    1 << 32,
    1 << 63,
    u64::MAX - 1,
    u64::MAX,
    0xFFFF_FFFF,
];

/// A whole number as a length; a number that is too large stays the largest length.
fn to_usize(x: u64) -> usize {
    usize::try_from(x).unwrap_or(usize::MAX)
}

/// A whole number as a `u32`; a number that is too large stays the largest `u32`.
fn to_u32(x: u64) -> u32 {
    u32::try_from(x).unwrap_or(u32::MAX)
}

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Runs a call with whole numbers: there is no NaN input, so only a panic or a NaN result fails.
fn run_whole<R: Debug, E: Debug>(name: &str, a: &[u64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// The same for whole numbers.
fn sweep_whole<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [u64; N],
    call: impl Fn([u64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in WHOLE {
                for y in WHOLE {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run_whole(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! whole_sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_whole(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// The list the function fills, or the error.
fn fill<T: Copy, E>(
    len: usize,
    zero: T,
    call: impl FnOnce(&mut [T]) -> Result<(), E>,
) -> Result<Vec<T>, E> {
    let mut out = vec![zero; len];
    call(&mut out).map(|()| out)
}

#[test]
fn discrepancy_of_points() {
    sweeps! {
        l2_star_discrepancy_squared(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => l2_star_discrepancy_squared(&[a, b, c, d], 2);
        centered_discrepancy_squared(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => centered_discrepancy_squared(&[a, b, c, d], 2);
        wrap_around_discrepancy_squared(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => wrap_around_discrepancy_squared(&[a, b, c, d], 2);
        mixture_discrepancy_squared(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => mixture_discrepancy_squared(&[a, b, c, d], 2);
        symmetric_discrepancy_squared(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => symmetric_discrepancy_squared(&[a, b, c, d], 2);
        unanchored_discrepancy_squared(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => unanchored_discrepancy_squared(&[a, b, c, d], 2);
        weighted_l2_star_discrepancy_squared(a = 0.3, b = 0.6, w = 0.5, v = 0.25) => weighted_l2_star_discrepancy_squared(&[a, b], 2, &[w, v]);
        weighted_centered_discrepancy_squared(a = 0.3, b = 0.6, w = 0.5, v = 0.25) => weighted_centered_discrepancy_squared(&[a, b], 2, &[w, v]);
        star_discrepancy_1d(a = 0.3, b = 0.6, c = 0.1) => {
            let mut work = [0.0; 3];
            star_discrepancy_1d(&[a, b, c], &mut work)
        };
        star_discrepancy_2d(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => {
            let mut work = [0.0; 4];
            star_discrepancy_2d(&[a, b, c, d], &mut work)
        };
    }
    whole_sweeps! {
        l2_star_dim(dim = 2) => l2_star_discrepancy_squared(&[0.3, 0.6, 0.1, 0.9], to_usize(dim));
        centered_dim(dim = 2) => centered_discrepancy_squared(&[0.3, 0.6, 0.1, 0.9], to_usize(dim));
        wrap_dim(dim = 2) => wrap_around_discrepancy_squared(&[0.3, 0.6, 0.1, 0.9], to_usize(dim));
        mixture_dim(dim = 2) => mixture_discrepancy_squared(&[0.3, 0.6, 0.1, 0.9], to_usize(dim));
        symmetric_dim(dim = 2) => symmetric_discrepancy_squared(&[0.3, 0.6, 0.1, 0.9], to_usize(dim));
        unanchored_dim(dim = 2) => unanchored_discrepancy_squared(&[0.3, 0.6, 0.1, 0.9], to_usize(dim));
        weighted_l2_star_dim(dim = 2) => weighted_l2_star_discrepancy_squared(&[0.3, 0.6], to_usize(dim), &[0.5, 0.25]);
        weighted_centered_dim(dim = 2) => weighted_centered_discrepancy_squared(&[0.3, 0.6], to_usize(dim), &[0.5, 0.25]);
    }
}

#[test]
fn batch_discrepancy() {
    sweeps! {
        l2_star_discrepancy_squared_batch(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => batch_one(l2_star_discrepancy_squared_batch, [a, b, c, d]);
        centered_discrepancy_squared_batch(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => batch_one(centered_discrepancy_squared_batch, [a, b, c, d]);
        wrap_around_discrepancy_squared_batch(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => batch_one(wrap_around_discrepancy_squared_batch, [a, b, c, d]);
        mixture_discrepancy_squared_batch(a = 0.3, b = 0.6, c = 0.1, d = 0.9) => batch_one(mixture_discrepancy_squared_batch, [a, b, c, d]);
    }
}

type Batch = fn(&[&[f64]], &[usize], &mut [Result<f64, Error>]) -> Result<(), BatchError>;

/// One set of points in a batch: an error of the set is a result of the set, and then it must not hold NaN.
fn batch_one(call: Batch, p: [f64; 4]) -> Result<f64, Error> {
    let sets: [&[f64]; 1] = [&p];
    let mut out = [Ok(0.0)];
    call(&sets, &[2], &mut out).unwrap();
    out[0]
}

#[test]
fn lattices() {
    let g = [1_u64, 7, 11];
    sweeps! {
        shifted_lattice_point(a = 0.3, b = 0.6, c = 0.1) => fill(3, 0.0, |out| shifted_lattice_point(5, 101, &g, &[a, b, c], out));
        cbc_generator(a = 0.7, b = 0.3, c = 0.55) => {
            let mut out = [0_u64; 3];
            cbc_generator(31, &[a, b, c], &mut out, &mut [0.0; 31]).map(|x| (x, out))
        };
        lattice_criterion(a = 0.7, b = 0.3, c = 0.55) => lattice_criterion(31, &[1, 12, 5], &[a, b, c]);
    }
    whole_sweeps! {
        lattice_point(n = 5, m = 101, g0 = 1, g1 = 7) => fill(3, 0.0, |out| lattice_point(n, m, &[g0, g1, 11], out));
        korobov_generator(a = 1571, m = 1021) => fill(3, 0_u64, |out| korobov_generator(a, m, out));
        shifted_lattice_whole(n = 5, m = 101, g0 = 1, g1 = 7) => fill(3, 0.0, |out| shifted_lattice_point(n, m, &[g0, g1, 11], &[0.1, 0.2, 0.3], out));
        cbc_whole(m = 31) => {
            let mut out = [0_u64; 3];
            cbc_generator(m, &[0.7, 0.3, 0.55], &mut out, &mut vec![0.0; to_usize(m.min(64))]).map(|x| (x, out))
        };
        lattice_criterion_whole(m = 31, g0 = 1, g1 = 12) => lattice_criterion(m, &[g0, g1, 5], &[0.7, 0.3, 0.55]);
        embedded_lattice_point(i = 5, m_max = 4, g0 = 1, g1 = 7) => fill(3, 0.0, |out| embedded_lattice_point(i, to_u32(m_max), &[g0, g1, 11], out));
        embedded_lattice_point_u64(i = 5, m_max = 4, g0 = 1, g1 = 7) => fill(3, 0_u64, |out| embedded_lattice_point_u64(i, to_u32(m_max), &[g0, g1, 11], out));
    }
}

#[test]
fn radical_and_halton() {
    whole_sweeps! {
        radical_inverse(n = 1234, base = 7) => radical_inverse::<f64>(n, to_u32(base));
        radical_inverse_f32(n = 1234, base = 7) => radical_inverse::<f32>(n, to_u32(base));
        radical_inverse_exact(n = 1234, base = 7) => radical_inverse_exact(n, to_u32(base));
        nth_prime(j = 5) => nth_prime(to_usize(j));
        halton_point(n = 1234, len = 5) => fill(to_usize(len.min(1100)), 0.0_f64, |out| halton_point(n, out));
        halton_points(start = 12, dim = 3, len = 6) => fill(to_usize(len.min(2200)), 0.0_f64, |out| halton_points(start, to_usize(dim), out));
        hammersley_point(i = 3, n = 10, len = 3) => fill(to_usize(len.min(1100)), 0.0_f64, |out| hammersley_point(i, n, out));
        scrambled_radical_inverse(n = 1234, base = 7, seed = 9) => scrambled_radical_inverse::<f64>(n, to_u32(base), seed);
        permuted_radical_inverse(n = 1234, base = 7, seed = 9) => permuted_radical_inverse::<f64>(n, to_u32(base), seed);
        scrambled_halton_point(n = 1234, seed = 9, len = 4) => fill(to_usize(len.min(1100)), 0.0_f64, |out| scrambled_halton_point(n, seed, out));
        permuted_halton_point(n = 1234, seed = 9, len = 4) => fill(to_usize(len.min(1100)), 0.0_f64, |out| permuted_halton_point(n, seed, out));
        leaped_halton_point(n = 1234, leap = 5, len = 4) => fill(to_usize(len.min(1100)), 0.0_f64, |out| leaped_halton_point(n, leap, out));
    }
}

#[test]
fn whole_number_functions() {
    whole_sweeps! {
        van_der_corput(n = 1234) => Ok::<_, Error>(van_der_corput::<f64>(n));
        unit_from_u64(x = 1234) => Ok::<_, Error>((unit_from_u64::<f64>(x), unit_from_u64::<f32>(x)));
        mix64(x = 1234) => Ok::<_, Error>(mix64(x));
        dimension_seed(seed = 1234, j = 3) => Ok::<_, Error>(dimension_seed(seed, to_usize(j)));
        owen_scramble_u64(x = 1234, seed = 9) => Ok::<_, Error>(owen_scramble_u64(x, seed));
        owen_van_der_corput(n = 1234, seed = 9) => Ok::<_, Error>(owen_van_der_corput::<f64>(n, seed));
    }
}

#[test]
fn sobol() {
    whole_sweeps! {
        sobol_point_u64(n = 1234, len = 5) => fill(to_usize(len.min(1100)), 0_u64, |out| sobol_point_u64(n, out));
        sobol_point(n = 1234, len = 5) => fill(to_usize(len.min(1100)), 0.0_f64, |out| sobol_point(n, out));
        interlaced_sobol_point_u64(n = 1234, alpha = 2, len = 5) => fill(to_usize(len.min(1100)), 0_u64, |out| interlaced_sobol_point_u64(n, to_u32(alpha), out));
        interlaced_sobol_point(n = 1234, alpha = 2, len = 5) => fill(to_usize(len.min(1100)), 0.0_f64, |out| interlaced_sobol_point(n, to_u32(alpha), out));
        owen_sobol_point(n = 1234, seed = 9, len = 5) => fill(to_usize(len.min(1100)), 0.0_f64, |out| owen_sobol_point(n, seed, out));
        digital_shift_sobol_point(n = 1234, seed = 9, len = 5) => fill(to_usize(len.min(1100)), 0.0_f64, |out| digital_shift_sobol_point(n, seed, out));
        lms_sobol_point_u64(n = 1234, seed = 9, len = 5) => fill(to_usize(len.min(1100)), 0_u64, |out| lms_sobol_point_u64(n, seed, out));
        lms_sobol_point(n = 1234, seed = 9, len = 5) => fill(to_usize(len.min(1100)), 0.0_f64, |out| lms_sobol_point(n, seed, out));
    }
}

#[test]
fn tables() {
    whole_sweeps! {
        new(dim = 4) => SobolTable::<4>::new(to_usize(dim)).map(|_| ());
        sobol_point_u64_with(n = 1234) => {
            let t = SobolTable::<4>::new(4).unwrap();
            fill(4, 0_u64, |out| sobol_point_u64_with(&t, n, out))
        };
        sobol_point_with(n = 1234, len = 4) => {
            let t = SobolTable::<4>::new(4).unwrap();
            fill(to_usize(len.min(100)), 0.0_f64, |out| sobol_point_with(&t, n, out))
        };
        sobol_points_with(start = 12, count = 3, len = 12) => {
            let t = SobolTable::<4>::new(4).unwrap();
            fill(to_usize(len.min(100)), 0.0_f64, |out| sobol_points_with(&t, start, to_usize(count.min(1 << 40)), out))
        };
    }
}

/// Empty lists and lists of a wrong length are an error, never a panic.
#[test]
fn empty_and_wrong_lengths() {
    let none: [f64; 0] = [];
    for (name, result) in [
        ("l2_star", l2_star_discrepancy_squared(&none, 2).is_err()),
        (
            "centered",
            centered_discrepancy_squared(&[0.5; 3], 2).is_err(),
        ),
        ("wrap", wrap_around_discrepancy_squared(&none, 1).is_err()),
        (
            "mixture",
            mixture_discrepancy_squared(&[0.5; 3], 2).is_err(),
        ),
        (
            "weighted",
            weighted_l2_star_discrepancy_squared(&[0.5; 4], 2, &[0.5]).is_err(),
        ),
        (
            "weighted_c",
            weighted_centered_discrepancy_squared(&[0.5; 4], 2, &none).is_err(),
        ),
        (
            "symmetric",
            symmetric_discrepancy_squared(&none, 2).is_err(),
        ),
        (
            "unanchored",
            unanchored_discrepancy_squared(&[0.5; 5], 2).is_err(),
        ),
        ("star_1d", star_discrepancy_1d(&none, &mut []).is_err()),
        (
            "star_1d_work",
            star_discrepancy_1d(&[0.5; 3], &mut [0.0; 1]).is_err(),
        ),
        ("star_2d", star_discrepancy_2d(&none, &mut []).is_err()),
        (
            "star_2d_work",
            star_discrepancy_2d(&[0.5; 4], &mut [0.0; 1]).is_err(),
        ),
    ] {
        assert!(result, "{name}: no error");
    }
}

/// The same for the lattices, the point sequences, the tables and the batches.
#[test]
fn empty_and_wrong_lengths_of_sequences() {
    let g = [1_u64, 7, 11];
    for (name, result) in [
        ("lattice", lattice_point(1, 11, &g, &mut [0.0; 2]).is_err()),
        (
            "lattice_empty",
            lattice_point::<f64>(1, 11, &[], &mut []).is_err(),
        ),
        (
            "shifted",
            shifted_lattice_point(1, 11, &g, &[0.5; 2], &mut [0.0; 3]).is_err(),
        ),
        (
            "cbc_work",
            cbc_generator(11, &[0.5; 3], &mut [0; 3], &mut [0.0; 2]).is_err(),
        ),
        (
            "cbc_empty",
            cbc_generator::<f64>(11, &[], &mut [], &mut [0.0; 11]).is_err(),
        ),
        ("criterion", lattice_criterion(11, &g, &[0.5; 2]).is_err()),
        (
            "embedded",
            embedded_lattice_point(1, 3, &g, &mut [0.0; 2]).is_err(),
        ),
        (
            "embedded_u64",
            embedded_lattice_point_u64(1, 3, &[], &mut []).is_err(),
        ),
        ("halton", halton_point::<f64>(3, &mut []).is_err()),
        (
            "halton_points",
            halton_points::<f64>(3, 2, &mut [0.0; 3]).is_err(),
        ),
        (
            "hammersley",
            hammersley_point::<f64>(1, 3, &mut []).is_err(),
        ),
        ("sobol", sobol_point::<f64>(3, &mut []).is_err()),
        ("sobol_u64", sobol_point_u64(3, &mut []).is_err()),
        (
            "owen_sobol",
            owen_sobol_point::<f64>(3, 1, &mut []).is_err(),
        ),
        (
            "scrambled_halton",
            scrambled_halton_point::<f64>(3, 1, &mut []).is_err(),
        ),
        ("batch", batch_lengths()),
    ] {
        assert!(result, "{name}: no error");
    }
    let table = SobolTable::<3>::new(3).unwrap();
    assert!(sobol_point_with::<f64, 3>(&table, 1, &mut [0.0; 4]).is_err());
    assert!(sobol_point_u64_with(&table, 1, &mut []).is_err());
    assert!(sobol_points_with::<f64, 3>(&table, 1, 2, &mut [0.0; 5]).is_err());
}

fn batch_lengths() -> bool {
    let p = [0.5_f64; 4];
    let sets: [&[f64]; 2] = [&p, &p];
    l2_star_discrepancy_squared_batch(&sets, &[2], &mut [Ok(0.0); 2]).is_err()
        && centered_discrepancy_squared_batch(&sets, &[2, 2], &mut [Ok(0.0); 1]).is_err()
        && wrap_around_discrepancy_squared_batch(&sets, &[], &mut []).is_err()
}
