//! Fraction reconstruction boundaries and exported exact-fraction errors.
use core::{ffi::CStr, ptr};
use ricemath_qmc::Error;
use ricemath_qmc_capi as capi;

fn status(code: i32, expected: i32, kind: i32, name: &str) {
    assert_eq!(code, expected);
    assert_eq!(capi::rm_qmc_error_kind(code), kind);
    // SAFETY: the export returns a static, null-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
    assert_eq!(actual.to_bytes(), name.as_bytes());
}

#[test]
fn fraction_reconstruction_preserves_each_of_128_bits() {
    // Given each numerator and denominator bit, when split and reconstructed,
    // then both integers survive, including the boundary between the halves.
    for bit in 0..128 {
        let value = 1_u128 << bit;
        for expected in [(value, !value), (!value, value), (value, value)] {
            assert_eq!(capi::fraction_value(&capi::fraction_of(expected)), expected);
        }
    }
    for expected in [(0, 0), (u128::MAX, u128::MAX)] {
        assert_eq!(capi::fraction_value(&capi::fraction_of(expected)), expected);
    }
}

#[test]
fn exported_exact_fraction_matches_core_at_integer_boundaries() -> Result<(), Error> {
    // Given boundary indices and bases, when C returns an exact fraction,
    // then its reconstructed integers equal the core result.
    for n in [0, 1, u64::MAX / 2, u64::MAX - 1, u64::MAX] {
        for base in [2, 3, u32::MAX] {
            let expected = ricemath_qmc::radical_inverse_exact(n, base)?;
            let mut out = capi::fraction_of((u128::MAX, 0));
            let mut detail = capi::fault_of(
                &Error::LengthMismatch {
                    name: "out",
                    expected: 2,
                    got: 1,
                },
                &["out"],
            )
            .detail();
            // SAFETY: output and detail are separate aligned writable local objects.
            let code = unsafe {
                capi::rm_qmc_radical_inverse_exact(n, base, &raw mut out, &raw mut detail)
            };
            status(code, 0, 0, "ok");
            assert_eq!(capi::fraction_value(&out), expected);
            assert_eq!(detail.code, 0);
            assert_eq!(
                (detail.set, detail.expected, detail.found, detail.index),
                (0, 0, 0, 0)
            );
            assert_eq!(detail.expected_value.to_bits(), 0);
            assert_eq!(detail.found_value.to_bits(), 0);
            assert_eq!(detail.field, [0; 32]);
            assert_eq!(detail.reason, [0; 128]);
        }
    }
    Ok(())
}

#[test]
fn exported_exact_fraction_errors_preserve_output() {
    // Given an invalid base or null output, when called through C, then the
    // exact code, kind, name and detail identify the failed argument.
    let marker = capi::fraction_of((u128::MAX, u128::MAX));
    for base in [0, 1] {
        let mut out = marker;
        let error = ricemath_qmc::radical_inverse_exact(u64::MAX, base).unwrap_err();
        let expected = capi::fault_of(&error, &["n", "base", "out"]).detail();
        let mut detail = capi::fault_of(
            &Error::LengthMismatch {
                name: "dirty",
                expected: 99,
                got: 98,
            },
            &["dirty"],
        )
        .detail();
        // SAFETY: output and detail are separate aligned writable local objects.
        let code = unsafe {
            capi::rm_qmc_radical_inverse_exact(u64::MAX, base, &raw mut out, &raw mut detail)
        };
        status(code, 513, 1, "invalid_input");
        assert_eq!(detail, expected);
        assert_eq!(detail.set, 0);
        assert_eq!(out, marker);
    }
    // SAFETY: null output and optional null detail are supported and checked by the export.
    let code =
        unsafe { capi::rm_qmc_radical_inverse_exact(0, 2, ptr::null_mut(), ptr::null_mut()) };
    status(code, 771, 3, "null_pointer");
}
