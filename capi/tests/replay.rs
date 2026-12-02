//! Replay every fixture call across the C boundary against the core API.
use ricemath_qmc::{self as q, Error};
use ricemath_qmc_capi::*;
use std::collections::{BTreeMap, BTreeSet};
type Row = BTreeMap<&'static str, &'static str>;
fn rows(text: &'static str) -> Vec<Row> {
    let mut lines = text.lines().filter(|s| !s.starts_with('#'));
    let names: Vec<_> = lines.next().unwrap().split('\t').collect();
    lines
        .map(|s| names.iter().copied().zip(s.split('\t')).collect())
        .collect()
}
fn integer(r: &Row, key: &str) -> u64 {
    r.get(key)
        .filter(|v| **v != "-")
        .map_or(0, |v| v.parse::<u64>().unwrap())
}
fn size(r: &Row, key: &str) -> usize {
    usize::try_from(integer(r, key)).unwrap()
}
fn calls(text: &'static str) -> Vec<Row> {
    let mut previous = Vec::new();
    rows(text)
        .into_iter()
        .filter(|r| {
            let key: Vec<_> = ["function", "case", "n", "dim", "a", "b"]
                .iter()
                .map(|k| r[*k])
                .collect();
            let first = key != previous || r["j"] == "0" || r["j"] == "-";
            previous = key;
            first
        })
        .collect()
}
trait Value: Copy {
    fn marker() -> Self;
    fn bits(self) -> (u128, u128);
}
macro_rules! value {
    ($t:ty, $marker:expr, $v:ident, $bits:expr) => {
        impl Value for $t {
            fn marker() -> Self {
                $marker
            }
            fn bits(self) -> (u128, u128) {
                let $v = self;
                ($bits, 0)
            }
        }
    };
}
value!(
    f64,
    f64::from_bits(0x7ff8_a5a5_a5a5_a5a5),
    v,
    u128::from(v.to_bits())
);
value!(f32, f32::from_bits(0x7fc0_a5a5), v, u128::from(v.to_bits()));
value!(u64, 0xa5a5_a5a5_a5a5_a5a5, v, u128::from(v));
value!(u32, 0xa5a5_a5a5, v, u128::from(v));
impl Value for RmQmcFraction {
    fn marker() -> Self {
        fraction_of((u128::MAX / 3 * 2, u128::MAX / 3 * 2))
    }
    fn bits(self) -> (u128, u128) {
        fraction_value(&self)
    }
}
fn detail(fill: u8) -> RmQmcErrorDetail {
    RmQmcErrorDetail {
        code: i32::from(fill),
        set: u32::from(fill),
        expected: u64::from(fill),
        found: u64::from(fill),
        index: u64::from(fill),
        expected_value: f64::from(fill),
        found_value: f64::from(fill),
        field: [core::ffi::c_char::try_from(fill).unwrap(); 32],
        reason: [core::ffi::c_char::try_from(fill).unwrap(); 128],
    }
}
trait ResultOf<T> {
    fn result(self) -> Result<T, Error>;
}
impl<T> ResultOf<T> for T {
    fn result(self) -> Result<T, Error> {
        Ok(self)
    }
}
impl<T> ResultOf<T> for Result<T, Error> {
    fn result(self) -> Result<T, Error> {
        self
    }
}
fn check<T: Value>(
    r: &Row,
    inputs: &[&str],
    core: Result<Vec<T>, Error>,
    len: usize,
    mut c: impl FnMut(&mut [T], *mut RmQmcErrorDetail) -> i32,
    failures: &mut Vec<String>,
) {
    let mut out = vec![T::marker(); len];
    let mut d = detail(91);
    let code = c(&mut out, &mut d);
    let error = r.get("error").copied().unwrap_or("-");
    let valid = match core {
        Ok(expected) => {
            code == 0
                && d == detail(0)
                && error == "-"
                && out
                    .iter()
                    .map(|v| v.bits())
                    .eq(expected.iter().map(|v| v.bits()))
        }
        Err(e) => {
            let expected = error_code(&e, inputs);
            let fixture = error.split_once(':').map(|(kind, name)| {
                let kind = match kind {
                    "invalid" => 1,
                    "length" => 2,
                    _ => -1,
                };
                kind + inputs
                    .iter()
                    .position(|s| *s == name)
                    .map_or(0, |i| i32::try_from((i + 1) * 256).unwrap())
            });
            let preserved = out.iter().all(|v| v.bits() == T::marker().bits());
            let mut retry = vec![T::marker(); len];
            let retry_code = c(&mut retry, core::ptr::null_mut());
            code == expected
                && fixture == Some(code)
                && d == fault_of(&e, inputs).detail()
                && preserved
                && retry_code == code
                && retry.iter().all(|v| v.bits() == T::marker().bits())
        }
    };
    if !valid {
        failures.push(format!("{r:?}: code={code}, detail={d:?}"));
    }
}
macro_rules! scalar {
    ($r:ident, $f:ident, $t:ty, $module:ident::$fun:ident $(::<$generic:ty>)?, $c:expr, ($($name:ident = $arg:expr),*)) => {
        if $r["function"] == stringify!($fun) {
            let result = ResultOf::result(q::$module::$fun$(::<$generic>)?($($arg),*)).map(|v| vec![v]);
            check::<$t>($r, &[$(stringify!($name),)* "out"], result, 1, |o, d| {
                // SAFETY: outputs and detail are exclusive aligned live storage.
                unsafe { ($c)($($arg,)* o.as_mut_ptr(), d) }
            }, $f);
            return;
        }
    };
}
macro_rules! point {
    ($r:ident, $f:ident, $t:ty, $module:ident::$fun:ident, $c:expr, $len:expr, ($($name:ident = $arg:expr),*)) => {
        if $r["function"] == stringify!($fun) {
            let mut out = vec![<$t>::marker(); $len];
            let result = q::$module::$fun($($arg,)* &mut out).map(|()| out);
            check($r, &[$(stringify!($name),)* "out", "out_len"], result, $len, |o, d| {
                // SAFETY: outputs and detail are exclusive aligned live storage.
                unsafe { ($c)($($arg,)* o.as_mut_ptr(), o.len(), d) }
            }, $f);
            return;
        }
    };
}
macro_rules! slices {
    ($r:ident, $f:ident, $t:ty, $module:ident::$fun:ident, $c:expr, ($($arg:expr),*), ($($carg:expr),*), $inputs:expr) => {
        if $r["function"] == stringify!($fun) {
            let mut out = vec![<$t>::marker(); size($r, "dim")];
            let result = q::$module::$fun($($arg,)* &mut out).map(|()| out);
            check($r, $inputs, result, size($r, "dim"), |o, d| {
                // SAFETY: inputs are live readable slices, outputs and detail are exclusive.
                unsafe { ($c)($($carg,)* o.as_mut_ptr(), o.len(), d) }
            }, $f);
            return;
        }
    };
}
macro_rules! disc {
    ($r:ident, $f:ident, $t:ty, $module:ident::$fun:ident, $c:expr, $p:ident) => {
        if $r["function"] == stringify!($fun) {
            check::<$t>(
                $r,
                &["points", "points_len", "dim", "out"],
                q::$module::$fun(&$p, size($r, "dim")).map(|v| vec![v]),
                1,
                |o, d| {
                    // SAFETY: input is readable; output and detail are exclusive live storage.
                    unsafe { ($c)($p.as_ptr(), $p.len(), size($r, "dim"), o.as_mut_ptr(), d) }
                },
                $f,
            );
            return;
        }
    };
}
macro_rules! pick64 {
    ($a:ident, $b:ident) => {
        $a
    };
}
macro_rules! pick32 {
    ($a:ident, $b:ident) => {
        $b
    };
}
macro_rules! floats {
    ($run:ident, $t:ty, $pick:ident) => {
        fn $run(r: &Row, f: &mut Vec<String>) {
            let (n, a, b, dim) = (
                integer(r, "n"),
                integer(r, "a"),
                integer(r, "b"),
                size(r, "dim"),
            );
            scalar!(
                r,
                f,
                $t,
                radical::radical_inverse::<$t>,
                $pick!(rm_qmc_radical_inverse, rm_qmc_radical_inverse_f32),
                (n = n, base = u32::try_from(a).unwrap())
            );
            scalar!(
                r,
                f,
                $t,
                radical::van_der_corput::<$t>,
                $pick!(rm_qmc_van_der_corput, rm_qmc_van_der_corput_f32),
                (n = n)
            );
            scalar!(
                r,
                f,
                $t,
                radical::unit_from_u64::<$t>,
                $pick!(rm_qmc_unit_from_u64, rm_qmc_unit_from_u64_f32),
                (x = n)
            );
            scalar!(
                r,
                f,
                $t,
                owen::owen_van_der_corput::<$t>,
                $pick!(rm_qmc_owen_van_der_corput, rm_qmc_owen_van_der_corput_f32),
                (n = n, seed = b)
            );
            scalar!(
                r,
                f,
                $t,
                permuted::scrambled_radical_inverse::<$t>,
                $pick!(
                    rm_qmc_scrambled_radical_inverse,
                    rm_qmc_scrambled_radical_inverse_f32
                ),
                (n = n, base = u32::try_from(a).unwrap(), seed = b)
            );
            point!(
                r,
                f,
                $t,
                halton::halton_point,
                $pick!(rm_qmc_halton_point, rm_qmc_halton_point_f32),
                dim,
                (n = n)
            );
            point!(
                r,
                f,
                $t,
                permuted::scrambled_halton_point,
                $pick!(
                    rm_qmc_scrambled_halton_point,
                    rm_qmc_scrambled_halton_point_f32
                ),
                dim,
                (n = n, seed = b)
            );
            point!(
                r,
                f,
                $t,
                permuted::leaped_halton_point,
                $pick!(rm_qmc_leaped_halton_point, rm_qmc_leaped_halton_point_f32),
                dim,
                (n = n, leap = a)
            );
            point!(
                r,
                f,
                $t,
                owen_sobol::owen_sobol_point,
                $pick!(rm_qmc_owen_sobol_point, rm_qmc_owen_sobol_point_f32),
                dim,
                (n = n, seed = b)
            );
            point!(
                r,
                f,
                $t,
                sobol::sobol_point,
                $pick!(rm_qmc_sobol_point, rm_qmc_sobol_point_f32),
                dim,
                (n = n)
            );
            point!(
                r,
                f,
                $t,
                batch::hammersley_point,
                $pick!(rm_qmc_hammersley_point, rm_qmc_hammersley_point_f32),
                dim,
                (i = n, n_points = a)
            );
            point!(
                r,
                f,
                $t,
                batch::halton_points,
                $pick!(rm_qmc_halton_points, rm_qmc_halton_points_f32),
                usize::try_from(a).unwrap(),
                (start = n, dim = dim)
            );
            let cases = rows(include_str!("../../tests/fixtures/cases.tsv"));
            let case = cases.iter().find(|c| Some(&c["case"]) == r.get("case"));
            let g: Vec<u64> = case.map_or_else(Vec::new, |c| {
                c["generator"]
                    .split(',')
                    .map(|v| v.parse::<u64>().unwrap())
                    .collect()
            });
            let s: Vec<$t> = case
                .filter(|c| c["shift"] != "-")
                .map_or_else(Vec::new, |c| {
                    c["shift"]
                        .split(',')
                        .map(|v| v.parse::<$t>().unwrap())
                        .collect()
                });
            slices!(
                r,
                f,
                $t,
                lattice::lattice_point,
                $pick!(rm_qmc_lattice_point, rm_qmc_lattice_point_f32),
                (n, a, &g),
                (n, a, g.as_ptr(), g.len()),
                &[
                    "n",
                    "n_points",
                    "generator",
                    "generator_len",
                    "out",
                    "out_len"
                ]
            );
            slices!(
                r,
                f,
                $t,
                lattice::shifted_lattice_point,
                $pick!(
                    rm_qmc_shifted_lattice_point,
                    rm_qmc_shifted_lattice_point_f32
                ),
                (n, a, &g, &s),
                (n, a, g.as_ptr(), g.len(), s.as_ptr(), s.len()),
                &[
                    "n",
                    "n_points",
                    "generator",
                    "generator_len",
                    "shift",
                    "shift_len",
                    "out",
                    "out_len"
                ]
            );
            let p: Vec<$t> = rows(include_str!("../../tests/fixtures/sets.tsv"))
                .iter()
                .filter(|p| Some(&p["set"]) == r.get("set"))
                .flat_map(|p| p["point"].split(',').map(|v| v.parse::<$t>().unwrap()))
                .collect();
            disc!(
                r,
                f,
                $t,
                discrepancy::l2_star_discrepancy_squared,
                $pick!(
                    rm_qmc_l2_star_discrepancy_squared,
                    rm_qmc_l2_star_discrepancy_squared_f32
                ),
                p
            );
            disc!(
                r,
                f,
                $t,
                discrepancy::centered_discrepancy_squared,
                $pick!(
                    rm_qmc_centered_discrepancy_squared,
                    rm_qmc_centered_discrepancy_squared_f32
                ),
                p
            );
            disc!(
                r,
                f,
                $t,
                discrepancy_periodic::wrap_around_discrepancy_squared,
                $pick!(
                    rm_qmc_wrap_around_discrepancy_squared,
                    rm_qmc_wrap_around_discrepancy_squared_f32
                ),
                p
            );
            disc!(
                r,
                f,
                $t,
                discrepancy_periodic::mixture_discrepancy_squared,
                $pick!(
                    rm_qmc_mixture_discrepancy_squared,
                    rm_qmc_mixture_discrepancy_squared_f32
                ),
                p
            );
            panic!("unknown function: {r:?}");
        }
    };
}
floats!(float64, f64, pick64);
floats!(float32, f32, pick32);
fn integers(r: &Row, f: &mut Vec<String>) {
    let (n, a, b) = (integer(r, "n"), integer(r, "a"), integer(r, "b"));
    scalar!(r, f, u64, hash::mix64, rm_qmc_mix64, (x = n));
    scalar!(
        r,
        f,
        u64,
        hash::dimension_seed,
        rm_qmc_dimension_seed,
        (seed = n, j = usize::try_from(a).unwrap())
    );
    scalar!(
        r,
        f,
        u64,
        owen::owen_scramble_u64,
        rm_qmc_owen_scramble_u64,
        (x = n, seed = b)
    );
    scalar!(
        r,
        f,
        u32,
        halton::nth_prime,
        rm_qmc_nth_prime,
        (j = usize::try_from(n).unwrap())
    );
    point!(
        r,
        f,
        u64,
        sobol::sobol_point_u64,
        rm_qmc_sobol_point_u64,
        size(r, "dim"),
        (n = n)
    );
    point!(
        r,
        f,
        u64,
        lattice::korobov_generator,
        rm_qmc_korobov_generator,
        size(r, "dim"),
        (a = a, n_points = b)
    );
    if r["function"] == "radical_inverse_exact" {
        check(
            r,
            &["n", "base", "out"],
            q::radical::radical_inverse_exact(n, u32::try_from(a).unwrap())
                .map(|v| vec![fraction_of(v)]),
            1,
            |o, d| {
                // SAFETY: fraction and detail have exclusive aligned storage.
                unsafe {
                    rm_qmc_radical_inverse_exact(n, u32::try_from(a).unwrap(), o.as_mut_ptr(), d)
                }
            },
            f,
        );
    } else {
        panic!("unknown function: {r:?}");
    }
}
macro_rules! table_check {
    ($r:ident, $f:ident, $table:ident, $t:ty, $core:ident, $c:ident, ($($name:ident = $arg:expr),*)) => {{
        let mut out = vec![<$t>::marker(); size($r, "dim")];
        let result = q::sobol::$core(integer($r, "n"), &mut out).map(|()| out);
        check($r, &["table", $(stringify!($name),)* "out", "out_len"], result, size($r, "dim"), |o, d| {
            // SAFETY: table is initialized and immutable; output and detail are exclusive.
            unsafe { $c(&$table, $($arg,)* o.as_mut_ptr(), o.len(), d) }
        }, $f);
    }};
}
fn tables(r: &Row, file: &str, batch: bool, f: &mut Vec<String>) -> usize {
    let dim = size(r, "dim");
    let mut table = Box::<RmQmcSobolTable>::new_uninit();
    let mut d = detail(91);
    // SAFETY: the allocation holds aligned exclusive table storage and d is separate.
    let code = unsafe { rm_qmc_sobol_table_init(dim, table.as_mut_ptr(), &mut d) };
    if code != 0 || d != detail(0) {
        f.push(format!("table init {r:?}: {code}, {d:?}"));
        return 1;
    }
    // SAFETY: the successful initializer wrote the entire table.
    let table = unsafe { table.assume_init() };
    let table = *table;
    let n = integer(r, "n");
    match file {
        "integers.tsv" => table_check!(
            r,
            f,
            table,
            u64,
            sobol_point_u64,
            rm_qmc_sobol_point_u64_with,
            (n = n)
        ),
        "points.tsv" => {
            table_check!(
                r,
                f,
                table,
                f64,
                sobol_point,
                rm_qmc_sobol_point_with,
                (n = n)
            );
            if batch {
                table_check!(
                    r,
                    f,
                    table,
                    f64,
                    sobol_point,
                    rm_qmc_sobol_points_with,
                    (start = n, count = 1)
                );
            }
        }
        "points_f32.tsv" => {
            table_check!(
                r,
                f,
                table,
                f32,
                sobol_point,
                rm_qmc_sobol_point_with_f32,
                (n = n)
            );
            if batch {
                table_check!(
                    r,
                    f,
                    table,
                    f32,
                    sobol_point,
                    rm_qmc_sobol_points_with_f32,
                    (start = n, count = 1)
                );
            }
        }
        _ => panic!("unexpected table file"),
    }
    2 + usize::from(batch && file != "integers.tsv")
}
#[test]
fn replay() {
    type Replay = fn(&Row, &mut Vec<String>);
    let files: [(&str, &str, usize, usize, usize, Replay); 5] = [
        (
            "points.tsv",
            include_str!("../../tests/fixtures/points.tsv"),
            1361,
            29,
            14,
            float64,
        ),
        (
            "points_f32.tsv",
            include_str!("../../tests/fixtures/points_f32.tsv"),
            1361,
            29,
            14,
            float32,
        ),
        (
            "integers.tsv",
            include_str!("../../tests/fixtures/integers.tsv"),
            461,
            6,
            7,
            integers,
        ),
        (
            "discrepancy.tsv",
            include_str!("../../tests/fixtures/discrepancy.tsv"),
            48,
            0,
            4,
            float64,
        ),
        (
            "discrepancy_f32.tsv",
            include_str!("../../tests/fixtures/discrepancy_f32.tsv"),
            48,
            0,
            4,
            float32,
        ),
    ];
    let mut failures = Vec::new();
    let mut table_calls = 0;
    for (name, text, count, errors, functions, run) in files {
        let groups = if name.starts_with("discrepancy") {
            rows(text)
        } else {
            calls(text)
        };
        let mut minima = BTreeMap::new();
        for r in groups
            .iter()
            .filter(|r| r["function"] == "sobol_point" && r["error"] == "-" && size(r, "dim") <= 64)
        {
            minima
                .entry(size(r, "dim"))
                .and_modify(|v: &mut u64| *v = (*v).min(integer(r, "n")))
                .or_insert(integer(r, "n"));
        }
        let mut batch_dims = BTreeSet::new();
        for r in &groups {
            let before = failures.len();
            run(r, &mut failures);
            if failures.len() > before {
                let last = failures.last_mut().unwrap();
                *last = format!("{name}: {last}");
            }
            if matches!(r["function"], "sobol_point" | "sobol_point_u64")
                && r["error"] == "-"
                && size(r, "dim") <= 64
            {
                let batch = minima.get(&size(r, "dim")) == Some(&integer(r, "n"))
                    && batch_dims.insert(size(r, "dim"));
                table_calls += tables(r, name, batch, &mut failures);
            }
        }
        let actual_errors = groups
            .iter()
            .filter(|r| r.get("error").is_some_and(|e| *e != "-"))
            .count();
        let names: BTreeSet<_> = groups.iter().map(|r| r["function"]).collect();
        assert_eq!(
            (groups.len(), actual_errors, names.len()),
            (count, errors, functions),
            "{name}"
        );
        eprintln!(
            "{name}: {} calls, {actual_errors} errors; functions: {names:?}",
            groups.len()
        );
    }
    eprintln!("Sobol table calls: {table_calls}");
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
