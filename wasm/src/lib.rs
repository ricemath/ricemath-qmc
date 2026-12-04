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
            out.extend(result.into_iter().map(Float::to_f64));
            return Ok(());
        }
        (17, [n, size, len, g_len, rest @ ..]) => {
            let (g, shift) = split(rest, *g_len)?;
            let mut result = vec![T::ZERO; count(*len)?];
            core_call!(l::shifted_lattice_point(n.to_bits(), size.to_bits(), &integers(g), &floats(shift), &mut result); "n", "n_points", "generator", "generator_len", "shift", "shift_len", "out", "out_len");
            out.extend(result.into_iter().map(Float::to_f64));
            return Ok(());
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
        .map_or(0, address(|n| n.as_ptr()))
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
}
