Previously not caught: 2; killed by this row: 0; equivalent: 2.

Locations refer to `capi/src/lib.rs` at the start of this row.

| Location | Mutation | Checkable reason |
|---|---|---|
| `fraction_value`, line 201, column 30 | Numerator `\|` to `^` | Equivalent: widening `num_lo` from `u64` fills only bits 0-63 and shifting `num_hi` left by 64 fills only bits 64-127, so those operands never share a set bit and OR equals XOR for every input. |
| `fraction_value`, line 202, column 30 | Denominator `\|` to `^` | Equivalent: widening `den_lo` from `u64` fills only bits 0-63 and shifting `den_hi` left by 64 fills only bits 64-127, so those operands never share a set bit and OR equals XOR for every input. |

`exported_fraction_matches_core_for_both_halves` in `capi/tests/mutants_3_fraction_value.rs` calls `rm_qmc_radical_inverse_exact` and compares `fraction_value` with `ricemath_qmc::radical_inverse_exact`. The case `n = u64::MAX - 1` and `base = u32::MAX` sets every half, including both high halves. Replacing either OR with XOR returns the same pair, because the halves occupy disjoint bits. No test can kill either mutation. The C header contract is the sum `num_lo + 2^64 * num_hi` (and the same sum for the denominator); that sum matches both operators for every `u64` pair.

## Timeout

`copy_text`, line 125, column 13, `-=` to `/=`: the mutated loop has no loop limit, because `len /= 1` leaves `len` unchanged whenever the cut splits a UTF-8 character, while the real `len -= 1` decreases `len` until a character boundary and stops at latest at zero.

The real loop is bounded by its starting length. The mutation is not a fault in the real code, and this row does not change `capi/src/`. `tests::copy_text_empty_and_short_zeroed_buffers` in `capi/src/lib.rs` enters the loop with `"é"` and a two-byte buffer. `detail_text_truncates_before_split_utf8_and_keeps_final_nul` in `capi/tests/mutants_1_fraction_value.rs` enters it through error-detail text. The mutation runner must stop that nonterminating mutant with its timeout. The unmutated tests finish in less than a second.

## Verification

cargo-mutants 27.1.0 examined every mutant of `fraction_value` and `copy_text` (14 mutants) using the package unit tests plus `mutants_1_fraction_value` and `mutants_3_fraction_value`. The unmutated baseline passed in 6 seconds of build and 0 seconds of test. The run caught 11 mutants, missed 2, and timed out 1, in 3 minutes. The missed mutants are the two XOR replacements in the table above. The timeout is `copy_text` line 125, `-=` to `/=`, stopped after 120 seconds of test. Exit status 3 is those expected misses and that timeout.

The four new tests finish in 0.00 seconds. `cargo clippy --offline --locked -j 2 -p ricemath-qmc-capi --all-targets -- -D warnings` reports no warnings. No line of `capi/src/` is changed.
