//! Regression tests for fraction reconstruction and cached-table C errors.
use core::{ffi::CStr, mem::MaybeUninit, ptr};
use ricemath_qmc::{Error, sobol_table::SobolTable};
use ricemath_qmc_capi as capi;

fn detail() -> capi::RmQmcErrorDetail {
    capi::fault_of(
        &Error::LengthMismatch {
            name: "dirty",
            expected: 99,
            got: 98,
        },
        &["dirty"],
    )
    .detail()
}

fn check_status(code: i32, expected: i32, name: &str) {
    assert_eq!(code, expected);
    assert_eq!(capi::rm_qmc_error_kind(code), expected & 255);
    // SAFETY: the export returns a static null-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
    assert_eq!(actual.to_bytes(), name.as_bytes());
}

fn check_detail(d: &capi::RmQmcErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(d.code, code);
    assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0);
    assert_eq!(d.found_value.to_bits(), 0);
    for (actual, expected) in [(&d.field[..], field), (&d.reason[..], reason)] {
        let bytes: Vec<u8> = actual.iter().map(|c| c.to_ne_bytes()[0]).collect();
        assert!(
            bytes.iter().copied().eq(expected
                .bytes()
                .chain(core::iter::repeat_n(0, bytes.len() - expected.len())))
        );
    }
}

#[test]
fn exported_fraction_preserves_high_denominator_bits() -> Result<(), Error> {
    for (index, base) in [
        (0, 2),
        (u64::MAX, 2),
        (u64::MAX, u32::MAX),
        (u64::MAX - 1, u32::MAX),
    ] {
        let expected = ricemath_qmc::radical_inverse_exact(index, base)?;
        let mut fraction = capi::fraction_of((u128::MAX, u128::MAX));
        let mut d = detail();
        // SAFETY: fraction and detail are separate aligned writable local objects.
        let code = unsafe {
            capi::rm_qmc_radical_inverse_exact(index, base, &raw mut fraction, &raw mut d)
        };
        check_status(code, 0, "ok");
        check_detail(&d, 0, "", "");
        assert_eq!(fraction, capi::fraction_of(expected));
        assert_eq!(capi::fraction_value(&fraction), expected);
    }
    Ok(())
}

#[test]
fn kind_names_decode_every_kind_with_argument_bits() {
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
        for high in [0, 256, 0x7fff_ff00, i32::MIN] {
            check_status(high | kind, high | kind, name);
            assert_eq!(capi::rm_qmc_error_kind(high | kind), kind);
        }
    }
}

#[test]
fn cached_exports_identify_null_output_at_each_argument_position() -> Result<(), Error> {
    let mut storage = MaybeUninit::<capi::RmQmcSobolTable>::uninit();
    let mut d = detail();
    // SAFETY: storage and detail are separate aligned writable local objects.
    let code = unsafe { capi::rm_qmc_sobol_table_init(2, storage.as_mut_ptr(), &raw mut d) };
    check_status(code, 0, "ok");
    // SAFETY: successful initialization wrote the entire table.
    let table = unsafe { storage.assume_init() };
    macro_rules! null_output {
        ($function:ident, ($($arg:expr),*), $expected:expr) => {
            for len in [0, 1, 2] {
                d = detail();
                // SAFETY: table is initialized; null output is checked; detail is exclusive.
                let code = unsafe {
                    capi::$function(&raw const table, $($arg,)* ptr::null_mut(), len, &raw mut d)
                };
                check_status(code, $expected, "null_pointer");
                check_detail(&d, $expected, "out", "the pointer is null");
            }
        };
    }
    null_output!(rm_qmc_sobol_point_u64_with, (u64::MAX), 771);
    null_output!(rm_qmc_sobol_point_with, (u64::MAX), 771);
    null_output!(rm_qmc_sobol_point_with_f32, (u64::MAX), 771);
    null_output!(rm_qmc_sobol_points_with, (0, 1), 1027);
    null_output!(rm_qmc_sobol_points_with_f32, (0, 1), 1027);

    let core_table = SobolTable::<64>::new(2)?;
    let mut expected = [0.0_f64; 2];
    ricemath_qmc::sobol_point_with(&core_table, u64::MAX, &mut expected)?;
    let mut out = [-1.0_f64; 2];
    // SAFETY: table is initialized; output and detail are separate writable local objects.
    let code = unsafe {
        capi::rm_qmc_sobol_point_with(&raw const table, u64::MAX, out.as_mut_ptr(), 2, &raw mut d)
    };
    check_status(code, 0, "ok");
    check_detail(&d, 0, "", "");
    assert_eq!(out.map(f64::to_bits), expected.map(f64::to_bits));
    Ok(())
}

#[test]
fn detail_text_truncates_before_split_utf8_and_keeps_final_nul() {
    const FIELD: &str = concat!("1234567890", "1234567890", "1234567890", "é");
    const REASON: &str = concat!(
        "123456789012345678901234567890123456789012345678901234567890",
        "123456789012345678901234567890123456789012345678901234567890",
        "123456",
        "€"
    );
    const EXACT_FIELD: &str = "123456789012345678901234567890x";
    const EXACT_REASON: &str = concat!(
        "123456789012345678901234567890123456789012345678901234567890",
        "123456789012345678901234567890123456789012345678901234567890",
        "123456x"
    );
    let fault = capi::fault_of(
        &Error::InvalidInput {
            name: FIELD,
            reason: REASON,
        },
        &[FIELD],
    );
    let d = fault.detail();
    check_detail(
        &d,
        257,
        FIELD.trim_end_matches('é'),
        REASON.trim_end_matches('€'),
    );
    let exact = capi::fault_of(
        &Error::InvalidInput {
            name: EXACT_FIELD,
            reason: EXACT_REASON,
        },
        &[],
    )
    .detail();
    check_detail(&exact, 1, EXACT_FIELD, EXACT_REASON);
}
