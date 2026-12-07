//! Replay every fixture call across the C boundary against the core API.
#[cfg(test)]
mod tests {
    use ricemath_qmc::{self as q, Error};
    use ricemath_qmc_capi::*;
    use std::collections::{BTreeMap, BTreeSet};
    type Row<'a> = BTreeMap<&'a str, &'a str>;
    #[test]
    fn given_fresh_inputs_when_c_exports_run_then_native_bits_agree() {
        let mut state = 0x8d26_4bc1_709e_f305_u64;
        let mut failures = Vec::new();
        for _ in 0..100 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let n = state.to_string();
            let seed = state.rotate_left(23).to_string();
            for function in [
                "radical_inverse",
                "scrambled_radical_inverse",
                "permuted_radical_inverse",
                "halton_point",
                "scrambled_halton_point",
                "owen_sobol_point",
                "sobol_point",
                "permuted_halton_point",
                "digital_shift_sobol_point",
                "lms_sobol_point",
            ] {
                let row: Row<'_> = [
                    ("function", function),
                    ("n", n.as_str()),
                    ("a", "3"),
                    ("b", seed.as_str()),
                    ("dim", "4"),
                ]
                .into_iter()
                .collect();
                float64(&row, &mut failures);
                float32(&row, &mut failures);
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }

    #[test]
    fn given_ten_bad_calls_when_c_runs_then_details_and_outputs_survive() {
        let mut failures = Vec::new();
        for (function, a, dim) in [
            ("radical_inverse", "0", "1"),
            ("radical_inverse", "1", "1"),
            ("scrambled_radical_inverse", "1", "1"),
            ("permuted_radical_inverse", "1", "1"),
            ("halton_point", "3", "0"),
            ("halton_point", "3", "1001"),
            ("sobol_point", "3", "0"),
            ("owen_sobol_point", "3", "0"),
            ("leaped_halton_point", "0", "1"),
            ("hammersley_point", "0", "1"),
        ] {
            let row: Row<'_> = [
                ("function", function),
                ("n", "7"),
                ("a", a),
                ("b", "17"),
                ("dim", dim),
            ]
            .into_iter()
            .collect();
            float64(&row, &mut failures);
            float32(&row, &mut failures);
        }
        assert!(failures.is_empty(), "{failures:?}");
    }

    fn rows(text: &'static str) -> Vec<Row<'static>> {
        let mut lines = text.lines().filter(|s| !s.starts_with('#'));
        let names: Vec<_> = lines.next().unwrap().split('\t').collect();
        lines
            .map(|s| names.iter().copied().zip(s.split('\t')).collect())
            .collect()
    }
    fn list<T: core::str::FromStr>(s: &str) -> Vec<T>
    where
        T::Err: core::fmt::Debug,
    {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }
    fn integer(r: &Row<'_>, key: &str) -> u64 {
        r.get(key)
            .filter(|v| **v != "-")
            .map_or(0, |v| v.parse::<u64>().unwrap())
    }
    fn size(r: &Row<'_>, key: &str) -> usize {
        usize::try_from(integer(r, key)).unwrap()
    }
    trait Value: Copy {
        const MARKER: Self;
        fn bits(self) -> (u128, u128);
    }
    macro_rules! value {
        ($t:ty, $marker:expr, $v:ident, $bits:expr) => {
            impl Value for $t {
                const MARKER: Self = $marker;
                fn bits(self) -> (u128, u128) {
                    let $v = self;
                    $bits
                }
            }
        };
    }
    value! { f64, f64::from_bits(0x7ff8_a5a5_a5a5_a5a5), v, (u128::from(v.to_bits()), 0) }
    value! { f32, f32::from_bits(0x7fc0_a5a5), v, (u128::from(v.to_bits()), 0) }
    value! { u64, 0xa5a5_a5a5_a5a5_a5a5, v, (u128::from(v), 0) }
    value! { u32, 0xa5a5_a5a5, v, (u128::from(v), 0) }
    value! { RmQmcFraction, RmQmcFraction { num_lo: 0xa5a5_a5a5_a5a5_a5a5, num_hi: 0xa5a5_a5a5_a5a5_a5a5, den_lo: 0xa5a5_a5a5_a5a5_a5a5, den_hi: 0xa5a5_a5a5_a5a5_a5a5 }, v, fraction_value(&v) }
    fn detail(fill: u8) -> RmQmcErrorDetail {
        macro_rules! fields { ($($field:ident),*) => {
            RmQmcErrorDetail { $($field: fill.into(),)* field: [core::ffi::c_char::try_from(fill).unwrap(); 32], reason: [core::ffi::c_char::try_from(fill).unwrap(); 128] }
        }; }
        fields! { code, set, expected, found, index, expected_value, found_value }
    }
    fn keys<T: Value>(v: &[T]) -> Vec<(u128, u128)> {
        v.iter().map(|v| v.bits()).collect()
    }
    fn check<T: Value>(
        r: &Row<'_>,
        inputs: &[&str],
        reference: Result<Vec<T>, Error>,
        len: usize,
        mut c: impl FnMut(&mut [T], *mut RmQmcErrorDetail) -> i32,
        failures: &mut Vec<String>,
    ) {
        let (mut out, mut d) = (vec![T::MARKER; len], detail(91));
        let code = c(&mut out, &raw mut d);
        let error = r.get("error").copied().unwrap_or("-");
        let (expected, status, expected_detail) = match reference {
            Ok(v) => (v, 0, detail(0)),
            Err(e) => (
                vec![T::MARKER; len],
                error_code(&e, inputs),
                fault_of(&e, inputs).detail(),
            ),
        };
        let fixture = error.split_once(':').map_or(0, |(kind, name)| {
            assert!(matches!(kind, "invalid" | "length"));
            let kind = 1 + i32::from(kind == "length");
            let position = inputs.iter().position(|s| *s == name).unwrap();
            kind + i32::try_from((position + 1) * 256).unwrap()
        });
        let mut valid = code == status
            && (code == fixture || !r.contains_key("error"))
            && d == expected_detail
            && keys(&out) == keys(&expected);
        if status != 0 {
            let mut retry = vec![T::MARKER; len];
            valid &=
                c(&mut retry, core::ptr::null_mut()) == code && keys(&retry) == keys(&expected);
        }
        if !valid {
            failures.push(format!("{r:?}: code={code}, detail={d:?}"));
        }
    }
    macro_rules! scalar {
    ($r:ident, $f:ident, $t:ty, $module:ident::$fun:ident $(::<$generic:ty>)? [$wrap:path] $(=> $convert:ident)?, $c:expr, ($($name:ident = $arg:expr),*)) => {
        if $r["function"] == stringify!($fun) {
            let result: Result<_, Error> = $wrap(q::$module::$fun$(::<$generic>)?($($arg),*));
            let result = result.map(|v| vec![$($convert)?(v)]);
            check($r, &[$(stringify!($name),)* "out"], result, 1, |o, d| {
                // SAFETY: outputs and detail are exclusive aligned live storage.
                unsafe { ($c)($($arg,)* o.as_mut_ptr(), d) }
            }, $f);
            return;
        }
    };
}
    macro_rules! point {
        ($r:ident, $f:ident, $t:ty, $module:ident::$fun:ident, $c:expr, $len:expr, ($($name:ident = $arg:expr),*)) => {
            slices!($r, $f, $t, $module::$fun, $c, $len, ($($arg),*), ($($arg),*), &[$(stringify!($name),)* "out", "out_len"]);
        };
    }
    macro_rules! slices {
    ($r:ident, $f:ident, $t:ty, $module:ident::$fun:ident, $c:expr, $len:expr, ($($arg:expr),*), ($($carg:expr),*), $inputs:expr) => {
        if $r["function"] == stringify!($fun) {
            let mut out = vec![<$t>::MARKER; $len];
            let result = q::$module::$fun($($arg,)* &mut out).map(|()| out);
            check($r, $inputs, result, $len, |o, d| {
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
                check(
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
    macro_rules! pick {
        (f64, $a:ident, $b:ident) => {
            $a
        };
        (f32, $a:ident, $b:ident) => {
            $b
        };
    }
    macro_rules! floats {
    ($run:ident, $t:ident) => {
        fn $run(r: &Row<'_>, f: &mut Vec<String>) {
            let (n, a, b) = (integer(r, "n"), integer(r, "a"), integer(r, "b"));
            let dim = size(r, "dim");
            scalar! { r, f, $t, radical::radical_inverse::<$t> [core::convert::identity], pick!($t, rm_qmc_radical_inverse, rm_qmc_radical_inverse_f32), (n = n, base = u32::try_from(a).unwrap()) };
            scalar! { r, f, $t, radical::van_der_corput::<$t> [Ok], pick!($t, rm_qmc_van_der_corput, rm_qmc_van_der_corput_f32), (n = n) };
            scalar! { r, f, $t, radical::unit_from_u64::<$t> [Ok], pick!($t, rm_qmc_unit_from_u64, rm_qmc_unit_from_u64_f32), (x = n) };
            scalar! { r, f, $t, owen::owen_van_der_corput::<$t> [Ok], pick!($t, rm_qmc_owen_van_der_corput, rm_qmc_owen_van_der_corput_f32), (n = n, seed = b) };
            scalar! { r, f, $t, permuted::scrambled_radical_inverse::<$t> [core::convert::identity], pick!($t,  rm_qmc_scrambled_radical_inverse, rm_qmc_scrambled_radical_inverse_f32 ), (n = n, base = u32::try_from(a).unwrap(), seed = b) };
            scalar! { r, f, $t, permuted::permuted_radical_inverse::<$t> [core::convert::identity], pick!($t, rm_qmc_permuted_radical_inverse, rm_qmc_permuted_radical_inverse_f32), (n = n, base = u32::try_from(a).unwrap(), seed = b) };
            point! { r, f, $t, permuted::permuted_halton_point, pick!($t, rm_qmc_permuted_halton_point, rm_qmc_permuted_halton_point_f32), dim, (n = n, seed = b) };
            point! { r, f, $t, owen_sobol::digital_shift_sobol_point, pick!($t, rm_qmc_digital_shift_sobol_point, rm_qmc_digital_shift_sobol_point_f32), dim, (n = n, seed = a) };
            point! { r, f, $t, owen_sobol::lms_sobol_point, pick!($t, rm_qmc_lms_sobol_point, rm_qmc_lms_sobol_point_f32), dim, (n = n, seed = a) };
            point! { r, f, $t, sobol::interlaced_sobol_point, pick!($t, rm_qmc_interlaced_sobol_point, rm_qmc_interlaced_sobol_point_f32), dim, (n = n, alpha = u32::try_from(a).unwrap()) };
            point! { r, f, $t, halton::halton_point, pick!($t, rm_qmc_halton_point, rm_qmc_halton_point_f32), dim, (n = n) };
            point! { r, f, $t, permuted::scrambled_halton_point, pick!($t,  rm_qmc_scrambled_halton_point, rm_qmc_scrambled_halton_point_f32 ), dim, (n = n, seed = b) };
            point! { r, f, $t, permuted::leaped_halton_point, pick!($t, rm_qmc_leaped_halton_point, rm_qmc_leaped_halton_point_f32), dim, (n = n, leap = a) };
            point! { r, f, $t, owen_sobol::owen_sobol_point, pick!($t, rm_qmc_owen_sobol_point, rm_qmc_owen_sobol_point_f32), dim, (n = n, seed = b) };
            point! { r, f, $t, sobol::sobol_point, pick!($t, rm_qmc_sobol_point, rm_qmc_sobol_point_f32), dim, (n = n) };
            point! { r, f, $t, batch::hammersley_point, pick!($t, rm_qmc_hammersley_point, rm_qmc_hammersley_point_f32), dim, (i = n, n_points = a) };
            point! { r, f, $t, batch::halton_points, pick!($t, rm_qmc_halton_points, rm_qmc_halton_points_f32), usize::try_from(a).unwrap(), (start = n, dim = dim) };
            let cases = rows(include_str!("../../tests/fixtures/cases.tsv"));
            let case = cases.iter().find(|c| Some(&c["case"]) == r.get("case"));
            let g: Vec<u64> = case.map_or_else(Vec::new, |c| list(c["generator"]));
            let s: Vec<$t> = case.filter(|c| c["shift"] != "-").map_or_else(Vec::new, |c| list(c["shift"]));
            slices! { r, f, $t, lattice::lattice_point, pick!($t, rm_qmc_lattice_point, rm_qmc_lattice_point_f32), dim, (n, a, &g), (n, a, g.as_ptr(), g.len()), &[ "n", "n_points", "generator", "generator_len", "out", "out_len" ] };
            slices! { r, f, $t, lattice::shifted_lattice_point, pick!($t,  rm_qmc_shifted_lattice_point, rm_qmc_shifted_lattice_point_f32 ), dim, (n, a, &g, &s), (n, a, g.as_ptr(), g.len(), s.as_ptr(), s.len()), &[ "n", "n_points", "generator", "generator_len", "shift", "shift_len", "out", "out_len" ] };
            let p: Vec<$t> = rows(include_str!("../../tests/fixtures/sets.tsv")).iter().filter(|p| Some(&p["set"]) == r.get("set")).flat_map(|p| list::<$t>(p["point"])).collect();
            disc! { r, f, $t, discrepancy::l2_star_discrepancy_squared, pick!($t,  rm_qmc_l2_star_discrepancy_squared, rm_qmc_l2_star_discrepancy_squared_f32 ), p };
            disc! { r, f, $t, discrepancy::centered_discrepancy_squared, pick!($t,  rm_qmc_centered_discrepancy_squared, rm_qmc_centered_discrepancy_squared_f32 ), p };
            disc! { r, f, $t, discrepancy_periodic::wrap_around_discrepancy_squared, pick!($t,  rm_qmc_wrap_around_discrepancy_squared, rm_qmc_wrap_around_discrepancy_squared_f32 ), p };
            disc! { r, f, $t, discrepancy_periodic::mixture_discrepancy_squared, pick!($t,  rm_qmc_mixture_discrepancy_squared, rm_qmc_mixture_discrepancy_squared_f32 ), p };
            panic!("unknown function: {r:?}");
        }
    };
}
    floats!(float64, f64);
    floats!(float32, f32);
    fn integers(r: &Row<'_>, f: &mut Vec<String>) {
        let (n, a, b) = (integer(r, "n"), integer(r, "a"), integer(r, "b"));
        point! { r, f, u64, owen_sobol::lms_sobol_point_u64, rm_qmc_lms_sobol_point_u64, size(r, "dim"), (n = n, seed = a) };
        point! { r, f, u64, sobol::interlaced_sobol_point_u64, rm_qmc_interlaced_sobol_point_u64, size(r, "dim"), (n = n, alpha = u32::try_from(a).unwrap()) };
        scalar! { r, f, u64, hash::mix64 [Ok], rm_qmc_mix64, (x = n) };
        scalar! { r, f, u64, hash::dimension_seed [Ok], rm_qmc_dimension_seed, (seed = n, j = usize::try_from(a).unwrap()) };
        scalar! { r, f, u64, owen::owen_scramble_u64 [Ok], rm_qmc_owen_scramble_u64, (x = n, seed = b) };
        scalar! { r, f, u32, halton::nth_prime [core::convert::identity], rm_qmc_nth_prime, (j = usize::try_from(n).unwrap()) };
        point! { r, f, u64, sobol::sobol_point_u64, rm_qmc_sobol_point_u64, size(r, "dim"), (n = n) };
        point! { r, f, u64, lattice::korobov_generator, rm_qmc_korobov_generator, size(r, "dim"), (a = a, n_points = b) };
        scalar! { r, f, RmQmcFraction, radical::radical_inverse_exact [core::convert::identity] => fraction_of, rm_qmc_radical_inverse_exact, (n = n, base = u32::try_from(a).unwrap()) };
        panic!("unknown function: {r:?}");
    }
    macro_rules! table_check {
    ($r:ident, $f:ident, $table:ident, $t:ty, $core:ident, $c:ident, ($($name:ident = $arg:expr),*)) => {{
        let mut out = vec![<$t>::MARKER; size($r, "dim")];
        let result = q::sobol::$core(integer($r, "n"), &mut out).map(|()| out);
        check($r, &["table", $(stringify!($name),)* "out", "out_len"], result, size($r, "dim"), |o, d| {
            // SAFETY: table is initialized and immutable; output and detail are exclusive.
            unsafe { $c(&$table, $($arg,)* o.as_mut_ptr(), o.len(), d) }
        }, $f);
    }};
}
    fn tables(r: &Row<'_>, file: &str, batch: bool, f: &mut Vec<String>) -> usize {
        let dim = size(r, "dim");
        let mut table = Box::<RmQmcSobolTable>::new_uninit();
        let mut d = detail(91);
        // SAFETY: the allocation holds aligned exclusive table storage and d is separate.
        let code = unsafe { rm_qmc_sobol_table_init(dim, table.as_mut_ptr(), &raw mut d) };
        if code != 0 || d != detail(0) {
            f.push(format!("table init {r:?}: {code}, {d:?}"));
            return 1;
        }
        // SAFETY: the successful initializer wrote the entire table.
        let table = *unsafe { table.assume_init() };
        let n = integer(r, "n");
        macro_rules! table_floats {
            ($($file:literal => $t:ty, $point:ident, $batch:ident;)*) => {$(
                if file == $file {
                    table_check! { r, f, table, $t, sobol_point, $point, (n = n) }
                    if batch { table_check! { r, f, table, $t, sobol_point, $batch, (start = n, count = 1) } }
                }
            )*};
        }
        table_floats! {
            "points.tsv" => f64, rm_qmc_sobol_point_with, rm_qmc_sobol_points_with;
            "points_f32.tsv" => f32, rm_qmc_sobol_point_with_f32, rm_qmc_sobol_points_with_f32;
        }
        if file == "integers.tsv" {
            table_check! { r, f, table, u64, sobol_point_u64, rm_qmc_sobol_point_u64_with, (n = n) }
        }
        2 + usize::from(batch && file != "integers.tsv")
    }
    macro_rules! replay_files {
        ($($test:ident: $name:literal, $count:expr, $errors:expr, $functions:expr, $run:ident;)*) => {$(
            fn $test(failures: &mut Vec<String>) {
                let text = include_str!(concat!("../../tests/fixtures/", $name));
                let mut groups = rows(text);
                if !$name.starts_with("discrepancy") { groups.retain(|r| matches!(r["j"], "0" | "-")); }
                let mut table_calls = 0;
                let mut minima = BTreeMap::new();
                for r in groups.iter().filter(|r| eligible(r) && r["function"] == "sobol_point") {
                    minima.entry(size(r, "dim")).and_modify(|v: &mut u64| *v = (*v).min(integer(r, "n"))).or_insert(integer(r, "n"));
                }
                let mut batch_dims = BTreeSet::new();
                for r in &groups {
                    $run(r, failures);
                    if eligible(r) {
                        let batch = minima.get(&size(r, "dim")) == Some(&integer(r, "n")) && batch_dims.insert(size(r, "dim"));
                        table_calls += tables(r, $name, batch, failures);
                    }
                }
                let actual_errors = groups.iter().filter(|r| r.get("error").is_some_and(|e| *e != "-")).count();
                let names: BTreeSet<_> = groups.iter().map(|r| r["function"]).collect();
                assert_eq!((groups.len(), actual_errors, names.len()), ($count, $errors, $functions), "{}", $name);
                eprintln!("{}: {} calls, {actual_errors} errors, {table_calls} table calls; functions: {names:?}", $name, groups.len());
                for failure in failures.iter_mut().filter(|v| !v.starts_with("fixture ")) { *failure = format!("fixture {}: {failure}", $name); }
            }
        )*
            #[test]
            fn replay() {
                let mut failures = Vec::new();
                $($test(&mut failures);)*
                let shown = failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n");
                assert!(failures.is_empty(), "{} differences:\n{shown}", failures.len());
            }
        };
    }
    macro_rules! scalar_check {
                            ($r:ident, $failures:ident, $core:expr, $c:ident, ($($arg:expr),*), $inputs:expr) => {
                                check(&$r, $inputs, $core.map(|v| vec![v]), 1, |o, d| {
                                    // SAFETY: inputs and mutable buffers are disjoint live slices.
                                    unsafe { $c($($arg,)* o.as_mut_ptr(), d) }
                                }, &mut $failures)
                            };
                        }
    fn generated_points<T: q::Float>(set: &str, n: usize, dim: usize) -> Vec<T> {
        let mut p = vec![T::ZERO; n * dim];
        let g: Vec<_> = (0..dim)
            .map(|j| 2 * u64::try_from(j).unwrap() + 1)
            .collect();
        let mut seed = 42_u32;
        for (i, row) in p.chunks_mut(dim).enumerate() {
            let index = u64::try_from(i).unwrap();
            match set {
                "halton" => q::halton_point(index, row).unwrap(),
                "sobol" => q::sobol_point(index, row).unwrap(),
                "hammersley" => q::hammersley_point(index, u64::try_from(n).unwrap(), row).unwrap(),
                "vdc" => row.fill(q::van_der_corput(index)),
                "lattice" => q::lattice_point(index, u64::try_from(n).unwrap(), &g, row).unwrap(),
                "uniform" => {
                    for x in row {
                        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        *x = T::from_u64(u64::from(seed >> 16)) / T::from_f64(65_536.0);
                    }
                }
                "equal" => row.fill(T::HALF),
                "one" => row.fill(T::ONE),
                "corners" => row.fill(if i % 2 == 0 { T::ZERO } else { T::ONE }),
                "zero" => {}
                _ => panic!("unknown fixture set {set}"),
            }
        }
        p
    }
    fn error_points<T: q::Float>(set: &str, dim: usize) -> Vec<T> {
        match set {
            "error_empty" => vec![],
            "error_short" => vec![T::HALF],
            "error_odd" => vec![T::HALF; 3],
            "error_nan" | "error_dim" => vec![T::from_f64(f64::NAN); dim.max(1)],
            "error_low" => vec![T::from_f64(-0.1); dim],
            "error_high" => vec![T::from_f64(1.1); dim],
            "error_infinity" => vec![T::from_f64(f64::INFINITY); dim],
            "error_negative_infinity" => vec![T::from_f64(f64::NEG_INFINITY); dim],
            "error_work" => vec![T::HALF; dim],
            _ => panic!("unknown fixture error {set}"),
        }
    }
    macro_rules! cases {
        ($group:expr; $($name:ident: $shard:expr),*) => { $(#[test] fn $name() { run($group, $shard); })* };
    }
    macro_rules! extended_replay {
        ($test:ident, $t:ty, $suffix:literal; $wl:ident, $wc:ident, $sy:ident, $un:ident, $s1:ident, $s2:ident, $cbc:ident, $criterion:ident, $embedded:ident) => {
            mod $test {
            use super::*;
            fn run(group: usize, shard: usize) {
                let mut failures = Vec::new();
                let mut covered = BTreeSet::new();
                let mut skipped = 0;
                for (_, data) in [
                    include_str!(concat!("../../tests/data/weighted_discrepancy", $suffix, ".tsv")),
                    include_str!(concat!("../../tests/data/symmetric_unanchored", $suffix, ".tsv")),
                    include_str!(concat!("../../tests/data/star", $suffix, ".tsv")),
                    include_str!(concat!("../../tests/data/cbc", $suffix, ".tsv")),
                    include_str!(concat!("../../tests/data/lattice_criterion", $suffix, ".tsv")),
                    include_str!(concat!("../../tests/data/embedded_lattice", $suffix, ".tsv")),
                ].into_iter().enumerate().filter(|(i, _)| *i == group) {
                    let mut seen = BTreeSet::new();
                    let mut unique = 0;
                    for r in rows(data) {
                        let fun = r["function"];
                        let set = r.get("set").copied().unwrap_or("");
                        let mut dim = if fun.ends_with("1d") { 1 } else { 2 };
                        if let Some((_, d)) = set.split_once(':') { dim = d.parse().unwrap(); }
                        if let Some(d) = r.get("dim") { dim = d.parse().unwrap(); }
                        if set == "error_dim" { dim = 0; }
                        let weighted = fun.starts_with("weighted_");
                        let raw_key: Vec<_> = r.iter().filter(|(k, _)| matches!(**k, "function" | "set" | "n" | "dim" | "weights" | "n_points" | "generator" | "i" | "m_max")).collect();
                        if !seen.insert(format!("{raw_key:?}")) { continue; }
                        let selected = unique % 8 == shard;
                        unique += 1;
                        if !selected { continue; }
                        let p: Vec<$t> = if weighted && set.starts_with("error_") {
                            vec![r["n"].parse().unwrap(); r["o"].parse().unwrap()]
                        } else if set.starts_with("error_") { error_points(set, dim) }
                        else if !set.is_empty() { generated_points(set.split(':').next().unwrap(), size(&r, "n"), dim) }
                        else { vec![] };
                        let w: Vec<$t> = if weighted && set.starts_with("error_") { vec![r["weights"].parse().unwrap(); r["x"].parse().unwrap()] }
                            else { r.get("weights").filter(|s| !s.is_empty() && **s != "-").map_or_else(Vec::new, |s| list(s)) };
                        let g: Vec<u64> = r.get("generator").filter(|s| !s.is_empty() && **s != "-").map_or_else(Vec::new, |s| list(s));
                        let n = integer(&r, "n_points");
                        match fun {
                            "weighted_l2_star_discrepancy_squared" => scalar_check!(r, failures, q::discrepancy::weighted_l2_star_discrepancy_squared(&p, dim, &w), $wl, (p.as_ptr(), p.len(), dim, w.as_ptr(), w.len()), &["points", "points_len", "dim", "weights", "weights_len", "out"]),
                            "weighted_centered_discrepancy_squared" => scalar_check!(r, failures, q::discrepancy::weighted_centered_discrepancy_squared(&p, dim, &w), $wc, (p.as_ptr(), p.len(), dim, w.as_ptr(), w.len()), &["points", "points_len", "dim", "weights", "weights_len", "out"]),
                            "symmetric_discrepancy_squared" => scalar_check!(r, failures, q::discrepancy::symmetric_discrepancy_squared(&p, dim), $sy, (p.as_ptr(), p.len(), dim), &["points", "points_len", "dim", "out"]),
                            "unanchored_discrepancy_squared" => scalar_check!(r, failures, q::discrepancy::unanchored_discrepancy_squared(&p, dim), $un, (p.as_ptr(), p.len(), dim), &["points", "points_len", "dim", "out"]),
                            "star_discrepancy_1d" | "star_discrepancy_2d" => {
                                let len = if set == "error_work" { 0 } else { p.len() };
                                let mut work = vec![0.0; len];
                                let core: fn(&[$t], &mut [$t]) -> Result<$t, Error> = if dim == 1 { q::discrepancy::star_discrepancy_1d } else { q::discrepancy::star_discrepancy_2d };
                                let c: unsafe extern "C" fn(*const $t, usize, *mut $t, usize, *mut $t, *mut RmQmcErrorDetail) -> i32 = if dim == 1 { $s1 } else { $s2 };
                                scalar_check!(r, failures, core(&p, &mut vec![0.0; len]), c, (p.as_ptr(), p.len(), work.as_mut_ptr(), len), &["points", "points_len", "work", "work_len", "out"]);
                            },
                            "lattice_criterion" => scalar_check!(r, failures, q::lattice::lattice_criterion(n, &g, &w), $criterion, (n, g.as_ptr(), g.len(), w.as_ptr(), w.len()), &["n_points", "generator", "generator_len", "weights", "weights_len", "out"]),
                            "cbc_generator" => {
                                let mut vector = vec![u64::MARKER; w.len()];
                                let mut expected = vector.clone();
                                let len = usize::try_from(n).unwrap().min(1 << 20);
                                let mut work = vec![0.0; len];
                                scalar_check!(r, failures, q::lattice::cbc_generator(n, &w, &mut expected, &mut vec![0.0; len]), $cbc, (n, w.as_ptr(), w.len(), vector.as_mut_ptr(), vector.len(), work.as_mut_ptr(), len), &["n_points", "weights", "weights_len", "out", "out_len", "work", "work_len", "criterion"]);
                                assert_eq!(vector, expected);
                            },
                            "embedded_lattice_point" => {
                                let mut expected = vec![<$t>::MARKER; dim];
                                let (i, m) = (integer(&r, "i"), u32::try_from(integer(&r, "m_max")).unwrap());
                                let result = q::lattice::embedded_lattice_point(i, m, &g, &mut expected).map(|()| expected);
                                check(&r, &["i", "m_max", "generator", "generator_len", "out", "out_len"], result, dim, |o, d| {
                                    // SAFETY: generator, output and detail are disjoint live storage.
                                    unsafe { $embedded(i, m, g.as_ptr(), g.len(), o.as_mut_ptr(), o.len(), d) }
                                }, &mut failures);
                            },
                            _ => { skipped += 1; continue; },
                        }
                        covered.insert(fun);
                    }
                }
                assert!(!covered.is_empty());
                eprintln!("{}: {} functions replayed; {skipped} rows without exports skipped", stringify!($test), covered.len());
                assert!(failures.is_empty(), "{}", failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
            }
            cases!(0; weighted0:0, weighted1:1, weighted2:2, weighted3:3, weighted4:4, weighted5:5, weighted6:6, weighted7:7);
            cases!(1; symmetric0:0, symmetric1:1, symmetric2:2, symmetric3:3, symmetric4:4, symmetric5:5, symmetric6:6, symmetric7:7);
            cases!(2; star0:0, star1:1, star2:2, star3:3, star4:4, star5:5, star6:6, star7:7);
            cases!(3; cbc0:0, cbc1:1, cbc2:2, cbc3:3, cbc4:4, cbc5:5, cbc6:6, cbc7:7);
            cases!(4; criterion0:0, criterion1:1, criterion2:2, criterion3:3, criterion4:4, criterion5:5, criterion6:6, criterion7:7);
            cases!(5; embedded0:0, embedded1:1, embedded2:2, embedded3:3, embedded4:4, embedded5:5, embedded6:6, embedded7:7);
            }
        };
    }
    extended_replay!(extended_f64, f64, ""; rm_qmc_weighted_l2_star_discrepancy_squared, rm_qmc_weighted_centered_discrepancy_squared, rm_qmc_symmetric_discrepancy_squared, rm_qmc_unanchored_discrepancy_squared, rm_qmc_star_discrepancy_1d, rm_qmc_star_discrepancy_2d, rm_qmc_cbc_generator, rm_qmc_lattice_criterion, rm_qmc_embedded_lattice_point);
    extended_replay!(extended_f32, f32, "_f32"; rm_qmc_weighted_l2_star_discrepancy_squared_f32, rm_qmc_weighted_centered_discrepancy_squared_f32, rm_qmc_symmetric_discrepancy_squared_f32, rm_qmc_unanchored_discrepancy_squared_f32, rm_qmc_star_discrepancy_1d_f32, rm_qmc_star_discrepancy_2d_f32, rm_qmc_cbc_generator_f32, rm_qmc_lattice_criterion_f32, rm_qmc_embedded_lattice_point_f32);
    fn replay_embedded_integer(r: &Row<'_>, failures: &mut Vec<String>) {
        let (i, m, dim) = (
            integer(r, "i"),
            u32::try_from(integer(r, "m_max")).unwrap(),
            size(r, "dim"),
        );
        let g: Vec<u64> = if r["generator"] == "-" {
            vec![]
        } else {
            list(r["generator"])
        };
        let mut expected = vec![0; dim];
        let result =
            q::lattice::embedded_lattice_point_u64(i, m, &g, &mut expected).map(|()| expected);
        check(
            r,
            &["i", "m_max", "generator", "generator_len", "out", "out_len"],
            result,
            dim,
            |o, d| {
                // SAFETY: input, output and detail are disjoint live slices.
                unsafe {
                    rm_qmc_embedded_lattice_point_u64(
                        i,
                        m,
                        g.as_ptr(),
                        g.len(),
                        o.as_mut_ptr(),
                        o.len(),
                        d,
                    )
                }
            },
            failures,
        );
    }
    // Replay each distinct call once per precision, including errors; unrelated rows stay skipped.
    fn replay_new(shard: usize) {
        let mut failures = Vec::new();
        let mut seen = BTreeSet::new();
        let mut skipped = 0;
        let mut covered = BTreeSet::new();
        for (data, single) in [
            (include_str!("../../tests/data/permuted_halton.tsv"), false),
            (
                include_str!("../../tests/data/permuted_halton_f32.tsv"),
                true,
            ),
            (include_str!("../../tests/data/lms_sobol.tsv"), false),
            (include_str!("../../tests/data/lms_sobol_f32.tsv"), true),
            (include_str!("../../tests/data/interlaced.tsv"), false),
            (include_str!("../../tests/data/interlaced_f32.tsv"), true),
            (include_str!("../../tests/data/embedded_lattice.tsv"), false),
        ] {
            for r in rows(data) {
                let key: Vec<_> = r
                    .iter()
                    .filter(|(k, _)| {
                        matches!(
                            **k,
                            "function"
                                | "n"
                                | "dim"
                                | "a"
                                | "b"
                                | "i"
                                | "m_max"
                                | "generator"
                                | "variant"
                        )
                    })
                    .collect();
                if !seen.insert(format!("{single}:{key:?}")) || seen.len() % 8 != shard {
                    continue;
                }
                let fun = r["function"];
                match fun {
                    "embedded_lattice_point" => {
                        replay_embedded_integer(&r, &mut failures);
                    }
                    "lms_sobol_point_u64" | "interlaced_sobol_point_u64" => {
                        integers(&r, &mut failures);
                    }
                    "permuted_radical_inverse"
                    | "permuted_halton_point"
                    | "digital_shift_sobol_point"
                    | "lms_sobol_point"
                    | "interlaced_sobol_point" => {
                        if single {
                            float32(&r, &mut failures);
                        } else {
                            float64(&r, &mut failures);
                        }
                    }
                    _ => {
                        skipped += 1;
                        continue;
                    }
                }
                covered.insert(fun);
            }
        }
        assert!(!covered.is_empty());
        eprintln!(
            "new exports: {} functions replayed; {skipped} rows without exports skipped",
            covered.len()
        );
        assert!(
            failures.is_empty(),
            "{}",
            failures
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    #[test]
    fn new_replay0() {
        replay_new(0);
    }
    #[test]
    fn new_replay1() {
        replay_new(1);
    }
    #[test]
    fn new_replay2() {
        replay_new(2);
    }
    #[test]
    fn new_replay3() {
        replay_new(3);
    }
    #[test]
    fn new_replay4() {
        replay_new(4);
    }
    #[test]
    fn new_replay5() {
        replay_new(5);
    }
    #[test]
    fn new_replay6() {
        replay_new(6);
    }
    #[test]
    fn new_replay7() {
        replay_new(7);
    }
    fn eligible(r: &Row<'_>) -> bool {
        let valid = r.get("error") == Some(&"-") && size(r, "dim") <= 64;
        valid && matches!(r["function"], "sobol_point" | "sobol_point_u64")
    }
    replay_files! {
        points: "points.tsv", 1361, 29, 14, float64;
        points_f32: "points_f32.tsv", 1361, 29, 14, float32;
        integers_fixture: "integers.tsv", 461, 6, 7, integers;
        discrepancy: "discrepancy.tsv", 48, 0, 4, float64;
        discrepancy_f32: "discrepancy_f32.tsv", 48, 0, 4, float32;
    }
}
