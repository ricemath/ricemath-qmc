//! C fraction limbs for indices with each possible leading bit.
use core::ffi::CStr;
use ricemath_qmc::Error;
use ricemath_qmc_capi as capi;

#[test]
fn exported_fraction_limbs_match_core_for_each_index_width() -> Result<(), Error> {
    // Given indices with each leading bit and odd bases, when the C export
    // succeeds, then every limb matches the core and error details are cleared.
    for base in [3, 257, u32::MAX] {
        for bit in 0..64 {
            let leading = 1_u64 << bit;
            for n in [leading, leading - 1, u64::MAX ^ (leading - 1)] {
                let expected = ricemath_qmc::radical_inverse_exact(n, base)?;
                let mut out = capi::RmQmcFraction {
                    num_lo: u64::MAX,
                    num_hi: u64::MAX,
                    den_lo: u64::MAX,
                    den_hi: u64::MAX,
                };
                let mut detail = capi::fault_of(
                    &Error::LengthMismatch {
                        name: "out",
                        expected: 2,
                        got: 1,
                    },
                    &["n", "base", "out"],
                )
                .detail();
                // SAFETY: out and detail are exclusive, aligned local values with no overlap.
                let code = unsafe {
                    capi::rm_qmc_radical_inverse_exact(n, base, &raw mut out, &raw mut detail)
                };
                assert_eq!(code, 0);
                assert_eq!(capi::rm_qmc_error_kind(code), 0);
                // SAFETY: the export returns a static null-terminated string.
                let name = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
                assert_eq!(name.to_bytes_with_nul(), b"ok\0");
                assert_eq!(u128::from(out.num_lo), expected.0 & u128::from(u64::MAX));
                assert_eq!(u128::from(out.num_hi), expected.0 >> 64);
                assert_eq!(u128::from(out.den_lo), expected.1 & u128::from(u64::MAX));
                assert_eq!(u128::from(out.den_hi), expected.1 >> 64);
                assert_eq!(capi::fraction_value(&out), expected);
                assert_eq!((detail.code, detail.set), (0, 0));
                assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
                assert_eq!(detail.expected_value.to_bits(), 0);
                assert_eq!(detail.found_value.to_bits(), 0);
                assert_eq!(detail.field, [0; 32]);
                assert_eq!(detail.reason, [0; 128]);
            }
        }
    }
    Ok(())
}
