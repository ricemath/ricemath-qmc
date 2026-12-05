//! C exact-fraction boundary checks for the final fraction-value mutation audit.
use core::{ffi::CStr, ptr};
use ricemath_qmc::Error;
use ricemath_qmc_capi as capi;

#[test]
fn exported_fraction_reconstructs_core_at_every_base_width() -> Result<(), Error> {
    // Given bases at every u32 bit boundary and extreme indices, when the C
    // export writes a fraction, then reconstruction matches the core integers.
    for width in 1..32 {
        let boundary = 1_u32 << width;
        for base in [boundary.saturating_sub(1).max(2), boundary, boundary + 1] {
            for n in [0, 1, u64::MAX - 1, u64::MAX] {
                let expected = ricemath_qmc::radical_inverse_exact(n, base)?;
                let mut out = capi::RmQmcFraction {
                    num_lo: u64::MAX,
                    num_hi: u64::MAX,
                    den_lo: 0,
                    den_hi: 0,
                };
                // SAFETY: out is exclusive aligned writable storage; null detail is permitted.
                let code = unsafe {
                    capi::rm_qmc_radical_inverse_exact(n, base, &raw mut out, ptr::null_mut())
                };
                assert_eq!(code, 0);
                assert_eq!(capi::rm_qmc_error_kind(code), 0);
                // SAFETY: the export returns a static null-terminated string.
                let name = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
                assert_eq!(name.to_bytes_with_nul(), b"ok\0");
                assert_eq!(capi::fraction_value(&out), expected);
            }
        }
    }
    Ok(())
}
