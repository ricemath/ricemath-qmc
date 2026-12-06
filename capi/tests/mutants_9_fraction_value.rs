//! Boundary checks supporting the fraction-join equivalence audit.
use core::ffi::CStr;
use ricemath_qmc::Error;
use ricemath_qmc_capi as capi;

#[test]
fn exported_fraction_matches_core_near_largest_base() -> Result<(), Error> {
    // Given bases near u32::MAX and indices around the base boundary, when
    // the C export succeeds, then its limbs and cleared details match the core.
    for base in [u32::MAX, u32::MAX - 1, u32::MAX - 2] {
        let boundary = u64::from(base);
        for n in [0, boundary - 1, boundary, boundary + 1, u64::MAX] {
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
            // SAFETY: out and detail are separate aligned, exclusively writable locals.
            let code = unsafe {
                capi::rm_qmc_radical_inverse_exact(n, base, &raw mut out, &raw mut detail)
            };
            assert_eq!(code, 0);
            assert_eq!(capi::rm_qmc_error_kind(code), 0);
            // SAFETY: the exported name is a static null-terminated string.
            let name = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
            assert_eq!(name.to_bytes_with_nul(), b"ok\0");
            for (lo, hi, integer) in [
                (out.num_lo, out.num_hi, expected.0),
                (out.den_lo, out.den_hi, expected.1),
            ] {
                assert_eq!(u128::from(lo), integer & u128::from(u64::MAX));
                assert_eq!(u128::from(hi), integer >> 64);
            }
            assert_eq!(capi::fraction_value(&out), expected);
            assert_eq!((detail.code, detail.set), (0, 0));
            assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
            assert_eq!(detail.expected_value.to_bits(), 0);
            assert_eq!(detail.found_value.to_bits(), 0);
            assert_eq!(detail.field, [0; 32]);
            assert_eq!(detail.reason, [0; 128]);
        }
    }
    Ok(())
}

#[test]
fn exported_kind_names_match_exact_packed_codes() {
    // Given each kind and an argument position, when the exported helpers
    // decode the packed status, then the exact kind and terminated name agree.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"length_mismatch"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for position in [0, 1, 255] {
            let code = position * 256 + kind;
            assert_eq!(capi::rm_qmc_error_kind(code), kind);
            // SAFETY: each returned pointer addresses a static null-terminated name.
            let actual = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
            assert_eq!(actual.to_bytes_with_nul(), name.to_bytes_with_nul());
        }
    }
}
