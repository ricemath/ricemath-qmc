//! Numbered WebAssembly calls; see docs/wasm.md for the wire format.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_qmc::{Float, discrepancy as d, discrepancy_periodic as p, hash, lattice as l, owen};
use ricemath_qmc_capi as c;
/// Function numbers, in C source export order, with part 2 additions appended.
pub const FUNCTION_NAMES: [&CStr; 43] = [
    c"radical_inverse",
    c"van_der_corput",
    c"unit_from_u64",
    c"owen_van_der_corput",
    c"nth_prime",
    c"mix64",
    c"dimension_seed",
    c"owen_scramble_u64",
    c"halton_point",
    c"scrambled_radical_inverse",
    c"scrambled_halton_point",
    c"leaped_halton_point",
    c"owen_sobol_point",
    c"hammersley_point",
    c"halton_points",
    c"korobov_generator",
    c"lattice_point",
    c"shifted_lattice_point",
    c"sobol_point",
    c"sobol_point_u64",
    c"sobol_point_u64_with",
    c"sobol_point_with",
    c"sobol_points_with",
    c"l2_star_discrepancy_squared",
    c"centered_discrepancy_squared",
    c"wrap_around_discrepancy_squared",
    c"mixture_discrepancy_squared",
    c"symmetric_discrepancy_squared",
    c"unanchored_discrepancy_squared",
    c"weighted_l2_star_discrepancy_squared",
    c"weighted_centered_discrepancy_squared",
    c"star_discrepancy_1d",
    c"star_discrepancy_2d",
    c"cbc_generator",
    c"lattice_criterion",
    c"embedded_lattice_point",
    c"radical_inverse_exact",
    c"embedded_lattice_point_u64",
    c"permuted_radical_inverse",
    c"permuted_halton_point",
    c"digital_shift_sobol_point",
    c"lms_sobol_point_u64",
    c"lms_sobol_point",
];
/// Malformed wire arguments or a core error with C argument details.
#[derive(Debug)]
pub enum Fault {
    /// Invalid call shape or number.
    BadCall(&'static str),
    /// Core failure, encoded using the C library.
    Core(c::Fault),
}
const LIMIT: usize = 16_777_216;
fn count(x: f64) -> Result<usize, Fault> {
    if !(0.0..=16_777_216.0).contains(&x) || x.fract() != 0.0 {
        return Err(Fault::BadCall("invalid length or integer"));
    }
    // The checked value is an exact integer within the list limit.
    if x == 0.0 {
        return Ok(0);
    }
    let exponent = u32::try_from((x.to_bits() >> 52) & 2047).unwrap_or_default() - 1023;
    usize::try_from(((x.to_bits() & ((1 << 52) - 1)) | (1 << 52)) >> (52 - exponent))
        .map_err(|_| Fault::BadCall("integer overflow"))
}
fn emit<T: Float>(out: &mut Vec<f64>, result: Vec<T>) -> Result<(), Fault> {
    out.extend(result.into_iter().map(Float::to_f64));
    Ok(())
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
    let value = match (function, args) {
        (5, [x]) => f64::from_bits(hash::mix64(x.to_bits())),
        (6, [seed, j]) => f64::from_bits(hash::dimension_seed(seed.to_bits(), count(*j)?)),
        (7, [x, seed]) => f64::from_bits(owen::owen_scramble_u64(x.to_bits(), seed.to_bits())),
        (3, [n, seed]) => owen::owen_van_der_corput::<T>(n.to_bits(), seed.to_bits()).to_f64(),
        (23..=28, [dim, points @ ..]) => {
            let f = match function {
                23 => d::l2_star_discrepancy_squared,
                24 => d::centered_discrepancy_squared,
                25 => p::wrap_around_discrepancy_squared,
                26 => p::mixture_discrepancy_squared,
                27 => d::symmetric_discrepancy_squared,
                _ => d::unanchored_discrepancy_squared,
            };
            core_call!(f(&floats::<T>(points), count(*dim)?); "points", "points_len", "dim", "out")
                .to_f64()
        }
        (29..=30, [dim, len, rest @ ..]) => {
            let (points, weights) = split(rest, *len)?;
            let f = if function == 29 {
                d::weighted_l2_star_discrepancy_squared
            } else {
                d::weighted_centered_discrepancy_squared
            };
            core_call!(f(&floats::<T>(points), count(*dim)?, &floats(weights)); "points", "points_len", "dim", "weights", "weights_len", "out").to_f64()
        }
        (31..=32, [work_len, points @ ..]) => {
            let f = if function == 31 {
                d::star_discrepancy_1d
            } else {
                d::star_discrepancy_2d
            };
            core_call!(f(&floats::<T>(points), &mut vec![T::ZERO; count(*work_len)?]); "points", "points_len", "work", "work_len", "out").to_f64()
        }
        (15, [a, n, len]) => {
            let mut result = vec![0; count(*len)?];
            core_call!(l::korobov_generator(a.to_bits(), n.to_bits(), &mut result); "a", "n_points", "out", "out_len");
            out.extend(result.into_iter().map(f64::from_bits));
            return Ok(());
        }
        (16 | 35 | 37, [n, size, len, generator @ ..]) => {
            let g = integers(generator);
            let mut result = vec![T::ZERO; count(*len)?];
            if function == 16 {
                core_call!(l::lattice_point(n.to_bits(), size.to_bits(), &g, &mut result); "n", "n_points", "generator", "generator_len", "out", "out_len");
            } else {
                let m = u32::try_from(count(*size)?).map_err(|_| Fault::BadCall("m_max"))?;
                if function == 37 {
                    let mut result = vec![0; result.len()];
                    core_call!(l::embedded_lattice_point_u64(n.to_bits(), m, &g, &mut result); "i", "m_max", "generator", "generator_len", "out", "out_len");
                    out.extend(result.into_iter().map(f64::from_bits));
                    return Ok(());
                }
                core_call!(l::embedded_lattice_point(n.to_bits(), m, &g, &mut result); "i", "m_max", "generator", "generator_len", "out", "out_len");
            }
            return emit(out, result);
        }
        (17, [n, size, len, g_len, rest @ ..]) => {
            let (g, shift) = split(rest, *g_len)?;
            let mut result = vec![T::ZERO; count(*len)?];
            core_call!(l::shifted_lattice_point(n.to_bits(), size.to_bits(), &integers(g), &floats(shift), &mut result); "n", "n_points", "generator", "generator_len", "shift", "shift_len", "out", "out_len");
            return emit(out, result);
        }
        (33, [n, len, work_len, weights @ ..]) => {
            let mut result = vec![0; count(*len)?];
            let score = core_call!(l::cbc_generator(n.to_bits(), &floats::<T>(weights), &mut result, &mut vec![T::ZERO; count(*work_len)?]); "n_points", "weights", "weights_len", "out", "out_len", "work", "work_len", "criterion");
            out.extend(result.into_iter().map(f64::from_bits));
            out.push(score.to_f64());
            return Ok(());
        }
        (34, [n, len, rest @ ..]) => {
            let (g, weights) = split(rest, *len)?;
            core_call!(l::lattice_criterion(n.to_bits(), &integers(g), &floats::<T>(weights)); "n_points", "generator", "generator_len", "weights", "weights_len", "out").to_f64()
        }
        _ => return Err(Fault::BadCall("unknown function or wrong argument count")),
    };
    out.push(value);
    Ok(())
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
export!(rm_qmc_wasm_function_count() -> u32, 43);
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
        for function in 0..=43 {
            STATE.with(|s| {
                s.borrow_mut().out.push(1.0);
            });
            assert_eq!(run::<f64>(function), 100);
            STATE.with(|s| assert_eq!(s.borrow().out.len(), 0));
        }
    }
    fn check<T: Float>(id: u32, args: &[f64], expected: &[f64]) {
        let mut out = vec![9.0];
        call::<T>(id, args, &mut out).unwrap();
        assert_eq!(
            out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            "function {id}"
        );
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        assert_eq!(run::<T>(id), 0);
        STATE.with(|s| {
            assert_eq!(s.borrow().detail, empty_detail());
            assert_eq!(
                s.borrow()
                    .out
                    .iter()
                    .map(|x| x.to_bits())
                    .collect::<Vec<_>>(),
                out.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
            );
        });
    }
    macro_rules! valid {
        ($t:ty) => {{
            let b = f64::from_bits;
            let p: [$t; 2] = [0.123456789, 0.876543211];
            let w: [$t; 2] = [0.123456789, 0.876543211];
            let g = [1, 3];
            macro_rules! scalar {
                ($id:expr, $args:expr, $core:expr) => {
                    check::<$t>($id, $args, &[$core.unwrap().to_f64()]);
                };
            }
            scalar!(
                23,
                &[2.0, 0.123456789, 0.876543211],
                d::l2_star_discrepancy_squared(&p, 2)
            );
            scalar!(
                24,
                &[2.0, 0.123456789, 0.876543211],
                d::centered_discrepancy_squared(&p, 2)
            );
            scalar!(
                25,
                &[2.0, 0.123456789, 0.876543211],
                p::wrap_around_discrepancy_squared(&p, 2)
            );
            scalar!(
                26,
                &[2.0, 0.123456789, 0.876543211],
                p::mixture_discrepancy_squared(&p, 2)
            );
            scalar!(
                27,
                &[2.0, 0.123456789, 0.876543211],
                d::symmetric_discrepancy_squared(&p, 2)
            );
            scalar!(
                28,
                &[2.0, 0.123456789, 0.876543211],
                d::unanchored_discrepancy_squared(&p, 2)
            );
            scalar!(
                29,
                &[2.0, 2.0, 0.123456789, 0.876543211, 0.123456789, 0.876543211],
                d::weighted_l2_star_discrepancy_squared(&p, 2, &w)
            );
            scalar!(
                30,
                &[2.0, 2.0, 0.123456789, 0.876543211, 0.123456789, 0.876543211],
                d::weighted_centered_discrepancy_squared(&p, 2, &w)
            );
            scalar!(
                31,
                &[2.0, 0.123456789, 0.876543211],
                d::star_discrepancy_1d(&p, &mut [0.0; 2])
            );
            scalar!(
                32,
                &[2.0, 0.123456789, 0.876543211],
                d::star_discrepancy_2d(&p, &mut [0.0; 2])
            );
            check::<$t>(5, &[b(u64::MAX)], &[b(hash::mix64(u64::MAX))]);
            check::<$t>(
                6,
                &[b(u64::MAX), 5.0],
                &[b(hash::dimension_seed(u64::MAX, 5))],
            );
            check::<$t>(
                7,
                &[b(u64::MAX), b(7)],
                &[b(owen::owen_scramble_u64(u64::MAX, 7))],
            );
            check::<$t>(
                3,
                &[b(u64::MAX), b(7)],
                &[owen::owen_van_der_corput::<$t>(u64::MAX, 7).to_f64()],
            );
            let mut ints = [0; 2];
            l::korobov_generator(3, 16, &mut ints).unwrap();
            check::<$t>(15, &[b(3), b(16), 2.0], &ints.map(b));
            let mut out: [$t; 2] = [0.0; 2];
            l::lattice_point(u64::MAX, 16, &g, &mut out).unwrap();
            check::<$t>(
                16,
                &[b(u64::MAX), b(16), 2.0, b(1), b(3)],
                &out.map(Float::to_f64),
            );
            l::shifted_lattice_point(5, 16, &g, &w, &mut out).unwrap();
            check::<$t>(
                17,
                &[b(5), b(16), 2.0, 2.0, b(1), b(3), 0.123456789, 0.876543211],
                &out.map(Float::to_f64),
            );
            scalar!(
                34,
                &[b(4), 2.0, b(1), b(3), 0.123456789, 0.876543211],
                l::lattice_criterion(4, &g, &w)
            );
            let score = l::cbc_generator(4, &w, &mut ints, &mut [0.0; 4]).unwrap();
            check::<$t>(
                33,
                &[b(4), 2.0, 4.0, 0.123456789, 0.876543211],
                &[b(ints[0]), b(ints[1]), score.to_f64()],
            );
            l::embedded_lattice_point(5, 6, &g, &mut out).unwrap();
            check::<$t>(35, &[b(5), 6.0, 2.0, b(1), b(3)], &out.map(Float::to_f64));
            l::embedded_lattice_point_u64(5, 6, &g, &mut ints).unwrap();
            check::<$t>(37, &[b(5), 6.0, 2.0, b(1), b(3)], &ints.map(b));
        }};
    }
    #[test]
    fn valid_f64() {
        valid!(f64);
    }
    #[test]
    fn valid_f32() {
        valid!(f32);
    }
    #[test]
    fn errors_and_limits() {
        for (id, args, code, field) in [
            (23, vec![0.0, 0.5], 769, "dim"),
            (25, vec![0.0, 0.5], 769, "dim"),
            (
                16,
                vec![f64::from_bits(1), 0.0, 1.0, f64::from_bits(1)],
                513,
                "n_points",
            ),
        ] {
            for f in [run::<f64>, run::<f32>] {
                STATE.with(|s| s.borrow_mut().args.clone_from(&args));
                assert_eq!(f(id), code);
                STATE.with(|s| {
                    let s = s.borrow();
                    assert_eq!(s.out.len(), 0);
                    assert_eq!(s.detail.code, code);
                    assert_eq!(
                        s.detail
                            .field
                            .iter()
                            .take(field.len())
                            .map(|v| v.to_ne_bytes()[0])
                            .collect::<Vec<_>>(),
                        field.as_bytes()
                    );
                });
            }
        }
        assert_eq!(rm_qmc_wasm_args(16_777_217), 0);
        assert_eq!(run::<f64>(5), 100);
        rm_qmc_wasm_args(0);
        for args in [&[f64::NAN][..], &[-1.0], &[0.5], &[f64::INFINITY]] {
            assert!(call::<f64>(23, args, &mut Vec::new()).is_err());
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
        assert_eq!(FUNCTION_NAMES.len(), 43);
        assert_eq!(names.len(), 38);
        for (name, actual) in names.iter().zip(FUNCTION_NAMES) {
            assert_eq!(*name, actual.to_str().unwrap());
        }
    }
}
