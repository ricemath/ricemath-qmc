//! C fraction output and detail checks at the 64-bit denominator boundary.
use core::ffi::CStr;
use ricemath_qmc::Error;
use ricemath_qmc_capi as capi;

#[test]
fn exported_fraction_crosses_the_denominator_half_boundary() -> Result<(), Error> {
    // Given indices around the largest one-limb power of each base, when the
    // C export succeeds, then its fraction and cleared details match the core.
    for base in [2, 3, 5, 257, 65_521, u32::MAX] {
        let mut power = u64::from(base);
        while let Some(next) = power.checked_mul(u64::from(base)) {
            power = next;
        }
        for n in [0, power - 1, power, power.saturating_add(1), u64::MAX] {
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
            assert_ne!(detail.set, 0);
            // SAFETY: out and detail are aligned exclusive local storage and do not overlap.
            let code = unsafe {
                capi::rm_qmc_radical_inverse_exact(n, base, &raw mut out, &raw mut detail)
            };
            assert_eq!(code, 0);
            assert_eq!(capi::rm_qmc_error_kind(code), 0);
            // SAFETY: the export returns a static null-terminated string.
            let name = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
            assert_eq!(name.to_bytes_with_nul(), b"ok\0");
            assert_eq!(capi::fraction_value(&out), expected);
            assert_eq!(u128::from(out.num_lo), expected.0 & u128::from(u64::MAX));
            assert_eq!(u128::from(out.num_hi), expected.0 >> 64);
            assert_eq!(u128::from(out.den_lo), expected.1 & u128::from(u64::MAX));
            assert_eq!(u128::from(out.den_hi), expected.1 >> 64);
            assert_cleared_detail(&detail);
            if n == power - 1 {
                assert_eq!(out.den_hi, 0);
            } else if n >= power {
                assert_ne!(out.den_hi, 0);
            }
        }
    }
    Ok(())
}

fn assert_cleared_detail(detail: &capi::RmQmcErrorDetail) {
    assert_eq!((detail.code, detail.set), (0, 0));
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    assert_eq!(detail.field, [0; 32]);
    assert_eq!(detail.reason, [0; 128]);
}
