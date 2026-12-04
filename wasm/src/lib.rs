//! Numbered WebAssembly calls; see docs/wasm.md for the wire format.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_qmc::{
    Float, batch, discrepancy as d, discrepancy_periodic as p, halton as h, hash, lattice as l,
    owen, owen_sobol as os, permuted as pm, radical as r, sobol as so, sobol_table::SobolTable,
};
use ricemath_qmc_capi as c;
macro_rules! names {
    ($($name:literal;)*) => {
        /// Function numbers in C export order, with part 2 additions appended.
        pub const FUNCTION_NAMES: [&CStr; 45] = [$($name),*];
    };
}
names! {
    c"radical_inverse"; c"van_der_corput"; c"unit_from_u64";
    c"owen_van_der_corput"; c"nth_prime"; c"mix64";
    c"dimension_seed"; c"owen_scramble_u64"; c"halton_point";
    c"scrambled_radical_inverse"; c"scrambled_halton_point"; c"leaped_halton_point";
    c"owen_sobol_point"; c"hammersley_point"; c"halton_points";
    c"korobov_generator"; c"lattice_point"; c"shifted_lattice_point";
    c"sobol_point"; c"sobol_point_u64"; c"sobol_point_u64_with";
    c"sobol_point_with"; c"sobol_points_with"; c"l2_star_discrepancy_squared";
    c"centered_discrepancy_squared"; c"wrap_around_discrepancy_squared"; c"mixture_discrepancy_squared";
    c"symmetric_discrepancy_squared"; c"unanchored_discrepancy_squared"; c"weighted_l2_star_discrepancy_squared";
    c"weighted_centered_discrepancy_squared"; c"star_discrepancy_1d"; c"star_discrepancy_2d";
    c"cbc_generator"; c"lattice_criterion"; c"embedded_lattice_point";
    c"radical_inverse_exact"; c"embedded_lattice_point_u64"; c"permuted_radical_inverse";
    c"permuted_halton_point"; c"digital_shift_sobol_point"; c"lms_sobol_point_u64";
    c"lms_sobol_point"; c"interlaced_sobol_point_u64"; c"interlaced_sobol_point";
}
/// Malformed wire arguments or a core error with C argument details.
#[derive(Debug)]
pub enum Fault {
    /// Invalid call shape or number.
    BadCall(&'static str),
    /// Core failure, encoded using the C library.
    Core(c::Fault),
}
const LIMIT: usize = 16_777_216;
fn integer(x: f64) -> Result<usize, Fault> {
    if !(0.0..=4_294_967_295.0).contains(&x) || x.fract() != 0.0 {
        return Err(Fault::BadCall("invalid length or integer"));
    }
    // The checked value is an exact integer within the u32 range.
    if x == 0.0 {
        return Ok(0);
    }
    let exponent = u32::try_from((x.to_bits() >> 52) & 2047).unwrap_or_default() - 1023;
    usize::try_from(((x.to_bits() & ((1 << 52) - 1)) | (1 << 52)) >> (52 - exponent))
        .map_err(|_| Fault::BadCall("integer overflow"))
}
fn count(x: f64) -> Result<usize, Fault> {
    let n = integer(x)?;
    if n > LIMIT {
        Err(Fault::BadCall("list too long"))
    } else {
        Ok(n)
    }
}
fn emit<T: Float>(out: &mut Vec<f64>, result: Vec<T>) {
    out.extend(result.into_iter().map(Float::to_f64));
}
fn floats<T: Float>(s: &[f64]) -> Vec<T> {
    s.iter().map(|v| T::from_f64(*v)).collect()
}
fn integers(s: &[f64]) -> Vec<u64> {
    s.iter().map(|v| v.to_bits()).collect()
}
fn split(s: &[f64], n: f64) -> Result<(&[f64], &[f64]), Fault> {
    s.split_at_checked(count(n)?)
        .ok_or(Fault::BadCall("short slice"))
}
macro_rules! core_call {
    ($expr:expr; $($input:literal),*) => { $expr.map_err(|e| Fault::Core(c::fault_of(&e, &[$($input),*])))? };
}
fn bounded(args: &[f64]) -> Result<(), Fault> {
    if args.len() > LIMIT {
        Err(Fault::BadCall("list too long"))
    } else {
        Ok(())
    }
}
/// Dispatch a numbered call. Integer u64 slots carry bits; other integers are numeric.
/// # Errors
/// Returns `BadCall` for malformed lists or unavailable functions; `Core` for core errors.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    bounded(args)?;
    dispatch::<T>(function, args, out)
}
macro_rules! routes {
    ($t:ident, $function:ident, $args:ident, $out:ident; $($pattern:pat => $body:expr;)*) => {
        fn dispatch<$t: Float>($function: u32, $args: &[f64], $out: &mut Vec<f64>) -> Result<(), Fault> {
            let value = match ($function, $args) { $($pattern => $body,)* _ => return Err(Fault::BadCall("unknown function or wrong argument count")) };
            $out.push(value); Ok(())
        }
    };
}
routes! { T, function, args, out;
    (0, [n, base]) => core_call!(r::radical_inverse::<T>(n.to_bits(), u32::try_from(integer(*base)?).unwrap_or_default()); "n", "base", "out").to_f64();
    (1, [n]) => r::van_der_corput::<T>(n.to_bits()).to_f64();
    (2, [x]) => r::unit_from_u64::<T>(x.to_bits()).to_f64();
    (4, [j]) => f64::from(core_call!(h::nth_prime(integer(*j)?); "j", "out"));
    (36, [n, base]) => { let (num, den) = core_call!(r::radical_inverse_exact(n.to_bits(), u32::try_from(integer(*base)?).unwrap_or_default()); "n", "base", "out"); for x in [num, den] { out.push(f64::from_bits(u64::try_from(x & u128::from(u64::MAX)).unwrap_or_default())); out.push(f64::from_bits(u64::try_from(x >> 64).unwrap_or_default())); } return Ok(()); };
    (9 | 38, [n, base, seed]) => { let f = if function == 9 { pm::scrambled_radical_inverse::<T> } else { pm::permuted_radical_inverse::<T> }; core_call!(f(n.to_bits(), u32::try_from(integer(*base)?).unwrap_or_default(), seed.to_bits()); "n", "base", "seed", "out").to_f64() };
    (8 | 18, [n, len]) => { let mut result = vec![T::ZERO; count(*len)?]; let f = if function == 8 { h::halton_point } else { so::sobol_point }; core_call!(f(n.to_bits(), &mut result); "n", "out", "out_len"); emit(out, result); return Ok(()); };
    (10..=12 | 39 | 40 | 42, [n, seed, len]) => { let mut result = vec![T::ZERO; count(*len)?]; let f = match function { 10 => pm::scrambled_halton_point, 11 => pm::leaped_halton_point, 12 => os::owen_sobol_point, 39 => pm::permuted_halton_point, 40 => os::digital_shift_sobol_point, _ => os::lms_sobol_point }; f(n.to_bits(), seed.to_bits(), &mut result).map_err(|e| Fault::Core(c::fault_of(&e, &["n", if function == 11 { "leap" } else { "seed" }, "out", "out_len"])))?; emit(out, result); return Ok(()); };
    (19, [n, len]) => { let mut result = vec![0; count(*len)?]; core_call!(so::sobol_point_u64(n.to_bits(), &mut result); "n", "out", "out_len"); out.extend(result.into_iter().map(f64::from_bits)); return Ok(()); };
    (41, [n, seed, len]) => { let mut result = vec![0; count(*len)?]; core_call!(os::lms_sobol_point_u64(n.to_bits(), seed.to_bits(), &mut result); "n", "seed", "out", "out_len"); out.extend(result.into_iter().map(f64::from_bits)); return Ok(()); };
    (43 | 44, [n, alpha, len]) => { let alpha = u32::try_from(integer(*alpha)?).unwrap_or_default(); let len = count(*len)?; if function == 43 { let mut result = vec![0; len]; core_call!(so::interlaced_sobol_point_u64(n.to_bits(), alpha, &mut result); "n", "alpha", "out", "out_len"); out.extend(result.into_iter().map(f64::from_bits)); } else { let mut result = vec![T::ZERO; len]; core_call!(so::interlaced_sobol_point(n.to_bits(), alpha, &mut result); "n", "alpha", "out", "out_len"); emit(out, result); } return Ok(()); };
    (20 | 21, [dim, n, len]) => { let table = core_call!(SobolTable::<64>::new(integer(*dim)?); "dim"); let len = count(*len)?; if function == 20 { let mut result = vec![0; len]; core_call!(so::sobol_point_u64_with(&table, n.to_bits(), &mut result); "table", "n", "out", "out_len"); out.extend(result.into_iter().map(f64::from_bits)); } else { let mut result = vec![T::ZERO; len]; core_call!(so::sobol_point_with(&table, n.to_bits(), &mut result); "table", "n", "out", "out_len"); emit(out, result); } return Ok(()); };
    (22, [dim, start, n, len]) => { let table = core_call!(SobolTable::<64>::new(integer(*dim)?); "dim"); let mut result = vec![T::ZERO; count(*len)?]; core_call!(so::sobol_points_with(&table, start.to_bits(), count(*n)?, &mut result); "table", "start", "count", "out", "out_len"); emit(out, result); return Ok(()); };
    (5, [x]) => f64::from_bits(hash::mix64(x.to_bits()));
    (6, [seed, j]) => f64::from_bits(hash::dimension_seed(seed.to_bits(), integer(*j)?));
    (7, [x, seed]) => f64::from_bits(owen::owen_scramble_u64(x.to_bits(), seed.to_bits()));
    (3, [n, seed]) => owen::owen_van_der_corput::<T>(n.to_bits(), seed.to_bits()).to_f64();
    (23..=28, [dim, points @ ..]) => { let f = match function { 23 => d::l2_star_discrepancy_squared, 24 => d::centered_discrepancy_squared, 25 => p::wrap_around_discrepancy_squared, 26 => p::mixture_discrepancy_squared, 27 => d::symmetric_discrepancy_squared, _ => d::unanchored_discrepancy_squared, }; core_call!(f(&floats::<T>(points), integer(*dim)?); "points", "points_len", "dim", "out") .to_f64() };
    (29..=30, [dim, len, rest @ ..]) => { let (points, weights) = split(rest, *len)?; let f = if function == 29 { d::weighted_l2_star_discrepancy_squared } else { d::weighted_centered_discrepancy_squared }; core_call!(f(&floats::<T>(points), integer(*dim)?, &floats(weights)); "points", "points_len", "dim", "weights", "weights_len", "out").to_f64() };
    (31..=32, [work_len, points @ ..]) => { let f = if function == 31 { d::star_discrepancy_1d } else { d::star_discrepancy_2d }; core_call!(f(&floats::<T>(points), &mut vec![T::ZERO; count(*work_len)?]); "points", "points_len", "work", "work_len", "out").to_f64() };
    (13, [i, n, len]) => { let mut result = vec![T::ZERO; count(*len)?]; core_call!(batch::hammersley_point(i.to_bits(), n.to_bits(), &mut result); "i", "n_points", "out", "out_len"); emit(out, result); return Ok(()); };
    (14, [start, dim, len]) => { let mut result = vec![T::ZERO; count(*len)?]; core_call!(batch::halton_points(start.to_bits(), integer(*dim)?, &mut result); "start", "dim", "out", "out_len"); emit(out, result); return Ok(()); };
    (15, [a, n, len]) => { let mut result = vec![0; count(*len)?]; core_call!(l::korobov_generator(a.to_bits(), n.to_bits(), &mut result); "a", "n_points", "out", "out_len"); out.extend(result.into_iter().map(f64::from_bits)); return Ok(()); };
    (16 | 35 | 37, [n, size, len, generator @ ..]) => { let g = integers(generator); let mut result = vec![T::ZERO; count(*len)?]; if function == 16 { core_call!(l::lattice_point(n.to_bits(), size.to_bits(), &g, &mut result); "n", "n_points", "generator", "generator_len", "out", "out_len"); } else { let m = u32::try_from(integer(*size)?).map_err(|_| Fault::BadCall("m_max"))?; if function == 37 { let mut result = vec![0; result.len()]; core_call!(l::embedded_lattice_point_u64(n.to_bits(), m, &g, &mut result); "i", "m_max", "generator", "generator_len", "out", "out_len"); out.extend(result.into_iter().map(f64::from_bits)); return Ok(()); } core_call!(l::embedded_lattice_point(n.to_bits(), m, &g, &mut result); "i", "m_max", "generator", "generator_len", "out", "out_len"); } emit(out, result); return Ok(()); };
    (17, [n, size, len, g_len, rest @ ..]) => { let (g, shift) = split(rest, *g_len)?; let mut result = vec![T::ZERO; count(*len)?]; core_call!(l::shifted_lattice_point(n.to_bits(), size.to_bits(), &integers(g), &floats(shift), &mut result); "n", "n_points", "generator", "generator_len", "shift", "shift_len", "out", "out_len"); emit(out, result); return Ok(()); };
    (33, [n, len, work_len, weights @ ..]) => { let mut result = vec![0; count(*len)?]; let score = core_call!(l::cbc_generator(n.to_bits(), &floats::<T>(weights), &mut result, &mut vec![T::ZERO; count(*work_len)?]); "n_points", "weights", "weights_len", "out", "out_len", "work", "work_len", "criterion"); out.extend(result.into_iter().map(f64::from_bits)); out.push(score.to_f64()); return Ok(()); };
    (34, [n, len, rest @ ..]) => { let (g, weights) = split(rest, *len)?; core_call!(l::lattice_criterion(n.to_bits(), &integers(g), &floats::<T>(weights)); "n_points", "generator", "generator_len", "weights", "weights_len", "out").to_f64() };
}

fn empty_detail() -> c::RmQmcErrorDetail {
    c::RmQmcErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    detail: c::RmQmcErrorDetail,
    ready: bool,
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: empty_detail(), ready: true }); }
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let State {
            args,
            out,
            detail,
            ready,
        } = &mut *s;
        out.clear();
        *detail = empty_detail();
        let result = if *ready {
            call::<T>(function, args, out)
        } else {
            Err(Fault::BadCall("list too long"))
        };
        match result {
            Ok(()) => 0,
            Err(Fault::Core(fault)) => {
                *detail = fault.detail();
                detail.code
            }
            Err(Fault::BadCall(reason)) => {
                detail.code = RM_QMC_WASM_BAD_CALL;
                for (slot, byte) in detail.reason.iter_mut().zip(reason.bytes()) {
                    *slot = core::ffi::c_char::from_ne_bytes([byte]);
                }
                detail.code
            }
        }
    })
}
/// Malformed ABI call.
pub const RM_QMC_WASM_BAD_CALL: i32 = 100;
/// Allocate argument slots; zero on an excessive count. Fill slots before calling.
#[unsafe(no_mangle)]
pub extern "C" fn rm_qmc_wasm_args(count: u32) -> u32 {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.out.clear();
        s.detail = empty_detail();
        s.ready = usize::try_from(count).is_ok_and(|n| n <= LIMIT);
        if !s.ready {
            s.args.clear();
            return 0;
        }
        s.args
            .resize(usize::try_from(count).unwrap_or_default(), 0.0);
        address(s.args.as_mut_ptr())
    })
}
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr as usize & 0xffff_ffff).unwrap_or_default()
}
macro_rules! export {
    ($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $body:expr) => {
        #[doc = "WebAssembly ABI entry; see docs/wasm.md for storage and call order."]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    };
}
export!(rm_qmc_wasm_call(function: u32) -> i32, run::<f64>(function));
export!(
    rm_qmc_wasm_call_f32(function: u32) -> i32,
    run::<f32>(function)
);
export!(rm_qmc_wasm_result_ptr() -> u32, address(STATE.with(|s| s.borrow().out.as_ptr())));
export!(rm_qmc_wasm_result_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or_default()));
export!(rm_qmc_wasm_error_ptr() -> u32, address(STATE.with(|s| core::ptr::from_ref(&s.borrow().detail))));
export!(rm_qmc_wasm_function_count() -> u32, 45);
export!(
    rm_qmc_wasm_function_name(function: u32) -> u32,
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |n| address(n.as_ptr()))
);
export!(
    rm_qmc_wasm_status_name(status: i32) -> u32,
    if status == 100 {
        address(c"bad_call".as_ptr())
    } else {
        address(c::rm_qmc_error_kind_name(status))
    }
);
export!(rm_qmc_wasm_version() -> u32, address(c::rm_qmc_version()));
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_clear_results() {
        for function in 0..=45 {
            STATE.with(|s| {
                s.borrow_mut().out.push(1.0);
            });
            assert_eq!(run::<f64>(function), 100);
            STATE.with(|s| assert_eq!(s.borrow().out.len(), 0));
        }
    }
    fn bits(values: &[f64]) -> Vec<u64> {
        values.iter().map(|x| x.to_bits()).collect()
    }
    fn check<T: Float>(id: u32, args: &[f64], expected: &[f64]) {
        let mut out = vec![9.0];
        call::<T>(id, args, &mut out).unwrap();
        assert_eq!(bits(&out), bits(expected), "function {id}");
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        assert_eq!(run::<T>(id), 0);
        STATE.with(|s| {
            assert_eq!(s.borrow().detail, empty_detail());
            assert_eq!(bits(&s.borrow().out), bits(&out));
        });
    }
    fn valid<T: Float>() {
        let b = f64::from_bits;
        let wire = [0.123_456_789, 0.876_543_211];
        let p = floats::<T>(&wire);
        let w = p.clone();
        let g = [1, 3];
        let args = [2.0, wire[0], wire[1]];
        macro_rules! scalar_cases {
            ($args:expr; $($id:literal => $value:expr;)*) => { $(check::<T>($id, $args, &[$value.unwrap().to_f64()]);)* };
        }
        scalar_cases! { &args;
            23 => d::l2_star_discrepancy_squared(&p, 2);
            24 => d::centered_discrepancy_squared(&p, 2);
            25 => p::wrap_around_discrepancy_squared(&p, 2);
            26 => p::mixture_discrepancy_squared(&p, 2);
            27 => d::symmetric_discrepancy_squared(&p, 2);
            28 => d::unanchored_discrepancy_squared(&p, 2);
            31 => d::star_discrepancy_1d(&p, &mut [T::ZERO; 2]);
            32 => d::star_discrepancy_2d(&p, &mut [T::ZERO; 2]);
        }
        let weighted = [2.0, 2.0, wire[0], wire[1], wire[0], wire[1]];
        scalar_cases! { &weighted;
            29 => d::weighted_l2_star_discrepancy_squared(&p, 2, &w);
            30 => d::weighted_centered_discrepancy_squared(&p, 2, &w);
        }
        let big = b(u64::MAX);
        check::<T>(5, &[big], &[b(hash::mix64(u64::MAX))]);
        check::<T>(6, &[big, 5.0], &[b(hash::dimension_seed(u64::MAX, 5))]);
        check::<T>(7, &[big, b(7)], &[b(owen::owen_scramble_u64(u64::MAX, 7))]);
        let vdc = owen::owen_van_der_corput::<T>(u64::MAX, 7).to_f64();
        check::<T>(3, &[big, b(7)], &[vdc]);
        let mut ints = [0; 2];
        l::korobov_generator(3, 16, &mut ints).unwrap();
        check::<T>(15, &[b(3), b(16), 2.0], &ints.map(b));
        let mut out = [T::ZERO; 2];
        l::lattice_point(u64::MAX, 16, &g, &mut out).unwrap();
        check::<T>(16, &[big, b(16), 2.0, b(1), b(3)], &out.map(Float::to_f64));
        l::shifted_lattice_point(5, 16, &g, &w, &mut out).unwrap();
        let shifted = [b(5), b(16), 2.0, 2.0, b(1), b(3), wire[0], wire[1]];
        check::<T>(17, &shifted, &out.map(Float::to_f64));
        let criterion = l::lattice_criterion(4, &g, &w).unwrap().to_f64();
        check::<T>(34, &[b(4), 2.0, b(1), b(3), wire[0], wire[1]], &[criterion]);
        let score = l::cbc_generator(4, &w, &mut ints, &mut [T::ZERO; 4])
            .unwrap()
            .to_f64();
        check::<T>(
            33,
            &[b(4), 2.0, 4.0, wire[0], wire[1]],
            &[b(ints[0]), b(ints[1]), score],
        );
        l::embedded_lattice_point(5, 6, &g, &mut out).unwrap();
        check::<T>(35, &[b(5), 6.0, 2.0, b(1), b(3)], &out.map(Float::to_f64));
        l::embedded_lattice_point_u64(5, 6, &g, &mut ints).unwrap();
        check::<T>(37, &[b(5), 6.0, 2.0, b(1), b(3)], &ints.map(b));
    }
    fn remaining<T: Float>() {
        use ricemath_qmc::{
            halton as h, owen_sobol as os, permuted as pm, radical as r, sobol as so,
            sobol_table::SobolTable,
        };
        let b = f64::from_bits;
        let n = u64::MAX - 1;
        let seed = u64::MAX;
        check::<T>(
            0,
            &[b(n), 3.0],
            &[r::radical_inverse::<T>(n, 3).unwrap().to_f64()],
        );
        check::<T>(1, &[b(n)], &[r::van_der_corput::<T>(n).to_f64()]);
        check::<T>(2, &[b(seed)], &[r::unit_from_u64::<T>(seed).to_f64()]);
        check::<T>(4, &[999.0], &[f64::from(h::nth_prime(999).unwrap())]);
        let (num, den) = r::radical_inverse_exact(n, 3).unwrap();
        let limbs = |x: u128| {
            [
                b(u64::try_from(x & u128::from(u64::MAX)).unwrap()),
                b(u64::try_from(x >> 64).unwrap()),
            ]
        };
        check::<T>(
            36,
            &[b(n), 3.0],
            &[limbs(num)[0], limbs(num)[1], limbs(den)[0], limbs(den)[1]],
        );
        let first: fn(u64, u32, u64) -> Result<T, ricemath_qmc::Error> =
            pm::scrambled_radical_inverse::<T>;
        for (id, f) in [(9, first), (38, pm::permuted_radical_inverse::<T>)] {
            check::<T>(
                id,
                &[b(n), 3.0, b(seed)],
                &[f(n, 3, seed).unwrap().to_f64()],
            );
        }
        let mut point = [T::ZERO; 2];
        let first: fn(u64, &mut [T]) -> Result<(), ricemath_qmc::Error> = h::halton_point::<T>;
        for (id, f) in [(8, first), (18, so::sobol_point::<T>)] {
            f(n, &mut point).unwrap();
            check::<T>(id, &[b(n), 2.0], &point.map(Float::to_f64));
        }
        let first: fn(u64, u64, &mut [T]) -> Result<(), ricemath_qmc::Error> =
            pm::scrambled_halton_point::<T>;
        for (id, f) in [
            (10, first),
            (11, pm::leaped_halton_point::<T>),
            (12, os::owen_sobol_point::<T>),
            (39, pm::permuted_halton_point::<T>),
            (40, os::digital_shift_sobol_point::<T>),
            (42, os::lms_sobol_point::<T>),
        ] {
            f(5, 7, &mut point).unwrap();
            check::<T>(id, &[b(5), b(7), 2.0], &point.map(Float::to_f64));
        }
        let mut fixed = [0; 2];
        so::sobol_point_u64(n, &mut fixed).unwrap();
        check::<T>(19, &[b(n), 2.0], &fixed.map(b));
        os::lms_sobol_point_u64(n, seed, &mut fixed).unwrap();
        check::<T>(41, &[b(n), b(seed), 2.0], &fixed.map(b));
        so::interlaced_sobol_point_u64(n, 3, &mut fixed).unwrap();
        check::<T>(43, &[b(n), 3.0, 2.0], &fixed.map(b));
        so::interlaced_sobol_point(n, 3, &mut point).unwrap();
        check::<T>(44, &[b(n), 3.0, 2.0], &point.map(Float::to_f64));
        let table = SobolTable::<64>::new(2).unwrap();
        so::sobol_point_u64_with(&table, n, &mut fixed).unwrap();
        check::<T>(20, &[2.0, b(n), 2.0], &fixed.map(b));
        so::sobol_point_with(&table, n, &mut point).unwrap();
        check::<T>(21, &[2.0, b(n), 2.0], &point.map(Float::to_f64));
        let mut batch = [T::ZERO; 4];
        so::sobol_points_with(&table, 5, 2, &mut batch).unwrap();
        check::<T>(22, &[2.0, b(5), 2.0, 4.0], &batch.map(Float::to_f64));
    }
    #[test]
    fn remaining_f64() {
        remaining::<f64>();
    }
    #[test]
    fn remaining_f32() {
        remaining::<f32>();
    }
    #[test]
    fn remaining_errors() {
        failure(0, &[0.0, 1.0], 513, "base");
        failure(4, &[1000.0], 257, "j");
        failure(9, &[0.0, 4.0, 0.0], 513, "base");
        failure(12, &[0.0, 0.0, 0.0], 769, "out");
        failure(18, &[0.0, 0.0], 513, "out");
        failure(43, &[0.0, 0.0, 1.0], 513, "alpha");
        failure(20, &[0.0, 0.0, 1.0], 257, "dim");
        failure(38, &[0.0, 4.0, 0.0], 513, "base");
        failure(11, &[0.0, 0.0, 1.0], 513, "leap");
        failure(21, &[65.0, 0.0, 1.0], 257, "dim");
        failure(21, &[2.0, 0.0, 3.0], 769, "out");
        failure(22, &[2.0, 0.0, 2.0, 3.0], 1026, "out");
        failure(22, &[2.0, f64::from_bits(u64::MAX), 2.0, 4.0], 513, "start");
        for id in [
            0, 1, 2, 4, 8, 9, 10, 11, 12, 18, 19, 20, 21, 22, 36, 38, 39, 40, 41, 42, 43, 44,
        ] {
            failure(id, &[0.0; 5], 100, "");
        }
        failure(45, &[], 100, "");
    }
    #[test]
    fn valid_f64() {
        valid::<f64>();
    }
    #[test]
    fn valid_f32() {
        valid::<f32>();
    }
    fn failure(id: u32, args: &[f64], code: i32, field: &str) {
        for f in [run::<f64>, run::<f32>] {
            STATE.with(|s| s.borrow_mut().args = args.to_vec());
            assert_eq!(f(id), code);
            STATE.with(|s| {
                let s = s.borrow();
                assert_eq!(s.out.len(), 0);
                assert_eq!(s.detail.code, code);
                let bytes: Vec<_> = s
                    .detail
                    .field
                    .iter()
                    .take(field.len())
                    .map(|v| v.to_ne_bytes()[0])
                    .collect();
                assert_eq!(bytes, field.as_bytes());
            });
        }
    }
    #[test]
    fn errors_and_limits() {
        failure(23, &[0.0, 0.5], 769, "dim");
        failure(25, &[0.0, 0.5], 769, "dim");
        failure(
            16,
            &[f64::from_bits(1), 0.0, 1.0, f64::from_bits(1)],
            513,
            "n_points",
        );
        assert_eq!(rm_qmc_wasm_args(16_777_217), 0);
        assert_eq!(run::<f64>(5), 100);
        rm_qmc_wasm_args(0);
        for args in [&[f64::NAN][..], &[-1.0], &[0.5], &[f64::INFINITY]] {
            assert!(call::<f64>(23, args, &mut Vec::new()).is_err());
        }
    }
    #[test]
    fn abi_recovers_after_malformed_calls() {
        for invoke in [rm_qmc_wasm_call, rm_qmc_wasm_call_f32] {
            for (id, args) in [
                (u32::MAX, vec![]),
                (5, vec![]),
                (29, vec![1.0, 2.0]),
                (31, vec![0.5]),
                (15, vec![0.0, 0.0, 16_777_217.0]),
            ] {
                rm_qmc_wasm_args(1);
                STATE.with(|s| s.borrow_mut().args = vec![f64::from_bits(u64::MAX)]);
                assert_eq!(invoke(5), 0);
                STATE.with(|s| s.borrow_mut().args = args);
                assert_eq!(invoke(id), RM_QMC_WASM_BAD_CALL);
                assert_eq!(rm_qmc_wasm_result_len(), 0);
                STATE.with(|s| s.borrow_mut().args = vec![f64::from_bits(u64::MAX)]);
                assert_eq!(invoke(5), 0);
                STATE.with(|s| {
                    assert_eq!(s.borrow().detail, empty_detail());
                    assert_eq!(bits(&s.borrow().out), vec![hash::mix64(u64::MAX)]);
                });
            }
        }
    }
    #[test]
    fn names_follow_c_exports() {
        let source = include_str!("../../capi/src/lib.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        let mut names = Vec::new();
        for tail in source.split("rm_qmc_").skip(1) {
            let name = tail
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap();
            if !name.ends_with("_f32")
                && ![
                    "error_kind",
                    "error_kind_name",
                    "version",
                    "sobol_table_init",
                ]
                .contains(&name)
                && !names.contains(&name)
            {
                names.push(name);
            }
        }
        assert_eq!(FUNCTION_NAMES.len(), 45);
        assert_eq!(names.len(), 45);
        for (name, actual) in names.iter().zip(FUNCTION_NAMES) {
            assert_eq!(*name, actual.to_str().unwrap());
        }
    }
}
