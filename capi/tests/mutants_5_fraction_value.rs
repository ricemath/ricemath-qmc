//! C fraction boundaries and UTF-8 detail truncation for the mutation audit.
use core::ffi::CStr;
use ricemath_qmc::Error;
use ricemath_qmc_capi as capi;

#[test]
fn exported_fraction_preserves_core_halves_across_index_bits() -> Result<(), Error> {
    // Given indices at each bit boundary, when C writes exact fractions,
    // then all four halves reconstruct the same integers as the core.
    for bit in 0..64 {
        let pivot = 1_u64 << bit;
        for n in [pivot - 1, pivot, pivot.saturating_add(1)] {
            for base in [2, 3, u32::MAX] {
                let expected = ricemath_qmc::radical_inverse_exact(n, base)?;
                let mut out = capi::fraction_of((u128::MAX, 0));
                // SAFETY: out is aligned exclusive local storage; null detail is permitted.
                let code = unsafe {
                    capi::rm_qmc_radical_inverse_exact(n, base, &raw mut out, core::ptr::null_mut())
                };
                assert_eq!(code, 0);
                assert_eq!(capi::fraction_value(&out), expected);
                assert_eq!(out, capi::fraction_of(expected));
            }
        }
    }
    Ok(())
}

fn text(bytes: &[core::ffi::c_char]) -> Vec<u8> {
    bytes.iter().map(|c| c.to_ne_bytes()[0]).collect()
}

#[test]
fn detail_truncates_four_byte_characters_and_preserves_final_nul() {
    // Given text at and across each detail capacity, when details are built,
    // then truncation retains complete UTF-8 characters and zero terminators.
    const FIELD: &str = "🦀🦀🦀🦀🦀🦀🦀🦀";
    const REASON: &str = concat!(
        "🦀🦀🦀🦀🦀🦀🦀🦀",
        "🦀🦀🦀🦀🦀🦀🦀🦀",
        "🦀🦀🦀🦀🦀🦀🦀🦀",
        "🦀🦀🦀🦀🦀🦀🦀🦀"
    );
    for (field, reason, field_len, reason_len) in [
        (FIELD, REASON, 28, 124),
        (&FIELD[..28], &REASON[..124], 28, 124),
        ("", "", 0, 0),
        (
            "123456789012345678901234567890123",
            concat!(
                "1234567890123456789012345678901234",
                "1234567890123456789012345678901234",
                "1234567890123456789012345678901234",
                "123456789012345678901234567890123"
            ),
            31,
            127,
        ),
    ] {
        let detail = capi::fault_of(
            &Error::InvalidInput {
                name: field,
                reason,
            },
            &[field],
        )
        .detail();
        assert_eq!(detail.code, 257);
        assert_eq!(detail.set, 0);
        assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
        assert_eq!(detail.expected_value.to_bits(), 0);
        assert_eq!(detail.found_value.to_bits(), 0);
        for (buffer, source, len) in [
            (text(&detail.field), field, field_len),
            (text(&detail.reason), reason, reason_len),
        ] {
            assert_eq!(&buffer[..len], &source.as_bytes()[..len]);
            assert!(buffer[len..].iter().all(|&byte| byte == 0));
            assert!(core::str::from_utf8(&buffer[..len]).is_ok());
        }
    }
}

#[test]
fn exported_kind_names_decode_only_the_low_byte() {
    // Given every defined kind with argument bits, when decoded by the exports,
    // then the exact numeric kind and its static C name are preserved.
    for (kind, name) in [
        (0, "ok"),
        (1, "invalid_input"),
        (2, "length_mismatch"),
        (3, "null_pointer"),
        (4, "panic"),
        (5, "unknown_error"),
        (6, "unknown"),
        (255, "unknown"),
    ] {
        for prefix in [0, 256, 65_536, i32::MIN, i32::MAX & !255] {
            let code = prefix | kind;
            assert_eq!(capi::rm_qmc_error_kind(code), kind);
            // SAFETY: the export returns a static null-terminated string.
            let actual = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
        }
    }
}
