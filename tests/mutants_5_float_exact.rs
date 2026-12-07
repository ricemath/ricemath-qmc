//! Tests that kill the mutants of `src/float.rs` that the other tests did not catch.
//! The equivalent mutants of `src/float.rs` and `src/exact.rs` are listed in
//! `docs/mutants/5-float-exact.md`.

use ricemath_qmc::Float;

// An f64 value from its biased exponent and its fraction bits (sign positive).
fn f64_from_parts(exponent: u64, fraction: u64) -> f64 {
    f64::from_bits((exponent << 52) | fraction)
}

#[test]
fn values_far_below_half_the_least_f32_subnormal_narrow_to_signed_zero() {
    // Exact mathematics: the least positive f32 is 2^-149, so each nonzero value below
    // 2^-150 (biased f64 exponent below 1023 - 150 = 873) has the nearest f32 zero.
    // Exponent 862 is the value 2^-161 and its neighbors: the rounding shift there is 64.
    for exponent in 1..873_u64 {
        for fraction in [0, 1, 1 << 51, (1 << 52) - 1] {
            let value = f64_from_parts(exponent, fraction);
            assert_eq!(
                <f32 as Float>::from_f64(value).to_bits(),
                0,
                "exponent {exponent} fraction {fraction}"
            );
            assert_eq!(
                <f32 as Float>::from_f64(-value).to_bits(),
                1 << 31,
                "exponent {exponent} fraction {fraction}"
            );
        }
    }
    // The boundary values themselves: 2^-161 exactly and 2^-150 (a tie, even is 0).
    assert_eq!(
        <f32 as Float>::from_f64(f64_from_parts(862, 0)).to_bits(),
        0
    );
    assert_eq!(
        <f32 as Float>::from_f64(f64_from_parts(873, 0)).to_bits(),
        0
    );
    // Just above 2^-150 the nearest f32 is the least subnormal 2^-149.
    assert_eq!(
        <f32 as Float>::from_f64(f64_from_parts(873, 1)).to_bits(),
        1
    );
}

#[test]
fn nan_inputs_with_low_payload_bits_narrow_to_nan() {
    // A NaN stays NaN and keeps its sign, whatever its payload bits are.
    let payloads = [
        1,
        8,
        1 << 28,
        1 << 29,
        (1 << 51) | 8,
        (1 << 51) | (5 << 29),
        (1 << 52) - 1,
    ];
    for fraction in payloads {
        let value = f64_from_parts(0x7ff, fraction);
        assert!(value.is_nan());
        let positive = <f32 as Float>::from_f64(value);
        assert!(positive.is_nan(), "fraction {fraction:#x}");
        assert_eq!(positive.to_bits() >> 31, 0, "fraction {fraction:#x}");
        let negative = <f32 as Float>::from_f64(-value);
        assert!(negative.is_nan(), "fraction {fraction:#x}");
        assert_eq!(negative.to_bits() >> 31, 1, "fraction {fraction:#x}");
    }
}
