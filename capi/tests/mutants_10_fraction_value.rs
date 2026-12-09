//! Limb-boundary checks supporting the fraction-join equivalence audit.
use ricemath_qmc::Error;
use ricemath_qmc_capi as capi;

#[test]
fn fraction_limbs_round_trip_at_the_64_bit_seam() {
    // Given values whose set bits touch both sides of bit 64, when they are
    // split into C limbs and joined again, then the exact value comes back.
    let seam = 1_u128 << 64;
    for v in [0, 1, seam - 1, seam, seam + 1, u128::MAX, u128::MAX - seam] {
        let f = capi::fraction_of((v, u128::MAX - v));
        assert_eq!(u128::from(f.num_lo), v & u128::from(u64::MAX));
        assert_eq!(u128::from(f.num_hi), v >> 64);
        assert_eq!(capi::fraction_value(&f), (v, u128::MAX - v));
    }
}

#[test]
fn exported_base_two_fraction_matches_core_with_high_denominator() -> Result<(), Error> {
    // Given base 2 and indices with all 64 bits used, when the C export runs,
    // then the denominator needs the high limb and the join equals the core.
    for n in [u64::MAX, u64::MAX - 1, 1 << 63, (1 << 63) - 1] {
        let expected = ricemath_qmc::radical_inverse_exact(n, 2)?;
        let mut out = capi::fraction_of((0, 0));
        let mut detail = capi::fault_of(
            &Error::InvalidInput {
                name: "n",
                reason: "x",
            },
            &["n"],
        )
        .detail();
        // SAFETY: out and detail are separate aligned, exclusively writable locals.
        let code =
            unsafe { capi::rm_qmc_radical_inverse_exact(n, 2, &raw mut out, &raw mut detail) };
        assert_eq!(code, 0);
        assert_eq!(capi::rm_qmc_error_kind(code), 0);
        assert_eq!(detail.code, 0);
        assert_eq!(capi::fraction_value(&out), expected);
        assert_eq!(capi::fraction_value(&capi::fraction_of(expected)), expected);
    }
    Ok(())
}
