#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};

    // Each call uses live, aligned local storage, or a null pointer checked by the boundary.
    macro_rules! call {
        ($f:ident($($a:expr),* $(,)?)) => {{
            // SAFETY: test arguments provide valid exclusive output storage or null.
            unsafe { $f($($a),*) }
        }};
    }
    macro_rules! float_tests {
        ($test:ident, $t:ty, $rad:ident, $vdc:ident, $unit:ident, $owen:ident, $halton:ident) => {
            #[test]
            fn $test() {
                let mut out: $t = -1.0;
                for base in [2, 3] {
                    assert_eq!(call!($rad(5, base, &raw mut out)), 0);
                    assert_eq!(out.to_bits(), ricemath_qmc::radical_inverse::<$t>(5, base).unwrap_or_default().to_bits());
                }
                assert_eq!(call!($vdc(1, &raw mut out)), 0);
                assert_eq!(out.to_bits(), ricemath_qmc::van_der_corput::<$t>(1).to_bits());
                assert_eq!(call!($unit(u64::MAX, &raw mut out)), 0);
                assert_eq!(out.to_bits(), ricemath_qmc::unit_from_u64::<$t>(u64::MAX).to_bits());
                assert_eq!(call!($owen(1, 7, &raw mut out)), 0);
                assert_eq!(out.to_bits(), ricemath_qmc::owen_van_der_corput::<$t>(1, 7).to_bits());
                for len in [1, 3, 1000] {
                    let mut actual = [-1.0 as $t; 1000];
                    let mut expected = [0.0 as $t; 1000];
                    assert_eq!(ricemath_qmc::halton_point(5, &mut expected[..len]), Ok(()));
                    assert_eq!(call!($halton(5, actual.as_mut_ptr(), len)), 0);
                    for (a, b) in actual.iter().zip(&expected).take(len) {
                        assert_eq!(a.to_bits(), b.to_bits());
                    }
                }
                out = -1.0;
                assert_eq!(call!($rad(5, 1, &raw mut out)), 513);
                assert_eq!(out.to_bits(), (-1.0 as $t).to_bits());
                let mut point = [-1.0 as $t; 1001];
                for len in [0, 1001] {
                    assert_eq!(call!($halton(5, point.as_mut_ptr(), len)), 513);
                    assert!(point.iter().all(|v| v.to_bits() == (-1.0 as $t).to_bits()));
                    assert_eq!(call!($halton(5, ptr::null_mut(), len)), 515);
                }
                assert_eq!(call!($rad(5, 2, ptr::null_mut())), 771);
            }
        };
    }
    float_tests!(f64_outputs_and_errors, f64, rm_qmc_radical_inverse, rm_qmc_van_der_corput, rm_qmc_unit_from_u64, rm_qmc_owen_van_der_corput, rm_qmc_halton_point);
    float_tests!(f32_outputs_and_errors, f32, rm_qmc_radical_inverse_f32, rm_qmc_van_der_corput_f32, rm_qmc_unit_from_u64_f32, rm_qmc_owen_van_der_corput_f32, rm_qmc_halton_point_f32);

    #[test]
    fn integer_outputs_and_errors() {
        let mut prime = 99;
        assert_eq!(call!(rm_qmc_nth_prime(3, &raw mut prime)), 0);
        assert_eq!(prime, 7);
        assert_eq!(call!(rm_qmc_nth_prime(1000, &raw mut prime)), 257);
        assert_eq!(prime, 7);
        let mut out = 0;
        assert_eq!(call!(rm_qmc_mix64(1, &raw mut out)), 0);
        assert_eq!(out, ricemath_qmc::mix64(1));
        assert_eq!(call!(rm_qmc_dimension_seed(7, 2, &raw mut out)), 0);
        assert_eq!(out, ricemath_qmc::dimension_seed(7, 2));
        assert_eq!(call!(rm_qmc_owen_scramble_u64(1, 7, &raw mut out)), 0);
        assert_eq!(out, ricemath_qmc::owen_scramble_u64(1, 7));
        assert_eq!(call!(rm_qmc_mix64(1, ptr::null_mut())), 515);
        let marker = fraction_of((u128::MAX, 1));
        let mut fraction = marker;
        assert_eq!(call!(rm_qmc_radical_inverse_exact(5, 0, &raw mut fraction)), 513);
        assert_eq!(fraction, marker);
        assert_eq!(call!(rm_qmc_radical_inverse_exact(5, 2, &raw mut fraction)), 0);
        assert_eq!(fraction, RmQmcFraction { num_lo: 5, num_hi: 0, den_lo: 8, den_hi: 0 });
        assert_eq!(call!(rm_qmc_radical_inverse_exact(u64::MAX, 3, &raw mut fraction)), 0);
        assert_eq!(Ok(fraction), ricemath_qmc::radical_inverse_exact(u64::MAX, 3).map(fraction_of));
        assert_ne!(fraction.den_hi, 0);
        assert_eq!(call!(rm_qmc_radical_inverse_exact(5, 2, ptr::null_mut())), 771);
        assert_eq!(fraction_value(&marker), (u128::MAX, 1));
    }
    #[test]
    fn metadata_and_layout() {
        assert_eq!(error_code(&Error::LengthMismatch { name: "b", expected: 2, got: 3 }, &["a", "b"]), 514);
        assert_eq!(rm_qmc_error_kind(514), 2);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"length_mismatch"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (99, c"unknown")] {
            // SAFETY: the export returns a static null-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_qmc_error_kind_name(code)) }, name);
        }
        // SAFETY: the version export returns a static null-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_qmc_version()) }.to_bytes(), ricemath_qmc::VERSION.as_bytes());
        assert_eq!(size_of::<RmQmcFraction>(), 32);
        assert_eq!(offset_of!(RmQmcFraction, num_lo), 0);
        assert_eq!(offset_of!(RmQmcFraction, num_hi), 8);
        assert_eq!(offset_of!(RmQmcFraction, den_lo), 16);
        assert_eq!(offset_of!(RmQmcFraction, den_hi), 24);
    }
}
