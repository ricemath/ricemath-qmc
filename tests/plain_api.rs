//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_qmc::batch::*;
use ricemath_qmc::discrepancy::*;
use ricemath_qmc::discrepancy_periodic::*;
use ricemath_qmc::lattice::*;
use ricemath_qmc::owen_sobol::*;
use ricemath_qmc::permuted::*;
use ricemath_qmc::sobol::*;
use ricemath_qmc::sobol_table::SobolTable;
use ricemath_qmc::*;
use std::collections::BTreeMap;

// not here: batch_kernel: the text names the kernel of the machine, so it differs between machines
// not here: sobol_table_init: C name of SobolTable::new
// not here: error_kind: C only
// not here: error_kind_name: C only
// not here: version: C only, VERSION changes with each release

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

const P: [f64; 6] = [0.137, 0.862, 0.4491, 0.7203, 0.9317, 0.0589];
const Q: [f32; 6] = [0.137, 0.862, 0.4491, 0.7203, 0.9317, 0.0589];
const G: [u64; 3] = [1, 7, 11];

fn radical_calls() -> Vec<(&'static str, String)> {
    pins! {
        radical_inverse::<f64>(1_234_567, 7);
        radical_inverse::<f32>(1_234_567, 7);
        radical_inverse::<f64>(99_991, 2);
        radical_inverse_exact(1_234_567, 7);
        radical_inverse_exact(u64::MAX, 3);
        van_der_corput::<f64>(1_234_567);
        van_der_corput::<f32>(1_234_567);
        van_der_corput::<f64>(u64::MAX);
        unit_from_u64::<f64>(0x9E37_79B9_7F4A_7C15);
        unit_from_u64::<f32>(0x9E37_79B9_7F4A_7C15);
        nth_prime(0);
        nth_prime(999);
        nth_prime(1000);
        mix64(0x1234_5678_9ABC_DEF1);
        dimension_seed(0xDEAD_BEEF_1357_9BDF, 17);
        owen_scramble_u64(0x1357_9BDF_0246_8ACE, 4242);
        owen_van_der_corput::<f64>(12_345, 777);
        owen_van_der_corput::<f32>(12_345, 777);
        scrambled_radical_inverse::<f64>(12_345, 5, 31_337);
        scrambled_radical_inverse::<f32>(12_345, 5, 31_337);
        permuted_radical_inverse::<f64>(12_345, 5, 31_337);
        permuted_radical_inverse::<f32>(12_345, 5, 31_337);
        scrambled_radical_inverse::<f64>(1, 1, 3);
    }
    .to_vec()
}

fn halton_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0f64; 5], |out| halton_point(98_765, out));
        with(&[0.0f32; 5], |out| halton_point(98_765, out));
        with(&[0.0f64; 4], |out| scrambled_halton_point(4321, 99, out));
        with(&[0.0f32; 4], |out| scrambled_halton_point(4321, 99, out));
        with(&[0.0f64; 4], |out| permuted_halton_point(4321, 99, out));
        with(&[0.0f32; 4], |out| permuted_halton_point(4321, 99, out));
        with(&[0.0f64; 4], |out| leaped_halton_point(4321, 5, out));
        with(&[0.0f32; 4], |out| leaped_halton_point(4321, 5, out));
        with(&[0.0f64; 6], |out| halton_points(77, 3, out));
        with(&[0.0f32; 6], |out| halton_points(77, 3, out));
        with(&[0.0f64; 3], |out| hammersley_point(37, 101, out));
        with(&[0.0f32; 3], |out| hammersley_point(37, 101, out));
    }
    .to_vec()
}

fn sobol_calls() -> Vec<(&'static str, String)> {
    let table: SobolTable<4> = SobolTable::new(4).unwrap();
    pins! {
        with(&[0u64; 5], |out| sobol_point_u64(123_457, out));
        with(&[0.0f64; 5], |out| sobol_point(123_457, out));
        with(&[0.0f32; 5], |out| sobol_point(123_457, out));
        with(&[0u64; 5], |out| interlaced_sobol_point_u64(123_457, 2, out));
        with(&[0.0f64; 5], |out| interlaced_sobol_point(123_457, 2, out));
        with(&[0.0f32; 5], |out| interlaced_sobol_point(123_457, 2, out));
        with(&[0u64; 4], |out| sobol_point_u64_with(&table, 5551, out));
        with(&[0.0f64; 4], |out| sobol_point_with(&table, 5551, out));
        with(&[0.0f32; 4], |out| sobol_point_with(&table, 5551, out));
        with(&[0.0f64; 12], |out| sobol_points_with(&table, 9, 3, out));
        with(&[0.0f32; 12], |out| sobol_points_with(&table, 9, 3, out));
        SobolTable::<4>::new(4).is_ok();
        SobolTable::<4>::new(5).is_ok();
        with(&[0.0f64; 5], |out| owen_sobol_point(777, 4242, out));
        with(&[0.0f32; 5], |out| owen_sobol_point(777, 4242, out));
        with(&[0.0f64; 5], |out| digital_shift_sobol_point(777, 4242, out));
        with(&[0.0f32; 5], |out| digital_shift_sobol_point(777, 4242, out));
        with(&[0u64; 5], |out| lms_sobol_point_u64(777, 4242, out));
        with(&[0.0f64; 5], |out| lms_sobol_point(777, 4242, out));
        with(&[0.0f32; 5], |out| lms_sobol_point(777, 4242, out));
    }
    .to_vec()
}

fn lattice_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0u64; 3], |out| korobov_generator(1571, 1021, out));
        with(&[0.0f64; 3], |out| lattice_point(37, 1021, &G, out));
        with(&[0.0f32; 3], |out| lattice_point(37, 1021, &G, out));
        with(&[0.0f64; 3], |out| shifted_lattice_point(37, 1021, &G, &[0.3141, 0.5926, 0.5358], out));
        with(&[0.0f32; 3], |out| shifted_lattice_point(37, 1021, &G, &[0.3141f32, 0.5926, 0.5358], out));
        lattice_criterion(127, &[1, 29, 53], &[0.7, 0.3, 0.55]);
        lattice_criterion(127, &[1, 29, 53], &[0.7f32, 0.3, 0.55]);
        with(&[0u64; 3], |out| cbc_generator(127, &[0.7, 0.3, 0.55], out, &mut [0.0f64; 127]));
        with(&[0u64; 3], |out| cbc_generator(127, &[0.7f32, 0.3, 0.55], out, &mut [0.0f32; 127]));
        with(&[0.0f64; 3], |out| embedded_lattice_point(5, 4, &G, out));
        with(&[0.0f32; 3], |out| embedded_lattice_point(5, 4, &G, out));
        with(&[0u64; 3], |out| embedded_lattice_point_u64(5, 4, &G, out));
    }
    .to_vec()
}

fn discrepancy_calls() -> Vec<(&'static str, String)> {
    let r: Vec<&[f64]> = vec![&P[..], &P[..4]];
    let rd = [3usize, 2];
    pins! {
        l2_star_discrepancy_squared(&P, 2);
        l2_star_discrepancy_squared(&Q, 2);
        centered_discrepancy_squared(&P, 3);
        centered_discrepancy_squared(&Q, 3);
        wrap_around_discrepancy_squared(&P, 2);
        wrap_around_discrepancy_squared(&Q, 2);
        mixture_discrepancy_squared(&P, 3);
        mixture_discrepancy_squared(&Q, 3);
        weighted_l2_star_discrepancy_squared(&P, 2, &[0.6, 0.35]);
        weighted_l2_star_discrepancy_squared(&Q, 2, &[0.6f32, 0.35]);
        weighted_centered_discrepancy_squared(&P, 2, &[0.6, 0.35]);
        weighted_centered_discrepancy_squared(&Q, 2, &[0.6f32, 0.35]);
        symmetric_discrepancy_squared(&P, 2);
        symmetric_discrepancy_squared(&Q, 2);
        unanchored_discrepancy_squared(&P, 2);
        unanchored_discrepancy_squared(&Q, 2);
        with(&[0.0f64; 5], |w| star_discrepancy_1d(&[0.137, 0.862, 0.4491, 0.7203, 0.9317], w));
        with(&[0.0f32; 5], |w| star_discrepancy_1d(&[0.137f32, 0.862, 0.4491, 0.7203, 0.9317], w));
        with(&[0.0f64; 6], |w| star_discrepancy_2d(&P, w));
        with(&[0.0f32; 6], |w| star_discrepancy_2d(&Q, w));
        with(&[Ok(0.0f64), Ok(0.0)], |out| l2_star_discrepancy_squared_batch(&r, &rd, out));
        with(&[Ok(0.0f64), Ok(0.0)], |out| centered_discrepancy_squared_batch(&r, &rd, out));
        with(&[Ok(0.0f64), Ok(0.0)], |out| wrap_around_discrepancy_squared_batch(&r, &rd, out));
        with(&[Ok(0.0f64), Ok(0.0)], |out| mixture_discrepancy_squared_batch(&r, &rd, out));
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        radical_calls(),
        halton_calls(),
        sobol_calls(),
        lattice_calls(),
        discrepancy_calls(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}
