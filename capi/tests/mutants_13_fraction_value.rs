//! C-visible fraction boundaries supporting the equivalent-mutant audit.
use core::{ffi::CStr, ptr};
use ricemath_qmc::Error;
use ricemath_qmc_capi as capi;

fn detail() -> capi::RmQmcErrorDetail {
    capi::fault_of(
        &Error::LengthMismatch {
            name: "out",
            expected: 2,
            got: 1,
        },
        &["n", "base", "out"],
    )
    .detail()
}

fn check_kind(code: i32, kind: i32, name: &CStr) {
    assert_eq!(capi::rm_qmc_error_kind(code), kind);
    // SAFETY: the export returns a static nul-terminated string for every code.
    let actual = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
    assert_eq!(actual.to_bytes_with_nul(), name.to_bytes_with_nul());
}

#[test]
fn exported_fraction_matches_core_at_radix_power_boundaries() -> Result<(), Error> {
    // Given radix powers around the limb seam, when the C export writes a
    // fraction, then its limbs and reconstructed integers equal the core result.
    for base in [2_u32, 3, 65_535, 65_536, 65_537, u32::MAX] {
        let mut power = 1_u64;
        loop {
            for n in [power - 1, power, power.saturating_add(1), u64::MAX] {
                let expected = ricemath_qmc::radical_inverse_exact(n, base)?;
                let mut out = capi::fraction_of((u128::MAX, 0));
                let mut d = detail();
                // SAFETY: out and d are distinct aligned exclusive writable locals.
                let code = unsafe {
                    capi::rm_qmc_radical_inverse_exact(n, base, &raw mut out, &raw mut d)
                };
                assert_eq!(code, 0);
                check_kind(code, 0, c"ok");
                for (lo, hi, integer) in [
                    (out.num_lo, out.num_hi, expected.0),
                    (out.den_lo, out.den_hi, expected.1),
                ] {
                    assert_eq!(u128::from(lo), integer & u128::from(u64::MAX));
                    assert_eq!(u128::from(hi), integer >> 64);
                }
                assert_eq!(capi::fraction_value(&out), expected);
                assert_eq!((d.code, d.set), (0, 0));
                assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
                assert_eq!(d.expected_value.to_bits(), 0);
                assert_eq!(d.found_value.to_bits(), 0);
                assert_eq!(d.field, [0; 32]);
                assert_eq!(d.reason, [0; 128]);
            }
            let Some(next) = power.checked_mul(u64::from(base)) else {
                break;
            };
            power = next;
        }
    }
    Ok(())
}

#[test]
fn exported_fraction_errors_keep_output_and_identify_argument() {
    // Given invalid bases or a null output, when the C export rejects the
    // call, then its exact status and details identify the offending argument.
    for base in [0, 1] {
        let core_error = ricemath_qmc::radical_inverse_exact(u64::MAX, base).unwrap_err();
        let marker = capi::fraction_of((u128::MAX, u128::MAX));
        let mut out = marker;
        let mut d = detail();
        // SAFETY: out and d are distinct aligned exclusive writable locals.
        let code =
            unsafe { capi::rm_qmc_radical_inverse_exact(u64::MAX, base, &raw mut out, &raw mut d) };
        assert_eq!(code, 513);
        check_kind(code, 1, c"invalid_input");
        assert_eq!(out, marker);
        assert_eq!(
            d,
            capi::fault_of(&core_error, &["n", "base", "out"]).detail()
        );
    }
    let mut d = detail();
    // SAFETY: a null output is explicitly supported; d is exclusive writable storage.
    let code = unsafe { capi::rm_qmc_radical_inverse_exact(0, 2, ptr::null_mut(), &raw mut d) };
    assert_eq!(code, 771);
    check_kind(code, 3, c"null_pointer");
    assert_eq!((d.code, d.set), (771, 0));
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0);
    assert_eq!(d.found_value.to_bits(), 0);
    assert_eq!(&d.field[..4], &[111, 117, 116, 0]);
    assert!(d.field[4..].iter().all(|&c| c == 0));
    let reason: Vec<_> = d.reason.iter().map(|c| c.to_ne_bytes()[0]).collect();
    assert_eq!(&reason[..20], b"the pointer is null\0");
    assert!(reason[20..].iter().all(|&b| b == 0));
}

#[test]
fn exported_kind_names_cover_all_kinds_and_packed_argument_bits() {
    // Given each error kind, when exported helpers decode packed status codes,
    // then the exact low byte and terminated kind name match the C contract.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"length_mismatch"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for prefix in [0, 256, 65_536, i32::MIN, i32::MAX & !255] {
            check_kind(prefix | kind, kind, name);
        }
    }
}
