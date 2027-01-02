//! Stateless C interface. Outputs are written only on code 0; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_qmc::Error;
use ricemath_qmc::ExactNumber;
// The core functions return errors and do not panic. A static library is the last Rust
// artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_QMC_OK: i32 = 0;
/// Core `Error::InvalidInput`.
pub const RM_QMC_INVALID_INPUT: i32 = 1;
/// Core `Error::LengthMismatch`.
pub const RM_QMC_LENGTH_MISMATCH: i32 = 2;
/// Null output pointer.
pub const RM_QMC_NULL_POINTER: i32 = 3;
/// A caught panic.
pub const RM_QMC_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_QMC_UNKNOWN_ERROR: i32 = 5;
/// Maximum supported dimension.
pub const RM_QMC_MAX_DIMENSION: usize = ricemath_qmc::MAX_DIMENSION;
/// Exact numerator and denominator as low and high 64-bit halves.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmQmcFraction {
    /// Low numerator half.
    pub num_lo: u64,
    /// High numerator half.
    pub num_hi: u64,
    /// Low denominator half.
    pub den_lo: u64,
    /// High denominator half.
    pub den_hi: u64,
}
/// An exact ratio `num / den` of the `_ratio` forms. A denominator 0 is an error.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}
/// Caller-owned error details; numeric fields are valid only when their `set` bit is present.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmQmcErrorDetail {
    /// Status code returned by the call.
    pub code: i32,
    /// Bit mask of valid numeric fields.
    pub set: u32,
    /// Expected length.
    pub expected: u64,
    /// Observed length.
    pub found: u64,
    /// Reserved index (zero for current errors).
    pub index: u64,
    /// Reserved expected value (zero for current errors).
    pub expected_value: f64,
    /// Reserved observed value (zero for current errors).
    pub found_value: f64,
    /// Core field name, UTF-8 and null terminated.
    pub field: [c_char; 32],
    /// Core reason, UTF-8 and null terminated.
    pub reason: [c_char; 128],
}
/// The expected length is present.
pub const RM_QMC_DETAIL_EXPECTED: u32 = 1;
/// The observed length is present.
pub const RM_QMC_DETAIL_FOUND: u32 = 2;
/// The index is present.
pub const RM_QMC_DETAIL_INDEX: u32 = 4;
/// The expected value is present.
pub const RM_QMC_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The observed value is present.
pub const RM_QMC_DETAIL_FOUND_VALUE: u32 = 16;
const EMPTY_DETAIL: RmQmcErrorDetail = RmQmcErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
/// Compact error carried until the C boundary writes the caller's detail.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    expected: Option<u64>,
    found: Option<u64>,
}
/// Preserve the core field name and reason alongside the C argument code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let mut fault = Fault {
        code: error_code(e, inputs),
        field: "",
        reason: "",
        expected: None,
        found: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::LengthMismatch {
            name,
            expected,
            got,
        } => {
            fault.field = name;
            fault.expected = u64::try_from(*expected).ok();
            fault.found = u64::try_from(*got).ok();
        }
        _ => {}
    }
    fault
}
/// Preserve integer-valued ratios exactly; round other ratios once.
fn ratio_to_f64(value: RmRatio) -> Option<f64> {
    let num = value.num.unsigned_abs();
    let den = value.den.unsigned_abs();
    if num.checked_rem(den) == Some(0) {
        let magnitude = (num / den).to_f64()?;
        Some(if (value.num < 0) == (value.den < 0) {
            magnitude
        } else {
            -magnitude
        })
    } else {
        (value.num, value.den).to_f64()
    }
}
/// Round each number of `from` one time to `f64` into the front of `work`; give the rest of `work`.
fn widen<'a, T: Copy>(
    from: &[T],
    work: &'a mut [f64],
    name: &'static str,
    inputs: &[&str],
    to_f64: impl Fn(T) -> Option<f64>,
) -> Result<(&'a mut [f64], &'a mut [f64]), Fault> {
    let refuse = |field: &'static str, reason: &'static str| Fault {
        code: RM_QMC_INVALID_INPUT + inputs.iter().position(|n| *n == field).map_or(0, position),
        field,
        reason,
        expected: None,
        found: None,
    };
    let (to, rest) = work
        .split_at_mut_checked(from.len())
        .ok_or_else(|| refuse("work", "must have a place for each number of the lists"))?;
    for (y, x) in to.iter_mut().zip(from) {
        *y = to_f64(*x).ok_or_else(|| {
            refuse(
                name,
                "must be an integer that `f64` holds, or a ratio with a denominator other than 0",
            )
        })?;
    }
    Ok((to, rest))
}
fn copy_text(text: &str, out: &mut [c_char]) {
    let mut len = text.len().min(out.len().saturating_sub(1));
    while !text.is_char_boundary(len) {
        len -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(text.bytes().take(len)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
impl Fault {
    /// Build a fully initialized detail, truncating text only at UTF-8 boundaries.
    #[must_use]
    pub fn detail(&self) -> RmQmcErrorDetail {
        let mut d = EMPTY_DETAIL;
        d.code = self.code;
        if let Some(value) = self.expected {
            d.expected = value;
            d.set |= RM_QMC_DETAIL_EXPECTED;
        }
        if let Some(value) = self.found {
            d.found = value;
            d.set |= RM_QMC_DETAIL_FOUND;
        }
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn finish(result: Result<(), Fault>, detail: *mut RmQmcErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| EMPTY_DETAIL);
    if !detail.is_null() {
        // SAFETY: the C caller supplies aligned exclusive storage for one detail, with no overlap.
        unsafe {
            detail.write(value);
        }
    }
    value.code
}
fn null_fault(k: usize, inputs: &[&'static str]) -> Fault {
    Fault {
        code: null_code(k),
        field: inputs.get(k).copied().unwrap_or_default(),
        reason: "the pointer is null",
        expected: None,
        found: None,
    }
}
fn position(k: usize) -> i32 {
    i32::try_from(k.saturating_add(1).saturating_mul(256)).unwrap_or_default()
}
/// Encode the core error kind and its argument position, when known.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_QMC_INVALID_INPUT, name),
        Error::LengthMismatch { name, .. } => (RM_QMC_LENGTH_MISMATCH, name),
        _ => return RM_QMC_UNKNOWN_ERROR,
    };
    kind + inputs.iter().position(|v| v == name).map_or(0, position)
}
/// Encode a null output at argument position `k` (zero based).
#[must_use]
pub fn null_code(k: usize) -> i32 {
    RM_QMC_NULL_POINTER + position(k)
}
/// Split an exact fraction into C integer halves.
#[must_use]
pub fn fraction_of(v: (u128, u128)) -> RmQmcFraction {
    RmQmcFraction {
        num_lo: u64::try_from(v.0 & u128::from(u64::MAX)).unwrap_or_default(),
        num_hi: u64::try_from(v.0 >> 64).unwrap_or_default(),
        den_lo: u64::try_from(v.1 & u128::from(u64::MAX)).unwrap_or_default(),
        den_hi: u64::try_from(v.1 >> 64).unwrap_or_default(),
    }
}
/// Reassemble an exact fraction from C integer halves.
#[must_use]
pub fn fraction_value(f: &RmQmcFraction) -> (u128, u128) {
    (
        u128::from(f.num_lo) | (u128::from(f.num_hi) << 64),
        u128::from(f.den_lo) | (u128::from(f.den_hi) << 64),
    )
}
/// Extract the error kind from a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_qmc_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return a static null-terminated error kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_qmc_error_kind_name(code: i32) -> *const c_char {
    match rm_qmc_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"length_mismatch",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: [u8; ricemath_qmc::VERSION.len() + 1] = const {
    let mut bytes = [0; ricemath_qmc::VERSION.len() + 1];
    let mut source = ricemath_qmc::VERSION.as_bytes();
    let mut target: &mut [u8] = &mut bytes;
    while let (Some((first, rest)), Some((slot, remaining))) =
        (source.split_first(), target.split_first_mut())
    {
        *slot = *first;
        source = rest;
        target = remaining;
    }
    bytes
};
/// Return the static null-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_qmc_version() -> *const c_char {
    VERSION.as_ptr().cast::<c_char>()
}
fn caught<V>(f: impl FnOnce() -> Result<V, Error>, inputs: &[&str]) -> Result<V, Fault> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| Fault {
        code: RM_QMC_PANIC,
        field: "",
        reason: "the library had an internal error",
        expected: None,
        found: None,
    })?;
    #[cfg(not(feature = "std"))]
    let result = f();
    result.map_err(|e| fault_of(&e, inputs))
}
fn run<V>(
    out: *mut V,
    out_pos: usize,
    inputs: &[&'static str],
    f: impl FnOnce() -> Result<V, Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null_fault(out_pos, inputs));
    }
    let value = caught(f, inputs)?;
    // SAFETY: the C caller supplies aligned writable storage for one V.
    unsafe {
        out.write(value);
    }
    Ok(())
}
fn run_point<T>(
    out: *mut T,
    out_len: usize,
    out_pos: usize,
    inputs: &[&'static str],
    f: impl FnOnce(&mut [T]) -> Result<(), Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null_fault(out_pos, inputs));
    }
    caught(
        || {
            // SAFETY: the C caller supplies exclusive aligned storage for out_len elements,
            // within one allocation and isize::MAX bytes, including a non-null pointer at length zero.
            let slice = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
            f(slice)
        },
        inputs,
    )
}
trait IntoResult<V> {
    fn into_result(self) -> Result<V, Error>;
}
impl<V> IntoResult<V> for Result<V, Error> {
    fn into_result(self) -> Result<V, Error> {
        self
    }
}
macro_rules! plain_result {
    ($($t:ty),*) => { $(impl IntoResult<$t> for $t {
        fn into_result(self) -> Result<$t, Error> { Ok(self) }
    })* };
}
plain_result!(f64, f32, u64, u32);
macro_rules! float_fn {
    ($doc:literal, $f64:ident, $f32:ident, $($core:ident)::+, ($($arg:ident: $ty:ty),*)) => {
        int_fn!($doc, $f64, $($core)::+::<f64>, ($($arg: $ty),*), f64);
        int_fn!($doc, $f32, $($core)::+::<f32>, ($($arg: $ty),*), f32);
    };
}
macro_rules! int_fn {
    ($doc:literal, $name:ident, $core:path, ($($arg:ident: $ty:ty),*), $t:ty) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must be null or aligned and writable for one output, exclusively for this call.
        /// `detail` is null or aligned and writable for one struct, overlapping no other argument.
        /// Use one detail struct per call in progress; this is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* out: *mut $t, detail: *mut RmQmcErrorDetail) -> i32 {
            let inputs = &[$(stringify!($arg),)* "out"];
            finish(run(out, inputs.len() - 1, inputs, || IntoResult::<$t>::into_result($core($($arg),*))), detail)
        }
    };
}
macro_rules! float_point {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, ($($arg:ident: $ty:ty),*)) => {
        float_point!(@one $doc, $f64, $core, ($($arg: $ty),*), f64);
        float_point!(@one $doc, $f32, $core, ($($arg: $ty),*), f32);
    };
    (@one $doc:literal, $name:ident, $core:path, ($($arg:ident: $ty:ty),*), $t:ty) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must be null or exclusive, aligned, writable storage for `out_len` elements
        /// in one allocation, at most `isize::MAX` bytes. A zero length still requires alignment.
        /// `detail` is null or aligned and writable for one struct, overlapping no other argument.
        /// Use one detail struct per call in progress; this is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* out: *mut $t, out_len: usize, detail: *mut RmQmcErrorDetail) -> i32 {
            let inputs = &[$(stringify!($arg),)* "out", "out_len"];
            finish(run_point(out, out_len, inputs.len() - 2, inputs, |slice| $core($($arg,)* slice)), detail)
        }
    };
}
float_fn!("Compute the radical inverse.", rm_qmc_radical_inverse, rm_qmc_radical_inverse_f32, ricemath_qmc::radical::radical_inverse, (n: u64, base: u32));
float_fn!("Compute the van der Corput sequence.", rm_qmc_van_der_corput, rm_qmc_van_der_corput_f32, ricemath_qmc::radical::van_der_corput, (n: u64));
float_fn!("Convert a fixed-point coordinate.", rm_qmc_unit_from_u64, rm_qmc_unit_from_u64_f32, ricemath_qmc::radical::unit_from_u64, (x: u64));
float_fn!("Compute the Owen scrambled van der Corput sequence.", rm_qmc_owen_van_der_corput, rm_qmc_owen_van_der_corput_f32, ricemath_qmc::owen::owen_van_der_corput, (n: u64, seed: u64));
int_fn!("Return the prime at a zero-based index.", rm_qmc_nth_prime, ricemath_qmc::halton::nth_prime, (j: usize), u32);
int_fn!("Mix a 64-bit integer.", rm_qmc_mix64, ricemath_qmc::hash::mix64, (x: u64), u64);
int_fn!("Compute a dimension seed.", rm_qmc_dimension_seed, ricemath_qmc::hash::dimension_seed, (seed: u64, j: usize), u64);
int_fn!("Owen scramble a fixed-point coordinate.", rm_qmc_owen_scramble_u64, ricemath_qmc::owen::owen_scramble_u64, (x: u64, seed: u64), u64);
float_point!("Write a Halton point.", rm_qmc_halton_point, rm_qmc_halton_point_f32, ricemath_qmc::halton::halton_point, (n: u64));
macro_rules! int_point {
    ($doc:literal, $name:ident, $core:path, ($($arg:ident: $ty:ty),*)) => {
        float_point!(@one $doc, $name, $core, ($($arg: $ty),*), u64);
    };
}
float_fn!("Write a scrambled radical inverse in [0, 1). C arguments follow Rust order, then out and detail.", rm_qmc_scrambled_radical_inverse, rm_qmc_scrambled_radical_inverse_f32, ricemath_qmc::permuted::scrambled_radical_inverse, (n: u64, base: u32, seed: u64));
float_point!("Write a scrambled Halton point in [0, 1). C order is n, seed, out, `out_len`, detail.", rm_qmc_scrambled_halton_point, rm_qmc_scrambled_halton_point_f32, ricemath_qmc::permuted::scrambled_halton_point, (n: u64, seed: u64));
float_point!("Write a leaped Halton point in [0, 1). C order is n, leap, out, `out_len`, detail.", rm_qmc_leaped_halton_point, rm_qmc_leaped_halton_point_f32, ricemath_qmc::permuted::leaped_halton_point, (n: u64, leap: u64));
float_point!("Write an Owen-scrambled Sobol point in [0, 1). C order is n, seed, out, `out_len`, detail.", rm_qmc_owen_sobol_point, rm_qmc_owen_sobol_point_f32, ricemath_qmc::owen_sobol::owen_sobol_point, (n: u64, seed: u64));
float_point!("Write a Hammersley point in [0, 1). C order is i, `n_points`, out, `out_len`, detail.", rm_qmc_hammersley_point, rm_qmc_hammersley_point_f32, ricemath_qmc::batch::hammersley_point, (i: u64, n_points: u64));
float_point!("Write Halton points in [0, 1), row by row. C order is start, dim, out, `out_len`, detail; `out_len` is point count times dim.", rm_qmc_halton_points, rm_qmc_halton_points_f32, ricemath_qmc::batch::halton_points, (start: u64, dim: usize));
int_point!("Write a Korobov generator. C order is a, `n_points`, out, `out_len`, detail (Rust order with the slice as pointer and length).", rm_qmc_korobov_generator, ricemath_qmc::lattice::korobov_generator, (a: u64, n_points: u64));
const LATTICE_INPUTS: &[&str] = &[
    "n",
    "n_points",
    "generator",
    "generator_len",
    "out",
    "out_len",
];
const SHIFTED_INPUTS: &[&str] = &[
    "n",
    "n_points",
    "generator",
    "generator_len",
    "shift",
    "shift_len",
    "out",
    "out_len",
];
fn lattice<T: ricemath_qmc::Float>(
    n: u64,
    n_points: u64,
    generator: &[u64],
    out: *mut T,
    out_len: usize,
) -> Result<(), Fault> {
    run_point(out, out_len, 4, LATTICE_INPUTS, |slice| {
        ricemath_qmc::lattice::lattice_point(n, n_points, generator, slice)
    })
}
fn shifted_lattice<T: ricemath_qmc::Float>(
    n: u64,
    n_points: u64,
    generator: &[u64],
    shift: &[T],
    out: *mut T,
    out_len: usize,
) -> Result<(), Fault> {
    run_point(out, out_len, 6, SHIFTED_INPUTS, |slice| {
        ricemath_qmc::lattice::shifted_lattice_point(n, n_points, generator, shift, slice)
    })
}
/// Write a lattice point, with coordinates in `[0, 1)`.
/// C arguments follow Rust order; each slice becomes a pointer and length, followed by detail.
/// # Safety
/// Input pointers are null or aligned, readable slices of their stated lengths in one allocation,
/// at most `isize::MAX` bytes. Null pointers return an error, also at length zero.
/// `out` is null or exclusive aligned writable storage for `out_len` elements in one allocation,
/// at most `isize::MAX` bytes, and does not overlap inputs, including at length zero.
/// `detail` is null or aligned writable storage for one struct, overlapping no other argument.
/// Use one detail struct per call in progress; this is not checked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_qmc_lattice_point(
    n: u64,
    n_points: u64,
    generator: *const u64,
    generator_len: usize,
    out: *mut f64,
    out_len: usize,
    detail: *mut RmQmcErrorDetail,
) -> i32 {
    let result = if generator.is_null() {
        Err(null_fault(2, LATTICE_INPUTS))
    } else if out.is_null() {
        Err(null_fault(4, LATTICE_INPUTS))
    } else {
        // SAFETY: the caller guarantees aligned readable input storage of the stated length.
        let generator = unsafe { core::slice::from_raw_parts(generator, generator_len) };
        lattice(n, n_points, generator, out, out_len)
    };
    finish(result, detail)
}
/// Write a lattice point, with coordinates in `[0, 1)`.
/// C arguments follow Rust order; each slice becomes a pointer and length, followed by detail.
/// # Safety
/// Input pointers are null or aligned, readable slices of their stated lengths in one allocation,
/// at most `isize::MAX` bytes. Null pointers return an error, also at length zero.
/// `out` is null or exclusive aligned writable storage for `out_len` elements in one allocation,
/// at most `isize::MAX` bytes, and does not overlap inputs, including at length zero.
/// `detail` is null or aligned writable storage for one struct, overlapping no other argument.
/// Use one detail struct per call in progress; this is not checked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_qmc_lattice_point_f32(
    n: u64,
    n_points: u64,
    generator: *const u64,
    generator_len: usize,
    out: *mut f32,
    out_len: usize,
    detail: *mut RmQmcErrorDetail,
) -> i32 {
    let result = if generator.is_null() {
        Err(null_fault(2, LATTICE_INPUTS))
    } else if out.is_null() {
        Err(null_fault(4, LATTICE_INPUTS))
    } else {
        // SAFETY: the caller guarantees aligned readable input storage of the stated length.
        let generator = unsafe { core::slice::from_raw_parts(generator, generator_len) };
        lattice(n, n_points, generator, out, out_len)
    };
    finish(result, detail)
}
/// Write a shifted lattice point, with coordinates in `[0, 1)`.
/// C arguments follow Rust order; each slice becomes a pointer and length, followed by detail.
/// # Safety
/// Input pointers are null or aligned, readable slices of their stated lengths in one allocation,
/// at most `isize::MAX` bytes. Null pointers return an error, also at length zero.
/// `out` is null or exclusive aligned writable storage for `out_len` elements in one allocation,
/// at most `isize::MAX` bytes, and does not overlap inputs, including at length zero.
/// `detail` is null or aligned writable storage for one struct, overlapping no other argument.
/// Use one detail struct per call in progress; this is not checked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_qmc_shifted_lattice_point(
    n: u64,
    n_points: u64,
    generator: *const u64,
    generator_len: usize,
    shift: *const f64,
    shift_len: usize,
    out: *mut f64,
    out_len: usize,
    detail: *mut RmQmcErrorDetail,
) -> i32 {
    let result = if generator.is_null() {
        Err(null_fault(2, SHIFTED_INPUTS))
    } else if shift.is_null() {
        Err(null_fault(4, SHIFTED_INPUTS))
    } else if out.is_null() {
        Err(null_fault(6, SHIFTED_INPUTS))
    } else {
        // SAFETY: the caller guarantees aligned readable input storage of the stated length.
        let generator = unsafe { core::slice::from_raw_parts(generator, generator_len) };
        // SAFETY: the caller guarantees aligned readable shift storage of the stated length.
        let shift = unsafe { core::slice::from_raw_parts(shift, shift_len) };
        shifted_lattice(n, n_points, generator, shift, out, out_len)
    };
    finish(result, detail)
}
/// Write a shifted lattice point, with coordinates in `[0, 1)`.
/// C arguments follow Rust order; each slice becomes a pointer and length, followed by detail.
/// # Safety
/// Input pointers are null or aligned, readable slices of their stated lengths in one allocation,
/// at most `isize::MAX` bytes. Null pointers return an error, also at length zero.
/// `out` is null or exclusive aligned writable storage for `out_len` elements in one allocation,
/// at most `isize::MAX` bytes, and does not overlap inputs, including at length zero.
/// `detail` is null or aligned writable storage for one struct, overlapping no other argument.
/// Use one detail struct per call in progress; this is not checked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_qmc_shifted_lattice_point_f32(
    n: u64,
    n_points: u64,
    generator: *const u64,
    generator_len: usize,
    shift: *const f32,
    shift_len: usize,
    out: *mut f32,
    out_len: usize,
    detail: *mut RmQmcErrorDetail,
) -> i32 {
    let result = if generator.is_null() {
        Err(null_fault(2, SHIFTED_INPUTS))
    } else if shift.is_null() {
        Err(null_fault(4, SHIFTED_INPUTS))
    } else if out.is_null() {
        Err(null_fault(6, SHIFTED_INPUTS))
    } else {
        // SAFETY: the caller guarantees aligned readable input storage of the stated length.
        let generator = unsafe { core::slice::from_raw_parts(generator, generator_len) };
        // SAFETY: the caller guarantees aligned readable shift storage of the stated length.
        let shift = unsafe { core::slice::from_raw_parts(shift, shift_len) };
        shifted_lattice(n, n_points, generator, shift, out, out_len)
    };
    finish(result, detail)
}
/// Capacity of the caller-owned Sobol table, in dimensions.
pub const RM_QMC_SOBOL_TABLE_CAPACITY: usize = 64;
/// Opaque storage of one `SobolTable<64>`; size 32776, alignment 8. C must not read or write it.
#[repr(C)]
#[derive(Debug)]
pub struct RmQmcSobolTable {
    storage: [u64; 4097],
}
const _: () = {
    assert!(size_of::<ricemath_qmc::sobol_table::SobolTable<64>>() == size_of::<RmQmcSobolTable>());
    assert!(
        align_of::<ricemath_qmc::sobol_table::SobolTable<64>>() <= align_of::<RmQmcSobolTable>()
    );
};
float_point!("Write a Sobol point in [0, 1). C order is n, out, `out_len`, detail.", rm_qmc_sobol_point, rm_qmc_sobol_point_f32, ricemath_qmc::sobol::sobol_point, (n: u64));
int_point!("Write a fixed-point Sobol point. C order is n, out, `out_len`, detail.", rm_qmc_sobol_point_u64, ricemath_qmc::sobol::sobol_point_u64, (n: u64));
/// Derive a Sobol table of `dim` dimensions (at most 64) in caller-owned storage.
/// # Safety
/// `out` is null or aligned (8) writable storage for one table, exclusive for this call.
/// `detail` is null or aligned writable storage for one struct, overlapping no other argument.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_qmc_sobol_table_init(
    dim: usize,
    out: *mut RmQmcSobolTable,
    detail: *mut RmQmcErrorDetail,
) -> i32 {
    let result = run(
        out.cast::<ricemath_qmc::sobol_table::SobolTable<64>>(),
        1,
        &["dim", "out"],
        || ricemath_qmc::sobol_table::SobolTable::<64>::new(dim),
    );
    finish(result, detail)
}
fn with_table<T>(
    table: *const RmQmcSobolTable,
    out: *mut T,
    out_len: usize,
    inputs: &[&'static str],
    f: impl FnOnce(&ricemath_qmc::sobol_table::SobolTable<64>, &mut [T]) -> Result<(), Error>,
) -> Result<(), Fault> {
    if table.is_null() {
        return Err(null_fault(0, inputs));
    }
    // SAFETY: the caller guarantees `table` was written by `rm_qmc_sobol_table_init` with code 0.
    let table = unsafe { &*table.cast::<ricemath_qmc::sobol_table::SobolTable<64>>() };
    run_point(out, out_len, inputs.len() - 2, inputs, |slice| {
        f(table, slice)
    })
}
macro_rules! table_point {
    ($doc:literal, $name:ident, $t:ty, $core:path, ($($arg:ident: $ty:ty),*)) => {
        #[doc = $doc]
        /// # Safety
        /// `table` must have been written by `rm_qmc_sobol_table_init` with code 0 and not changed
        /// since; this is not checked. `out` is null or exclusive aligned writable storage for
        /// `out_len` elements. `detail` is null or aligned writable storage for one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(table: *const RmQmcSobolTable, $($arg: $ty,)* out: *mut $t, out_len: usize, detail: *mut RmQmcErrorDetail) -> i32 {
            let inputs = &["table", $(stringify!($arg),)* "out", "out_len"];
            finish(with_table(table, out, out_len, inputs, |t, slice| $core(t, $($arg,)* slice)), detail)
        }
    };
}
table_point!("Write a fixed-point Sobol point from a table. C order is table, n, out, `out_len`, detail.", rm_qmc_sobol_point_u64_with, u64, ricemath_qmc::sobol::sobol_point_u64_with, (n: u64));
table_point!("Write a Sobol point from a table. C order is table, n, out, `out_len`, detail.", rm_qmc_sobol_point_with, f64, ricemath_qmc::sobol::sobol_point_with, (n: u64));
table_point!("Write a Sobol point from a table. C order is table, n, out, `out_len`, detail.", rm_qmc_sobol_point_with_f32, f32, ricemath_qmc::sobol::sobol_point_with, (n: u64));
table_point!("Write Sobol points from a table, row by row; `out_len` is count times the table dimension.", rm_qmc_sobol_points_with, f64, ricemath_qmc::sobol::sobol_points_with, (start: u64, count: usize));
table_point!("Write Sobol points from a table, row by row; `out_len` is count times the table dimension.", rm_qmc_sobol_points_with_f32, f32, ricemath_qmc::sobol::sobol_points_with, (start: u64, count: usize));
macro_rules! float_disc {
    ($doc:literal, $f64:ident, $f32:ident, $core:path) => {
        float_disc!(@one $doc, $f64, $core, f64);
        float_disc!(@one $doc, $f32, $core, f32);
    };
    (@one $doc:literal, $name:ident, $core:path, $t:ty) => {
        #[doc = $doc]
        /// The result is the square of the discrepancy. `points` holds the points row by row,
        /// `dim` coordinates each.
        /// # Safety
        /// `points` is null or aligned readable storage for `points_len` elements; null returns an
        /// error also at length zero. `out` is null or aligned exclusive writable storage for one
        /// value. `detail` is null or aligned writable storage for one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(points: *const $t, points_len: usize, dim: usize, out: *mut $t, detail: *mut RmQmcErrorDetail) -> i32 {
            const INPUTS: &[&str] = &["points", "points_len", "dim", "out"];
            let result = if points.is_null() {
                Err(null_fault(0, INPUTS))
            } else {
                // SAFETY: the caller guarantees aligned readable storage of the stated length.
                let points = unsafe { core::slice::from_raw_parts(points, points_len) };
                run(out, 3, INPUTS, || $core(points, dim))
            };
            finish(result, detail)
        }
    };
}
float_disc!(
    "Compute the squared L2 star discrepancy.",
    rm_qmc_l2_star_discrepancy_squared,
    rm_qmc_l2_star_discrepancy_squared_f32,
    ricemath_qmc::discrepancy::l2_star_discrepancy_squared
);
float_disc!(
    "Compute the squared centered discrepancy.",
    rm_qmc_centered_discrepancy_squared,
    rm_qmc_centered_discrepancy_squared_f32,
    ricemath_qmc::discrepancy::centered_discrepancy_squared
);
float_disc!(
    "Compute the squared wrap-around discrepancy.",
    rm_qmc_wrap_around_discrepancy_squared,
    rm_qmc_wrap_around_discrepancy_squared_f32,
    ricemath_qmc::discrepancy_periodic::wrap_around_discrepancy_squared
);
float_disc!(
    "Compute the squared mixture discrepancy.",
    rm_qmc_mixture_discrepancy_squared,
    rm_qmc_mixture_discrepancy_squared_f32,
    ricemath_qmc::discrepancy_periodic::mixture_discrepancy_squared
);
// Buffer exports share pointer validation and preserve the core argument order.
macro_rules! buffer_slice {
    (read, $ptr:ident, $len:ident) => {
        // SAFETY: all nulls were checked; the caller guarantees aligned readable storage.
        unsafe { core::slice::from_raw_parts($ptr, $len) }
    };
    (write, $ptr:ident, $len:ident) => {
        // SAFETY: all nulls were checked; the caller guarantees exclusive aligned storage.
        unsafe { core::slice::from_raw_parts_mut($ptr, $len) }
    };
}
macro_rules! buffer_result {
    ($inputs:ident, $call:expr, $out:ident) => {
        run($out, $inputs.len() - 1, $inputs, || $call)
    };
    ($inputs:ident, $call:expr) => {
        caught(|| $call, $inputs)
    };
}
macro_rules! buffer_fn {
    ($doc:literal, $name:ident, $core:path, ($($arg:ident: $ty:ty),*),
     ($($mode:ident $ptr:ident $len:ident),*), ($($call:ident),*), ($($out:ident)?)) => {
        #[doc = $doc]
        /// # Safety
        /// Every pointer is null or aligned storage for its stated element count in one allocation,
        /// at most `isize::MAX` bytes, also at length zero. Inputs are readable; mutable buffers
        /// and scalar outputs are exclusive and writable, overlapping no other argument.
        /// `detail` is null or aligned exclusive writable storage for one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* detail: *mut RmQmcErrorDetail) -> i32 {
            let inputs = &[$(stringify!($arg)),*];
            let result = (|| {
                for (name, null) in [$( (stringify!($ptr), $ptr.is_null()), )* $( (stringify!($out), $out.is_null()), )?] {
                    if null {
                        return Err(null_fault(inputs.iter().position(|n| *n == name).unwrap_or_default(), inputs));
                    }
                }
                $(let $ptr = buffer_slice!($mode, $ptr, $len);)*
                buffer_result!(inputs, $core($($call),*) $(, $out)?)
            })();
            finish(result, detail)
        }
    };
}
float_disc!(
    "Compute the symmetric discrepancy squared.",
    rm_qmc_symmetric_discrepancy_squared,
    rm_qmc_symmetric_discrepancy_squared_f32,
    ricemath_qmc::discrepancy::symmetric_discrepancy_squared
);
float_disc!(
    "Compute the unanchored discrepancy squared.",
    rm_qmc_unanchored_discrepancy_squared,
    rm_qmc_unanchored_discrepancy_squared_f32,
    ricemath_qmc::discrepancy::unanchored_discrepancy_squared
);
buffer_fn!("Call core `weighted_l2_star_discrepancy_squared` with caller-owned buffers.", rm_qmc_weighted_l2_star_discrepancy_squared, ricemath_qmc::discrepancy::weighted_l2_star_discrepancy_squared, (points: *const f64, points_len: usize, dim: usize, weights: *const f64, weights_len: usize, out: *mut f64), (read points points_len, read weights weights_len), (points, dim, weights), (out));
buffer_fn!("Call core `weighted_l2_star_discrepancy_squared` with caller-owned buffers.", rm_qmc_weighted_l2_star_discrepancy_squared_f32, ricemath_qmc::discrepancy::weighted_l2_star_discrepancy_squared, (points: *const f32, points_len: usize, dim: usize, weights: *const f32, weights_len: usize, out: *mut f32), (read points points_len, read weights weights_len), (points, dim, weights), (out));
buffer_fn!("Call core `weighted_centered_discrepancy_squared` with caller-owned buffers.", rm_qmc_weighted_centered_discrepancy_squared, ricemath_qmc::discrepancy::weighted_centered_discrepancy_squared, (points: *const f64, points_len: usize, dim: usize, weights: *const f64, weights_len: usize, out: *mut f64), (read points points_len, read weights weights_len), (points, dim, weights), (out));
buffer_fn!("Call core `weighted_centered_discrepancy_squared` with caller-owned buffers.", rm_qmc_weighted_centered_discrepancy_squared_f32, ricemath_qmc::discrepancy::weighted_centered_discrepancy_squared, (points: *const f32, points_len: usize, dim: usize, weights: *const f32, weights_len: usize, out: *mut f32), (read points points_len, read weights weights_len), (points, dim, weights), (out));
buffer_fn!("Call core `star_discrepancy_1d` with caller-owned buffers.", rm_qmc_star_discrepancy_1d, ricemath_qmc::discrepancy::star_discrepancy_1d, (points: *const f64, points_len: usize, work: *mut f64, work_len: usize, out: *mut f64), (read points points_len, write work work_len), (points, work), (out));
buffer_fn!("Call core `star_discrepancy_1d` with caller-owned buffers.", rm_qmc_star_discrepancy_1d_f32, ricemath_qmc::discrepancy::star_discrepancy_1d, (points: *const f32, points_len: usize, work: *mut f32, work_len: usize, out: *mut f32), (read points points_len, write work work_len), (points, work), (out));
buffer_fn!("Call core `star_discrepancy_2d` with caller-owned buffers.", rm_qmc_star_discrepancy_2d, ricemath_qmc::discrepancy::star_discrepancy_2d, (points: *const f64, points_len: usize, work: *mut f64, work_len: usize, out: *mut f64), (read points points_len, write work work_len), (points, work), (out));
buffer_fn!("Call core `star_discrepancy_2d` with caller-owned buffers.", rm_qmc_star_discrepancy_2d_f32, ricemath_qmc::discrepancy::star_discrepancy_2d, (points: *const f32, points_len: usize, work: *mut f32, work_len: usize, out: *mut f32), (read points points_len, write work work_len), (points, work), (out));
buffer_fn!("Call core `cbc_generator` with caller-owned buffers.", rm_qmc_cbc_generator, ricemath_qmc::lattice::cbc_generator, (n_points: u64, weights: *const f64, weights_len: usize, out: *mut u64, out_len: usize, work: *mut f64, work_len: usize, criterion: *mut f64), (read weights weights_len, write out out_len, write work work_len), (n_points, weights, out, work), (criterion));
buffer_fn!("Call core `cbc_generator` with caller-owned buffers.", rm_qmc_cbc_generator_f32, ricemath_qmc::lattice::cbc_generator, (n_points: u64, weights: *const f32, weights_len: usize, out: *mut u64, out_len: usize, work: *mut f32, work_len: usize, criterion: *mut f32), (read weights weights_len, write out out_len, write work work_len), (n_points, weights, out, work), (criterion));
buffer_fn!("Call core `lattice_criterion` with caller-owned buffers.", rm_qmc_lattice_criterion, ricemath_qmc::lattice::lattice_criterion, (n_points: u64, generator: *const u64, generator_len: usize, weights: *const f64, weights_len: usize, out: *mut f64), (read generator generator_len, read weights weights_len), (n_points, generator, weights), (out));
buffer_fn!("Call core `lattice_criterion` with caller-owned buffers.", rm_qmc_lattice_criterion_f32, ricemath_qmc::lattice::lattice_criterion, (n_points: u64, generator: *const u64, generator_len: usize, weights: *const f32, weights_len: usize, out: *mut f32), (read generator generator_len, read weights weights_len), (n_points, generator, weights), (out));
buffer_fn!("Call core `embedded_lattice_point` with caller-owned buffers.", rm_qmc_embedded_lattice_point, ricemath_qmc::lattice::embedded_lattice_point, (i: u64, m_max: u32, generator: *const u64, generator_len: usize, out: *mut f64, out_len: usize), (read generator generator_len, write out out_len), (i, m_max, generator, out), ());
buffer_fn!("Call core `embedded_lattice_point` with caller-owned buffers.", rm_qmc_embedded_lattice_point_f32, ricemath_qmc::lattice::embedded_lattice_point, (i: u64, m_max: u32, generator: *const u64, generator_len: usize, out: *mut f32, out_len: usize), (read generator generator_len, write out out_len), (i, m_max, generator, out), ());
/// Compute the exact radical inverse fraction.
/// # Safety
/// `out` must be null or aligned and exclusively writable for one fraction.
/// `detail` is null or aligned and writable for one struct, overlapping no other argument.
/// Use one detail struct per call in progress; this is not checked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_qmc_radical_inverse_exact(
    n: u64,
    base: u32,
    out: *mut RmQmcFraction,
    detail: *mut RmQmcErrorDetail,
) -> i32 {
    finish(
        run(out, 2, &["n", "base", "out"], || {
            ricemath_qmc::radical::radical_inverse_exact(n, base).map(fraction_of)
        }),
        detail,
    )
}
buffer_fn!("Write embedded lattice integer numerators.", rm_qmc_embedded_lattice_point_u64, ricemath_qmc::lattice::embedded_lattice_point_u64, (i: u64, m_max: u32, generator: *const u64, generator_len: usize, out: *mut u64, out_len: usize), (read generator generator_len, write out out_len), (i, m_max, generator, out), ());
float_fn!("Call core `permuted_radical_inverse` with caller-owned output.", rm_qmc_permuted_radical_inverse, rm_qmc_permuted_radical_inverse_f32, ricemath_qmc::permuted::permuted_radical_inverse, (n: u64, base: u32, seed: u64));
float_point!("Call core `permuted_halton_point` with caller-owned output.", rm_qmc_permuted_halton_point, rm_qmc_permuted_halton_point_f32, ricemath_qmc::permuted::permuted_halton_point, (n: u64, seed: u64));
float_point!("Call core `digital_shift_sobol_point` with caller-owned output.", rm_qmc_digital_shift_sobol_point, rm_qmc_digital_shift_sobol_point_f32, ricemath_qmc::owen_sobol::digital_shift_sobol_point, (n: u64, seed: u64));
int_point!("Call core `lms_sobol_point_u64` with caller-owned output.", rm_qmc_lms_sobol_point_u64, ricemath_qmc::owen_sobol::lms_sobol_point_u64, (n: u64, seed: u64));
float_point!("Call core `lms_sobol_point` with caller-owned output.", rm_qmc_lms_sobol_point, rm_qmc_lms_sobol_point_f32, ricemath_qmc::owen_sobol::lms_sobol_point, (n: u64, seed: u64));
int_point!("Call core `interlaced_sobol_point_u64` with caller-owned output.", rm_qmc_interlaced_sobol_point_u64, ricemath_qmc::sobol::interlaced_sobol_point_u64, (n: u64, alpha: u32));
float_point!("Call core `interlaced_sobol_point` with caller-owned output.", rm_qmc_interlaced_sobol_point, rm_qmc_interlaced_sobol_point_f32, ricemath_qmc::sobol::interlaced_sobol_point, (n: u64, alpha: u32));
pub mod number_forms;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_integer_valued_ratios_when_converted_then_exact_values_survive() {
        for (num, den, expected) in [
            (9_007_199_254_740_994, 1, Some(9_007_199_254_740_994.0)),
            (i64::MIN, -1, Some(f64::from_bits((1023 + 63) << 52))),
            (i64::MIN, 1, Some(-f64::from_bits((1023 + 63) << 52))),
            (0, -1, Some(0.0)),
            (1, 3, Some(1.0 / 3.0)),
            (1, 0, None),
            (9_007_199_254_740_993, 1, None),
            (27_021_597_764_222_979, 3, None),
        ] {
            assert_eq!(ratio_to_f64(RmRatio { num, den }), expected);
        }
    }
    use core::{ffi::CStr, mem::offset_of, ptr};
    #[test]
    fn copy_text_empty_and_short_zeroed_buffers() {
        copy_text("é", &mut []);
        let mut one = [0];
        copy_text("é", &mut one);
        assert_eq!(one, [0]);
        let mut short = [0; 2];
        copy_text("é", &mut short);
        assert_eq!(short, [0; 2]);
        let mut exact = [0; 3];
        copy_text("éx", &mut exact);
        assert_eq!(exact.map(|c| c.to_ne_bytes()[0]), [0xc3, 0xa9, 0]);
    }
    macro_rules! status {
        ($f:ident($($a:expr),* $(,)?) => $code:expr) => {
            // SAFETY: each test supplies exclusive aligned local storage or a checked null pointer.
            assert_eq!(unsafe { $f($($a,)* ptr::null_mut()) }, $code);
        };
    }
    macro_rules! scalar {
        ($out:ident, $f:ident($($a:expr),*) => $expected:expr) => {
            status!($f($($a,)* &raw mut $out) => 0);
            assert_eq!($out.to_bits(), $expected.to_bits());
        };
    }
    macro_rules! buffer_case {
        ($t:ty, $f:ident, ($($arg:expr),*), $expected:expr, ($($bad:expr),*), $code:expr, $field:literal, $null:expr, $output:literal) => {{
            let mut out: $t = -1.0;
            scalar!(out, $f($($arg),*) => $expected.unwrap());
            out = -1.0;
            let mut d = dirty_detail();
            // SAFETY: all inputs are local slices; output and detail are exclusive local storage.
            let code = unsafe { $f($($bad,)* &raw mut out, &raw mut d) };
            assert_eq!(code, $code);
            assert_eq!(d.code, $code);
            check_text(&d.field, $field);
            assert_eq!(out.to_bits(), (-<$t as ricemath_qmc::Float>::ONE).to_bits());
            d = dirty_detail();
            // SAFETY: inputs are live local buffers; the null output is checked before use.
            assert_eq!(unsafe { $f($($arg,)* ptr::null_mut(), &raw mut d) }, $null);
            assert_eq!(d.code, $null);
            check_text(&d.field, $output);
        }};
    }
    macro_rules! new_bits {
        (u64, $v:expr) => {
            $v
        };
        ($t:ident, $v:expr) => {
            $v.map(<$t>::to_bits)
        };
    }
    // Given valid core inputs, C outputs match bits; rejected calls preserve storage.
    macro_rules! new_point_case {
        ($t:ident, $c:ident, $core:path, ($($arg:expr),*), ($($bad:expr),*), $len:expr, $code:expr, $field:literal) => {{
            let mut expected = [<$t>::default(); 2];
            $core($($arg,)* &mut expected).unwrap();
            let mut out = [<$t>::default(); 2];
            status!($c($($arg,)* out.as_mut_ptr(), 2) => 0);
            assert_eq!(new_bits!($t, out), new_bits!($t, expected));
            let marker = out;
            let mut d = dirty_detail();
            // SAFETY: output and detail are disjoint aligned local storage.
            assert_eq!(unsafe { $c($($bad,)* out.as_mut_ptr(), $len, &raw mut d) }, $code);
            assert_eq!(d.code, $code);
            check_text(&d.field, $field);
            assert_eq!(new_bits!($t, out), new_bits!($t, marker));
            // SAFETY: null output is rejected before use; detail is exclusive local storage.
            assert_eq!(unsafe { $c($($arg,)* ptr::null_mut(), 2, &raw mut d) }, 771);
            assert_eq!(d.code, 771);
            check_text(&d.field, "out");
        }};
    }
    macro_rules! new_float_tests {
        ($name:ident, $t:ident, $rad:ident, $halton:ident, $shift:ident, $lms:ident, $inter:ident) => {
            #[test]
            fn $name() {
                use ricemath_qmc::{owen_sobol as o, permuted as p, sobol as s};
                buffer_case! { $t, $rad, (0, 2, 0), p::permuted_radical_inverse::<$t>(0, 2, 0), (0, 1, 0), 513, "base", 1027, "out" };
                new_point_case! { $t, $halton, p::permuted_halton_point, (0, 0), (0, 0), 0, 769, "out" };
                new_point_case! { $t, $shift, o::digital_shift_sobol_point, (0, 0), (0, 0), 0, 769, "out" };
                new_point_case! { $t, $lms, o::lms_sobol_point, (0, 0), (0, 0), 0, 769, "out" };
                new_point_case! { $t, $inter, s::interlaced_sobol_point, (1, 2), (1, 0), 2, 513, "alpha" };
            }
        };
    }
    new_float_tests! { new_exports_f64, f64, rm_qmc_permuted_radical_inverse, rm_qmc_permuted_halton_point, rm_qmc_digital_shift_sobol_point, rm_qmc_lms_sobol_point, rm_qmc_interlaced_sobol_point }
    new_float_tests! { new_exports_f32, f32, rm_qmc_permuted_radical_inverse_f32, rm_qmc_permuted_halton_point_f32, rm_qmc_digital_shift_sobol_point_f32, rm_qmc_lms_sobol_point_f32, rm_qmc_interlaced_sobol_point_f32 }
    #[test]
    fn new_exports_u64() {
        use ricemath_qmc::{owen_sobol as o, sobol as s};
        new_point_case! { u64, rm_qmc_lms_sobol_point_u64, o::lms_sobol_point_u64, (0, 0), (0, 0), 0, 769, "out" };
        new_point_case! { u64, rm_qmc_interlaced_sobol_point_u64, s::interlaced_sobol_point_u64, (1, 2), (1, 0), 2, 513, "alpha" };
    }
    #[test]
    fn new_embedded_integer() {
        use ricemath_qmc::lattice as l;
        let g = [1, 3];
        let mut expected = [0; 2];
        l::embedded_lattice_point_u64(2, 5, &g, &mut expected).unwrap();
        let mut out = [0; 2];
        status!(rm_qmc_embedded_lattice_point_u64(2, 5, g.as_ptr(), 2, out.as_mut_ptr(), 2) => 0);
        assert_eq!(out, expected);
        let mut d = dirty_detail();
        let code =
            // SAFETY: input, output and detail are disjoint local storage.
            unsafe {
                rm_qmc_embedded_lattice_point_u64(
                    2,
                    0,
                    g.as_ptr(),
                    2,
                    out.as_mut_ptr(),
                    2,
                    &raw mut d,
                )
            };
        assert_eq!(code, 513);
        assert_eq!(d.code, 513);
        check_text(&d.field, "m_max");
        assert_eq!(out, expected);
        status!(rm_qmc_embedded_lattice_point_u64(2, 5, g.as_ptr(), 2, ptr::null_mut(), 2) => 1283);
        status!(rm_qmc_embedded_lattice_point_u64(2, 5, ptr::null(), 2, out.as_mut_ptr(), 2) => 771);
        assert_eq!(out, expected);
    }
    macro_rules! buffer_tests {
        ($test:ident, $t:ty; $wl:ident, $wc:ident, $sy:ident, $un:ident, $s1:ident, $s2:ident, $cbc:ident, $criterion:ident, $embedded:ident) => {
            #[test]
            fn $test() {
                use ricemath_qmc::{discrepancy as d, lattice as l};
                let p: [$t; 2] = [0.5, 0.5];
                let weights: [$t; 2] = [1.0, 0.25];
                let g = [1, 3];
                let mut work: [$t; 4] = [0.0; 4];
                buffer_case!($t, $wl, (p.as_ptr(), 2, 2, weights.as_ptr(), 2), d::weighted_l2_star_discrepancy_squared(&p, 2, &weights), (p.as_ptr(), 2, 2, weights.as_ptr(), 1), 1026, "weights", 1539, "out");
                buffer_case!($t, $wc, (p.as_ptr(), 2, 2, weights.as_ptr(), 2), d::weighted_centered_discrepancy_squared(&p, 2, &weights), (p.as_ptr(), 2, 2, weights.as_ptr(), 1), 1026, "weights", 1539, "out");
                buffer_case!($t, $sy, (p.as_ptr(), 2, 2), d::symmetric_discrepancy_squared(&p, 2), (p.as_ptr(), 2, 0), 769, "dim", 1027, "out");
                buffer_case!($t, $un, (p.as_ptr(), 2, 2), d::unanchored_discrepancy_squared(&p, 2), (p.as_ptr(), 2, 0), 769, "dim", 1027, "out");
                buffer_case!($t, $s1, (p.as_ptr(), 2, work.as_mut_ptr(), 4), d::star_discrepancy_1d(&p, &mut [0.0; 4]), (p.as_ptr(), 2, work.as_mut_ptr(), 0), 770, "work", 1283, "out");
                buffer_case!($t, $s2, (p.as_ptr(), 2, work.as_mut_ptr(), 4), d::star_discrepancy_2d(&p, &mut [0.0; 4]), (p.as_ptr(), 2, work.as_mut_ptr(), 0), 770, "work", 1283, "out");
                status!($wl(ptr::null(), 0, 2, weights.as_ptr(), 2, ptr::null_mut()) => 259);
                status!($wc(p.as_ptr(), 2, 2, ptr::null(), 0, ptr::null_mut()) => 1027);
                status!($sy(ptr::null(), 0, 2, ptr::null_mut()) => 259);
                status!($un(ptr::null(), 0, 2, ptr::null_mut()) => 259);
                status!($s1(p.as_ptr(), 2, ptr::null_mut(), 0, ptr::null_mut()) => 771);
                status!($s2(p.as_ptr(), 2, ptr::null_mut(), 0, ptr::null_mut()) => 771);
                let mut vector = [99; 2];
                let mut expected = [0; 2];
                buffer_case!($t, $cbc, (4, weights.as_ptr(), 2, vector.as_mut_ptr(), 2, work.as_mut_ptr(), 4), l::cbc_generator(4, &weights, &mut expected, &mut [0.0; 4]), (0, weights.as_ptr(), 2, vector.as_mut_ptr(), 2, work.as_mut_ptr(), 4), 257, "n_points", 2051, "criterion");
                assert_eq!(vector, expected);
                vector.fill(99);
                work.fill(-1.0);
                let mut rejected: $t = -1.0;
                let mut fault = dirty_detail();
                // SAFETY: buffers and detail are disjoint aligned local storage.
                assert_eq!(unsafe { $cbc(4, weights.as_ptr(), 2, vector.as_mut_ptr(), 1, work.as_mut_ptr(), 4, &raw mut rejected, &raw mut fault) }, 1026);
                assert_eq!(fault.code, 1026);
                check_text(&fault.field, "out");
                assert_eq!((fault.expected, fault.found), (2, 1));
                assert_eq!(vector, [99; 2]);
                assert!(work.iter().all(|v| v.to_bits() == (-<$t as ricemath_qmc::Float>::ONE).to_bits()));
                assert_eq!(rejected.to_bits(), (-<$t as ricemath_qmc::Float>::ONE).to_bits());
                buffer_case!($t, $criterion, (4, g.as_ptr(), 2, weights.as_ptr(), 2), l::lattice_criterion(4, &g, &weights), (0, g.as_ptr(), 2, weights.as_ptr(), 2), 257, "n_points", 1539, "out");
                let mut score: $t = -1.0;
                status!($cbc(4, weights.as_ptr(), 2, ptr::null_mut(), 2, work.as_mut_ptr(), 4, &raw mut score) => 1027);
                status!($criterion(4, ptr::null(), 0, weights.as_ptr(), 2, &raw mut score) => 515);
                status!($embedded(2, 5, ptr::null(), 0, ptr::null_mut(), 2) => 771);
                let mut actual: [$t; 2] = [-1.0; 2];
                let mut point: [$t; 2] = [0.0; 2];
                l::embedded_lattice_point(2, 5, &g, &mut point).unwrap();
                status!($embedded(2, 5, g.as_ptr(), 2, actual.as_mut_ptr(), 2) => 0);
                for (a, b) in actual.iter().zip(point) { assert_eq!(a.to_bits(), b.to_bits()); }
                actual = [-1.0; 2];
                let mut detail = dirty_detail();
                // SAFETY: slices and detail are live aligned local storage with no overlap.
                assert_eq!(unsafe { $embedded(2, 0, g.as_ptr(), 2, actual.as_mut_ptr(), 2, &raw mut detail) }, 513);
                check_text(&detail.field, "m_max");
                assert_eq!(detail.code, 513);
                assert!(actual.iter().all(|v| v.to_bits() == (-<$t as ricemath_qmc::Float>::ONE).to_bits()));
                status!($embedded(2, 5, g.as_ptr(), 2, ptr::null_mut(), 2) => 1283);
            }
        };
    }
    buffer_tests!(buffers_f64, f64; rm_qmc_weighted_l2_star_discrepancy_squared, rm_qmc_weighted_centered_discrepancy_squared, rm_qmc_symmetric_discrepancy_squared, rm_qmc_unanchored_discrepancy_squared, rm_qmc_star_discrepancy_1d, rm_qmc_star_discrepancy_2d, rm_qmc_cbc_generator, rm_qmc_lattice_criterion, rm_qmc_embedded_lattice_point);
    buffer_tests!(buffers_f32, f32; rm_qmc_weighted_l2_star_discrepancy_squared_f32, rm_qmc_weighted_centered_discrepancy_squared_f32, rm_qmc_symmetric_discrepancy_squared_f32, rm_qmc_unanchored_discrepancy_squared_f32, rm_qmc_star_discrepancy_1d_f32, rm_qmc_star_discrepancy_2d_f32, rm_qmc_cbc_generator_f32, rm_qmc_lattice_criterion_f32, rm_qmc_embedded_lattice_point_f32);
    macro_rules! float_tests {
        ($test:ident, $t:ty; $rad:ident, $vdc:ident, $unit:ident, $owen:ident, $halton:ident) => {
            #[test]
            fn $test() {
                let marker: $t = -1.0;
                let mut out = marker;
                for base in [2, 3] {
                    scalar!(out, $rad(5, base) => ricemath_qmc::radical_inverse::<$t>(5, base).unwrap());
                }
                scalar!(out, $vdc(1) => ricemath_qmc::van_der_corput::<$t>(1));
                scalar!(out, $unit(u64::MAX) => ricemath_qmc::unit_from_u64::<$t>(u64::MAX));
                scalar!(out, $owen(1, 7) => ricemath_qmc::owen_van_der_corput::<$t>(1, 7));
                for len in [1, 3, 1000] {
                    let mut actual = [marker; 1000];
                    let mut expected = [<$t as ricemath_qmc::Float>::ZERO; 1000];
                    assert_eq!(ricemath_qmc::halton_point(5, &mut expected[..len]), Ok(()));
                    status!($halton(5, actual.as_mut_ptr(), len) => 0);
                    for (a, b) in actual.iter().zip(&expected).take(len) {
                        assert_eq!(a.to_bits(), b.to_bits());
                    }
                }
                out = marker;
                status!($rad(5, 1, &raw mut out) => 513);
                assert_eq!(out.to_bits(), marker.to_bits());
                let mut point = [marker; 1001];
                for len in [0, 1001] {
                    status!($halton(5, point.as_mut_ptr(), len) => 513);
                    assert!(point.iter().all(|v| v.to_bits() == marker.to_bits()));
                    status!($halton(5, ptr::null_mut(), len) => 515);
                }
                status!($rad(5, 2, ptr::null_mut()) => 771);
            }
        };
    }
    float_tests!(f64_outputs_and_errors, f64; rm_qmc_radical_inverse, rm_qmc_van_der_corput, rm_qmc_unit_from_u64, rm_qmc_owen_van_der_corput, rm_qmc_halton_point);
    float_tests!(f32_outputs_and_errors, f32; rm_qmc_radical_inverse_f32, rm_qmc_van_der_corput_f32, rm_qmc_unit_from_u64_f32, rm_qmc_owen_van_der_corput_f32, rm_qmc_halton_point_f32);
    #[test]
    fn integer_outputs_and_errors() {
        let mut prime = 99;
        status!(rm_qmc_nth_prime(3, &raw mut prime) => 0);
        assert_eq!(prime, 7);
        status!(rm_qmc_nth_prime(1000, &raw mut prime) => 257);
        assert_eq!(prime, 7);
        let mut out = 0;
        status!(rm_qmc_mix64(1, &raw mut out) => 0);
        assert_eq!(out, ricemath_qmc::mix64(1));
        status!(rm_qmc_dimension_seed(7, 2, &raw mut out) => 0);
        assert_eq!(out, ricemath_qmc::dimension_seed(7, 2));
        status!(rm_qmc_owen_scramble_u64(1, 7, &raw mut out) => 0);
        assert_eq!(out, ricemath_qmc::owen_scramble_u64(1, 7));
        status!(rm_qmc_mix64(1, ptr::null_mut()) => 515);
    }
    #[test]
    fn exact_fraction_outputs_and_errors() {
        let marker = fraction_of((u128::MAX, 1));
        let mut fraction = marker;
        status!(rm_qmc_radical_inverse_exact(5, 0, &raw mut fraction) => 513);
        assert_eq!(fraction, marker);
        status!(rm_qmc_radical_inverse_exact(5, 2, &raw mut fraction) => 0);
        assert_eq!(fraction_value(&fraction), (5, 8));
        assert_eq!((fraction.num_hi, fraction.den_hi), (0, 0));
        status!(rm_qmc_radical_inverse_exact(u64::MAX, 3, &raw mut fraction) => 0);
        assert_eq!(
            fraction,
            fraction_of(ricemath_qmc::radical_inverse_exact(u64::MAX, 3).unwrap())
        );
        assert_ne!(fraction.den_hi, 0);
        status!(rm_qmc_radical_inverse_exact(5, 2, ptr::null_mut()) => 771);
        assert_eq!(fraction_value(&marker), (u128::MAX, 1));
    }
    #[test]
    fn metadata_and_layout() {
        let e = Error::LengthMismatch {
            name: "b",
            expected: 2,
            got: 3,
        };
        assert_eq!(error_code(&e, &["a", "b"]), 514);
        assert_eq!(rm_qmc_error_kind(514), 2);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"length_mismatch"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (99, c"unknown"),
        ] {
            // SAFETY: the export returns a static null-terminated string.
            let actual = unsafe { CStr::from_ptr(rm_qmc_error_kind_name(code + 512)) };
            assert_eq!(actual, name);
        }
        // SAFETY: the export returns a static null-terminated string.
        let version = unsafe { CStr::from_ptr(rm_qmc_version()) };
        assert_eq!(version.to_bytes(), ricemath_qmc::VERSION.as_bytes());
        assert_eq!(size_of::<RmQmcFraction>(), 32);
        assert_eq!(offset_of!(RmQmcFraction, num_lo), 0);
        assert_eq!(offset_of!(RmQmcFraction, num_hi), 8);
        assert_eq!(offset_of!(RmQmcFraction, den_lo), 16);
        assert_eq!(offset_of!(RmQmcFraction, den_hi), 24);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panics_return_status_and_keep_scalar_output() {
        let mut marker = 42;
        let fail = || -> Result<i32, Error> { panic!("test") };
        let mut detail = dirty_detail();
        assert_eq!(
            finish(run(&raw mut marker, 0, &[], fail), &raw mut detail),
            RM_QMC_PANIC
        );
        check_detail(&detail, 4, "", "the library had an internal error");
        assert_eq!(marker, 42);
        let code = run_point(&raw mut marker, 1, 0, &[], |_| panic!("test"));
        assert_eq!(finish(code, &raw mut detail), RM_QMC_PANIC);
        check_detail(&detail, 4, "", "the library had an internal error");
        assert_eq!(marker, 42);
    }
    fn dirty_detail() -> RmQmcErrorDetail {
        RmQmcErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 99,
            found: 99,
            index: 99,
            expected_value: 99.0,
            found_value: 99.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn check_text(actual: &[c_char], expected: &str) {
        let mut bytes = actual.iter().map(|b| b.to_ne_bytes()[0]);
        for b in expected.bytes() {
            assert_eq!(bytes.next(), Some(b));
        }
        assert!(bytes.all(|b| b == 0));
    }
    fn check_detail(d: &RmQmcErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        check_text(&d.field, field);
        check_text(&d.reason, reason);
        assert_eq!((d.index, d.expected_value, d.found_value), (0, 0.0, 0.0));
        if d.set == 0 {
            assert_eq!((d.expected, d.found), (0, 0));
        }
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmQmcErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmQmcErrorDetail, code),
                offset_of!(RmQmcErrorDetail, set),
                offset_of!(RmQmcErrorDetail, expected),
                offset_of!(RmQmcErrorDetail, found),
                offset_of!(RmQmcErrorDetail, index),
                offset_of!(RmQmcErrorDetail, expected_value),
                offset_of!(RmQmcErrorDetail, found_value),
                offset_of!(RmQmcErrorDetail, field),
                offset_of!(RmQmcErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_QMC_DETAIL_EXPECTED,
                RM_QMC_DETAIL_FOUND,
                RM_QMC_DETAIL_INDEX,
                RM_QMC_DETAIL_EXPECTED_VALUE,
                RM_QMC_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }
    macro_rules! detail_call {
        ($d:ident, $f:ident($($a:expr),*) => $code:expr, $field:expr, $reason:expr) => {
            $d = dirty_detail();
            // SAFETY: local outputs and detail are exclusive, aligned, and do not overlap.
            assert_eq!(unsafe { $f($($a,)* &raw mut $d) }, $code);
            check_detail(&$d, $code, $field, $reason);
            assert_eq!($d.set, 0);
            status!($f($($a),*) => $code);
        };
    }
    macro_rules! detail_float_tests {
        ($name:ident, $t:ty, $rad:ident, $halton:ident) => {
            #[test]
            fn $name() {
                let mut d;
                let mut out: $t = -1.0;
                detail_call!(d, $rad(5, 1, &raw mut out) => 513, "base", "must be at least 2");
                assert_eq!(out, -1.0);
                detail_call!(d, $halton(5, &raw mut out, 0) => 513, "out",
                    "the length (the dimension) must be 1 to the maximum dimension");
                assert_eq!(out, -1.0);
                detail_call!(d, $rad(5, 1, ptr::null_mut()) => 771, "out", "the pointer is null");
                detail_call!(d, $halton(5, ptr::null_mut(), 0) => 515, "out", "the pointer is null");
                // SAFETY: output and detail are aligned exclusive local values.
                assert_eq!(unsafe { $rad(5, 2, &raw mut out, &raw mut d) }, 0);
                check_detail(&d, 0, "", "");
                assert_eq!(d.set, 0);
            }
        };
    }
    detail_float_tests!(
        details_f64,
        f64,
        rm_qmc_radical_inverse,
        rm_qmc_halton_point
    );
    detail_float_tests!(
        details_f32,
        f32,
        rm_qmc_radical_inverse_f32,
        rm_qmc_halton_point_f32
    );
    macro_rules! extended_point {
        ($t:ty, $f:ident, $core:ident, $len:expr, ($($arg:expr),*)) => {{
            let mut actual: [$t; $len] = [-1.0; $len];
            let mut expected: [$t; $len] = [0.0; $len];
            ricemath_qmc::$core($($arg,)* &mut expected).unwrap();
            status!($f($($arg,)* actual.as_mut_ptr(), actual.len()) => 0);
            for (a, b) in actual.iter().zip(expected) {
                assert_eq!(a.to_bits(), b.to_bits());
            }
        }};
    }
    macro_rules! unchanged {
        ($actual:ident, $t:ty, $f:ident($($a:expr),*) => $code:expr) => {
            status!($f($($a),*) => $code);
            assert!($actual.iter().all(|x| x.to_bits() == (-<$t as ricemath_qmc::Float>::ONE).to_bits()));
        };
    }
    macro_rules! extended_float_tests {
        ($test:ident, $t:ty; $rad:ident, $scr:ident, $leap:ident, $sob:ident,
         $ham:ident, $batch:ident, $lat:ident, $shift:ident) => {
            #[test]
            fn $test() {
                let mut out: $t = -1.0;
                for (n, base, seed) in [(5, 3, 7), (1000, 2, 1)] {
                    scalar!(out, $rad(n, base, seed) =>
                        ricemath_qmc::scrambled_radical_inverse::<$t>(n, base, seed).unwrap());
                }
                let fib89 = [1, 55];
                let s_half: [$t; 2] = [0.5, 0.25];
                for n in [5, 9] {
                    extended_point!($t, $scr, scrambled_halton_point, 3, (n, 7));
                    extended_point!($t, $leap, leaped_halton_point, 3, (n, 409));
                    extended_point!($t, $sob, owen_sobol_point, 4, (n, 1));
                }
                for n in [3, 7] {
                    extended_point!($t, $ham, hammersley_point, 2, (n, 16));
                    extended_point!($t, $batch, halton_points, 6, (n - 3, 2));
                    let mut actual: [$t; 2] = [-1.0; 2];
                    let mut expected: [$t; 2] = [0.0; 2];
                    ricemath_qmc::lattice_point(n, 89, &fib89, &mut expected).unwrap();
                    status!($lat(n, 89, fib89.as_ptr(), 2, actual.as_mut_ptr(), 2) => 0);
                    for (a, b) in actual.iter().zip(expected) {
                        assert_eq!(a.to_bits(), b.to_bits());
                    }
                    ricemath_qmc::shifted_lattice_point(n, 89, &fib89, &s_half, &mut expected).unwrap();
                    status!($shift(n, 89, fib89.as_ptr(), 2, s_half.as_ptr(), 2, actual.as_mut_ptr(), 2) => 0);
                    for (a, b) in actual.iter().zip(expected) {
                        assert_eq!(a.to_bits(), b.to_bits());
                    }
                }
                out = -1.0;
                status!($rad(5, 4, 1, &raw mut out) => 513);
                assert_eq!(out, -1.0);
                let mut actual: [$t; 7] = [-1.0; 7];
                unchanged!(actual, $t, $ham(16, 16, actual.as_mut_ptr(), 2) => 257);
                unchanged!(actual, $t, $batch(u64::MAX - 1, 2, actual.as_mut_ptr(), 6) => 257);
                unchanged!(actual, $t, $batch(0, 2, actual.as_mut_ptr(), 7) => 769);
                unchanged!(actual, $t, $leap(5, 0, actual.as_mut_ptr(), 3) => 513);
                unchanged!(actual, $t, $lat(3, 89, fib89.as_ptr(), 2, actual.as_mut_ptr(), 3) => 770);
                let invalid: [$t; 2] = [1.0, 0.5];
                unchanged!(actual, $t, $shift(3, 89, fib89.as_ptr(), 2, invalid.as_ptr(), 2, actual.as_mut_ptr(), 2) => 1281);
                unchanged!(actual, $t, $shift(3, 89, fib89.as_ptr(), 2, s_half.as_ptr(), 1, actual.as_mut_ptr(), 2) => 1282);
                for len in [0, 2] {
                    unchanged!(actual, $t, $lat(3, 89, ptr::null(), len, actual.as_mut_ptr(), 2) => 771);
                    unchanged!(actual, $t, $shift(3, 89, ptr::null(), len, s_half.as_ptr(), 2, actual.as_mut_ptr(), 2) => 771);
                    unchanged!(actual, $t, $shift(3, 89, fib89.as_ptr(), 2, ptr::null(), len, actual.as_mut_ptr(), 2) => 1283);
                }
                status!($lat(3, 89, fib89.as_ptr(), 2, ptr::null_mut(), 2) => 1283);
                status!($shift(3, 89, fib89.as_ptr(), 2, s_half.as_ptr(), 2, ptr::null_mut(), 2) => 1795);
                status!($ham(3, 16, ptr::null_mut(), 2) => 771);
                let mut d = dirty_detail();
                // SAFETY: local inputs, output and detail are aligned and do not overlap.
                assert_eq!(unsafe { $lat(3, 89, fib89.as_ptr(), 2, actual.as_mut_ptr(), 3, &raw mut d) }, 770);
                check_detail(&d, 770, "generator", "");
                assert_eq!((d.expected, d.found, d.set), (3, 2, 3));
                detail_call!(d, $shift(3, 89, fib89.as_ptr(), 2, invalid.as_ptr(), 2, actual.as_mut_ptr(), 2)
                    => 1281, "shift", "must be finite and in [0, 1)");
                detail_call!(d, $shift(3, 89, fib89.as_ptr(), 2, ptr::null(), 0, actual.as_mut_ptr(), 2)
                    => 1283, "shift", "the pointer is null");
                assert!(actual.iter().all(|x| x.to_bits() == (-<$t as ricemath_qmc::Float>::ONE).to_bits()));
            }
        };
    }
    extended_float_tests!(extended_f64, f64; rm_qmc_scrambled_radical_inverse,
        rm_qmc_scrambled_halton_point, rm_qmc_leaped_halton_point, rm_qmc_owen_sobol_point,
        rm_qmc_hammersley_point, rm_qmc_halton_points, rm_qmc_lattice_point, rm_qmc_shifted_lattice_point);
    extended_float_tests!(extended_f32, f32; rm_qmc_scrambled_radical_inverse_f32,
        rm_qmc_scrambled_halton_point_f32, rm_qmc_leaped_halton_point_f32, rm_qmc_owen_sobol_point_f32,
        rm_qmc_hammersley_point_f32, rm_qmc_halton_points_f32, rm_qmc_lattice_point_f32, rm_qmc_shifted_lattice_point_f32);
    #[test]
    fn korobov_outputs_and_errors() {
        let mut actual = [99; 2];
        for a in [3, 5] {
            let mut expected = [0; 2];
            ricemath_qmc::korobov_generator(a, 8, &mut expected).unwrap();
            status!(rm_qmc_korobov_generator(a, 8, actual.as_mut_ptr(), 2) => 0);
            assert_eq!(actual, expected);
        }
        actual = [99; 2];
        status!(rm_qmc_korobov_generator(5, 0, actual.as_mut_ptr(), 2) => 513);
        assert_eq!(actual, [99; 2]);
        status!(rm_qmc_korobov_generator(3, 8, actual.as_mut_ptr(), 0) => 0);
        status!(rm_qmc_korobov_generator(3, 8, ptr::null_mut(), 0) => 771);
    }
    #[test]
    fn prime_detail() {
        let mut d;
        let mut out = 99;
        detail_call!(d, rm_qmc_nth_prime(1000, &raw mut out) => 257, "j", "must be below MAX_DIMENSION");
        assert_eq!(out, 99);
    }
    #[test]
    fn core_fault_details() {
        let generator = &[
            "n",
            "n_points",
            "generator",
            "generator_len",
            "out",
            "out_len",
        ][..];
        let out = &["table", "start", "count", "out", "out_len"][..];
        for (name, expected, got, inputs, code) in [
            ("generator", 2, 3, generator, 770),
            ("out", 0, 9, out, 1026),
        ] {
            let d = fault_of(
                &Error::LengthMismatch {
                    name,
                    expected,
                    got,
                },
                inputs,
            )
            .detail();
            check_detail(&d, code, name, "");
            assert_eq!(
                (d.expected, d.found, d.set),
                (
                    u64::try_from(expected).unwrap(),
                    u64::try_from(got).unwrap(),
                    3
                )
            );
        }
        let d = fault_of(
            &Error::InvalidInput {
                name: "base",
                reason: "must be at least 2",
            },
            &["n", "base", "out"],
        )
        .detail();
        check_detail(&d, 513, "base", "must be at least 2");
        assert_eq!(d.set, 0);
    }
    #[test]
    fn text_truncates_at_utf8_boundaries() {
        for text in [
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaé",
        ] {
            let actual = Fault {
                field: text,
                reason: text,
                ..null_fault(0, &[])
            }
            .detail();
            check_text(&actual.reason, text);
            let expected_len = if text.ends_with('é') { 30 } else { 31 };
            check_text(&actual.field, &text[..expected_len]);
            let bytes = actual.field.map(|b| b.to_ne_bytes()[0]);
            assert!(core::str::from_utf8(&bytes).is_ok());
        }
    }
    macro_rules! same_bits {
        ($a:expr, $b:expr) => {
            assert!(
                $a.iter()
                    .zip($b.iter())
                    .all(|(x, y)| x.to_bits() == y.to_bits())
            );
        };
    }
    fn blank_table() -> RmQmcSobolTable {
        RmQmcSobolTable {
            storage: core::array::from_fn(|_| 0),
        }
    }
    fn new_table(dim: usize) -> RmQmcSobolTable {
        let mut table = blank_table();
        status!(rm_qmc_sobol_table_init(dim, &raw mut table) => 0);
        table
    }
    macro_rules! sobol_tests {
        ($test:ident, $t:ty; $point:ident, $with:ident, $many:ident) => {
            #[test]
            fn $test() {
                let marker: $t = -1.0;
                for dim in [5, 64] {
                    let table = new_table(dim);
                    for n in [0, 1, 5, 1000, u64::MAX] {
                        for len in [1, dim] {
                            let mut a = [marker; 64];
                            let mut b = [marker; 64];
                            status!($point(n, a.as_mut_ptr(), len) => 0);
                            status!($with(&raw const table, n, b.as_mut_ptr(), len) => 0);
                            same_bits!(a[..len], b[..len]);
                        }
                    }
                }
                let table = new_table(5);
                let mut batch = [marker; 45];
                status!($many(&raw const table, 7, 9, batch.as_mut_ptr(), 45) => 0);
                for i in 0..9 {
                    let mut one = [marker; 5];
                    status!($point(7 + i as u64, one.as_mut_ptr(), 5) => 0);
                    same_bits!(batch[i * 5..i * 5 + 5], one);
                }
                let mut out = [marker; 10];
                status!($with(&raw const table, 5, out.as_mut_ptr(), 6) => 769);
                status!($many(&raw const table, 0, 2, out.as_mut_ptr(), 9) => 1026);
                status!($many(&raw const table, u64::MAX, 2, out.as_mut_ptr(), 10) => 513);
                status!($point(5, out.as_mut_ptr(), 0) => 513);
                status!($with(ptr::null(), 5, out.as_mut_ptr(), 5) => 259);
                status!($many(ptr::null(), 5, 1, out.as_mut_ptr(), 5) => 259);
                assert!(out.iter().all(|v| v.to_bits() == marker.to_bits()));
            }
        };
    }
    sobol_tests!(sobol_f64, f64; rm_qmc_sobol_point, rm_qmc_sobol_point_with, rm_qmc_sobol_points_with);
    sobol_tests!(sobol_f32, f32; rm_qmc_sobol_point_f32, rm_qmc_sobol_point_with_f32, rm_qmc_sobol_points_with_f32);
    #[test]
    fn sobol_u64_table_and_errors() {
        for dim in [5, 64] {
            let table = new_table(dim);
            for n in [0, 1, 5, 1000, u64::MAX] {
                for len in [1, dim] {
                    let mut a = [99u64; 64];
                    let mut b = [99u64; 64];
                    status!(rm_qmc_sobol_point_u64(n, a.as_mut_ptr(), len) => 0);
                    status!(rm_qmc_sobol_point_u64_with(&raw const table, n, b.as_mut_ptr(), len) => 0);
                    assert_eq!(a[..len], b[..len]);
                }
            }
        }
        let table = new_table(5);
        let mut out = [99u64; 6];
        status!(rm_qmc_sobol_point_u64_with(&raw const table, 1, out.as_mut_ptr(), 6) => 769);
        status!(rm_qmc_sobol_point_u64_with(ptr::null(), 1, out.as_mut_ptr(), 5) => 259);
        status!(rm_qmc_sobol_point_u64(5, out.as_mut_ptr(), 0) => 513);
        assert_eq!(out, [99; 6]);
        let mut t = blank_table();
        for dim in [0, 65] {
            status!(rm_qmc_sobol_table_init(dim, &raw mut t) => 257);
        }
        assert!(t.storage.iter().all(|v| *v == 0));
        status!(rm_qmc_sobol_table_init(5, ptr::null_mut()) => 515);
        assert_eq!(size_of::<RmQmcSobolTable>(), 32776);
        assert_eq!(align_of::<RmQmcSobolTable>(), 8);
    }
    #[test]
    fn sobol_error_details() {
        let table = new_table(5);
        let mut out = [-1.0f64; 10];
        let mut d = dirty_detail();
        // SAFETY: local table, output and detail are aligned and do not overlap.
        let code = unsafe {
            rm_qmc_sobol_points_with(&raw const table, 0, 2, out.as_mut_ptr(), 9, &raw mut d)
        };
        assert_eq!(code, 1026);
        check_detail(&d, 1026, "out", "");
        assert_eq!((d.expected, d.found, d.set), (10, 9, 3));
        let mut t = blank_table();
        // SAFETY: local table and detail are aligned and do not overlap.
        let code = unsafe { rm_qmc_sobol_table_init(65, &raw mut t, &raw mut d) };
        assert_eq!(code, 257);
        check_detail(
            &d,
            257,
            "dim",
            "must be 1 to the maximum dimension and fit the capacity",
        );
        assert_eq!(d.set, 0);
        let pts = [1.5f64];
        let mut v = -1.0f64;
        // SAFETY: local input, output and detail are aligned and do not overlap.
        let code = unsafe {
            rm_qmc_l2_star_discrepancy_squared(pts.as_ptr(), 1, 1, &raw mut v, &raw mut d)
        };
        assert_eq!(code, 257);
        check_detail(
            &d,
            257,
            "points",
            "a coordinate must lie in [0, 1] and not be NaN",
        );
        // SAFETY: a null table is checked; output and detail are local.
        let code =
            unsafe { rm_qmc_sobol_point_with(ptr::null(), 1, out.as_mut_ptr(), 5, &raw mut d) };
        assert_eq!(code, 259);
        check_detail(&d, 259, "table", "the pointer is null");
    }
    /// Reads the points of the set `h16_d2` from the generated fixture; no value is typed here.
    fn h16_d2<T: core::str::FromStr>() -> [T; 32]
    where
        T::Err: core::fmt::Debug,
    {
        let text = include_str!("../../tests/fixtures/sets.tsv");
        let mut it = text
            .lines()
            .filter_map(|l| l.strip_prefix("h16_d2\t"))
            .flat_map(|l| l.split('\t').nth(1).unwrap().split(','))
            .map(|v| v.parse::<T>().unwrap());
        core::array::from_fn(|_| it.next().unwrap())
    }
    macro_rules! disc_tests {
        ($test:ident, $t:ty; $(($f:ident, $core:path)),*) => {
            #[test]
            fn $test() {
                let marker: $t = -1.0;
                let set = h16_d2::<$t>();
                let half: [$t; 1] = [0.5];
                $({
                    let mut out = marker;
                    let want: $t = $core(&half, 1).unwrap();
                    status!($f(half.as_ptr(), 1, 1, &raw mut out) => 0);
                    assert_eq!(out.to_bits(), want.to_bits());
                    let want: $t = $core(&set, 2).unwrap();
                    status!($f(set.as_ptr(), 32, 2, &raw mut out) => 0);
                    assert_eq!(out.to_bits(), want.to_bits());
                    out = marker;
                    status!($f(set.as_ptr(), 32, 0, &raw mut out) => 769);
                    status!($f(set.as_ptr(), 3, 2, &raw mut out) => 257);
                    let bad: [$t; 1] = [1.5];
                    status!($f(bad.as_ptr(), 1, 1, &raw mut out) => 257);
                    status!($f(ptr::null(), 0, 1, &raw mut out) => 259);
                    status!($f(half.as_ptr(), 1, 1, ptr::null_mut()) => 1027);
                    assert_eq!(out.to_bits(), marker.to_bits());
                })*
            }
        };
    }
    disc_tests!(discrepancies_f64, f64;
        (rm_qmc_l2_star_discrepancy_squared, ricemath_qmc::discrepancy::l2_star_discrepancy_squared),
        (rm_qmc_centered_discrepancy_squared, ricemath_qmc::discrepancy::centered_discrepancy_squared),
        (rm_qmc_wrap_around_discrepancy_squared, ricemath_qmc::discrepancy_periodic::wrap_around_discrepancy_squared),
        (rm_qmc_mixture_discrepancy_squared, ricemath_qmc::discrepancy_periodic::mixture_discrepancy_squared));
    disc_tests!(discrepancies_f32, f32;
        (rm_qmc_l2_star_discrepancy_squared_f32, ricemath_qmc::discrepancy::l2_star_discrepancy_squared),
        (rm_qmc_centered_discrepancy_squared_f32, ricemath_qmc::discrepancy::centered_discrepancy_squared),
        (rm_qmc_wrap_around_discrepancy_squared_f32, ricemath_qmc::discrepancy_periodic::wrap_around_discrepancy_squared),
        (rm_qmc_mixture_discrepancy_squared_f32, ricemath_qmc::discrepancy_periodic::mixture_discrepancy_squared));
    #[cfg(feature = "std")]
    #[test]
    fn concurrent_details_are_independent() {
        macro_rules! failed_thread {
            ($f:ident($($arg:expr),*)) => {
                std::thread::spawn(|| {
                    let mut d = dirty_detail();
                    // SAFETY: outputs and detail are separate aligned local storage or checked nulls.
                    unsafe { $f($($arg,)* &raw mut d); }
                    d
                })
            };
        }
        let handles = [
            failed_thread!(rm_qmc_radical_inverse(5, 1, &mut 0.0)),
            failed_thread!(rm_qmc_halton_point_f32(5, &mut 0.0, 0)),
            failed_thread!(rm_qmc_nth_prime(1000, &mut 0)),
            failed_thread!(rm_qmc_radical_inverse_f32(5, 2, ptr::null_mut())),
        ];
        for (handle, (code, field)) in
            handles
                .into_iter()
                .zip([(513, "base"), (513, "out"), (257, "j"), (771, "out")])
        {
            let d = handle.join().unwrap();
            assert_eq!(d.code, code);
            check_text(&d.field, field);
        }
    }
}
