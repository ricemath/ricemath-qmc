//! Fraction join seen by a C caller, and the note for the two equivalent mutants.
use core::ffi::{CStr, c_char};
use core::ptr;

use ricemath_qmc::Error;
use ricemath_qmc_capi as capi;

fn check_status(code: i32, expected: i32, name: &str) {
    assert_eq!(code, expected);
    assert_eq!(capi::rm_qmc_error_kind(code), expected & 255);
    // SAFETY: the export returns a static null-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_qmc_error_kind_name(code)) };
    assert_eq!(actual.to_bytes(), name.as_bytes());
}

fn text_eq(actual: &[c_char], expected: &str) {
    let mut seen = actual.iter().map(|c| c.to_ne_bytes()[0]);
    for byte in expected.bytes() {
        assert_eq!(seen.next(), Some(byte));
    }
    assert!(seen.all(|byte| byte == 0));
}

fn check_detail(detail: &capi::RmQmcErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(detail.code, code);
    assert_eq!(
        (detail.set, detail.expected, detail.found, detail.index),
        (0, 0, 0, 0)
    );
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    text_eq(&detail.field, field);
    text_eq(&detail.reason, reason);
}

fn dirty_detail() -> capi::RmQmcErrorDetail {
    capi::RmQmcErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 99,
        found: 98,
        index: 97,
        expected_value: -1.0,
        found_value: -2.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn base_code() -> i32 {
    capi::error_code(
        &Error::InvalidInput {
            name: "base",
            reason: "must be at least 2",
        },
        &["n", "base", "out"],
    )
}

#[test]
fn exported_fraction_matches_core_for_both_halves() -> Result<(), Error> {
    for (index, base) in [
        (0, 2),
        (u64::MAX, 2),
        (u64::MAX, u32::MAX),
        (u64::MAX - 1, u32::MAX),
        (1, u32::MAX),
    ] {
        let expected = ricemath_qmc::radical_inverse_exact(index, base)?;
        let marker = capi::fraction_of((u128::MAX, 1));
        let mut fraction = marker;
        let mut detail = dirty_detail();
        // SAFETY: fraction and detail are separate aligned writable local objects.
        let code = unsafe {
            capi::rm_qmc_radical_inverse_exact(index, base, &raw mut fraction, &raw mut detail)
        };
        check_status(code, 0, "ok");
        check_detail(&detail, 0, "", "");
        assert_eq!(fraction, capi::fraction_of(expected));
        assert_eq!(capi::fraction_value(&fraction), expected);
        assert_eq!(capi::fraction_value(&capi::fraction_of(expected)), expected);
    }
    let both = ricemath_qmc::radical_inverse_exact(u64::MAX - 1, u32::MAX)?;
    let joined = capi::fraction_of(both);
    assert_ne!(joined.num_lo, 0);
    assert_ne!(joined.num_hi, 0);
    assert_ne!(joined.den_lo, 0);
    assert_ne!(joined.den_hi, 0);
    assert_eq!(capi::fraction_value(&joined), both);
    for pair in [(0, 1), (u128::MAX, u128::MAX), both] {
        assert_eq!(capi::fraction_value(&capi::fraction_of(pair)), pair);
    }
    Ok(())
}

#[test]
fn radical_inverse_exact_rejects_null_output_and_base_below_two() {
    let marker = capi::fraction_of((u128::MAX, 1));
    let mut fraction = marker;
    for base in [0, 1] {
        fraction = marker;
        let mut detail = dirty_detail();
        // SAFETY: fraction and detail are separate aligned writable local objects.
        let code = unsafe {
            capi::rm_qmc_radical_inverse_exact(5, base, &raw mut fraction, &raw mut detail)
        };
        let expected = base_code();
        check_status(code, expected, "invalid_input");
        check_detail(&detail, expected, "base", "must be at least 2");
        assert_eq!(fraction, marker);
    }
    let mut detail = dirty_detail();
    // SAFETY: detail is an aligned writable local object and the output pointer is null.
    let code =
        unsafe { capi::rm_qmc_radical_inverse_exact(0, 2, ptr::null_mut(), &raw mut detail) };
    let expected = capi::null_code(2);
    check_status(code, expected, "null_pointer");
    check_detail(&detail, expected, "out", "the pointer is null");
    assert_eq!(fraction, marker);
    // SAFETY: both pointers are null, which the export accepts for this check.
    let code =
        unsafe { capi::rm_qmc_radical_inverse_exact(0, 2, ptr::null_mut(), ptr::null_mut()) };
    check_status(code, capi::null_code(2), "null_pointer");
}

#[test]
fn u64_halves_occupy_disjoint_u128_bits() {
    let low_mask = u128::from(u64::MAX);
    let high_mask = u128::from(u64::MAX) << 64;
    assert_eq!(low_mask & high_mask, 0);
    assert_eq!(low_mask | high_mask, u128::MAX);
    for (lo, hi) in [
        (0_u64, 0_u64),
        (1, 1),
        (u64::MAX, u64::MAX),
        (1, u64::MAX),
        (u64::MAX, 0),
    ] {
        let low = u128::from(lo);
        let high = u128::from(hi) << 64;
        assert_eq!(low & high_mask, 0);
        assert_eq!(high & low_mask, 0);
        assert_eq!(low | high, low ^ high);
    }
}

#[test]
fn survivor_note_lists_equivalent_joins_and_the_unbounded_timeout() {
    const NOTE: &str = include_str!("../../docs/mutants/capi-3-fraction-value.md");
    let first = NOTE.lines().next().unwrap_or_default();
    assert_eq!(
        first,
        "Previously not caught: 2; killed by this row: 0; equivalent: 2."
    );
    let mut equivalent_rows = 0;
    for line in NOTE.lines() {
        if !line.contains("Equivalent:") {
            continue;
        }
        equivalent_rows += 1;
        assert!(line.contains("column 30"), "{line}");
        assert!(line.contains("to `^`"), "{line}");
        assert!(line.contains("fraction_value"), "{line}");
        let reason = line.split("Equivalent:").nth(1).unwrap_or_default();
        let reason = reason.trim().trim_end_matches('|').trim();
        assert!(reason.ends_with('.'), "{reason}");
        assert_eq!(reason.matches('.').count(), 1, "{reason}");
    }
    assert_eq!(equivalent_rows, 2);
    assert!(NOTE.contains("line 201, column 30"), "{NOTE}");
    assert!(NOTE.contains("line 202, column 30"), "{NOTE}");
    assert!(NOTE.contains("line 125, column 13"), "{NOTE}");
    assert!(NOTE.contains("`-=` to `/=`"), "{NOTE}");
    assert!(NOTE.contains("no loop limit"), "{NOTE}");
}
