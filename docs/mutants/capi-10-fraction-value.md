Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, `fraction_value`, numerator | `\|` to `^` | `u128::from(num_lo)` has set bits only in 0–63 and `u128::from(num_hi) << 64` has set bits only in 64–127, so the operands never share a set bit and OR equals XOR for every input. |
| `capi/src/lib.rs:202`, `fraction_value`, denominator | `\|` to `^` | `u128::from(den_lo)` has set bits only in 0–63 and `u128::from(den_hi) << 64` has set bits only in 64–127, so the operands never share a set bit and OR equals XOR for every input. |

No test can kill these two mutants. The new tests in
`capi/tests/mutants_10_fraction_value.rs` check the join at the 64-bit
seam (values `2^64 - 1`, `2^64`, `2^64 + 1`, `u128::MAX`) and compare the
output of `rm_qmc_radical_inverse_exact` in base 2, whose denominator for
64-bit indices needs the high limb, against the core
`radical_inverse_exact` result. They pass with the real code and with
both mutants, as the proof above requires.

## Timeout audit

`capi/src/lib.rs:125`, `copy_text`, `len -= 1` to `len /= 1`: dividing by
one leaves `len` unchanged, so when the candidate length falls inside a
multi-byte UTF-8 character the `while !text.is_char_boundary(len)` loop has
no limit that stops it and never ends. The existing unit test
`tests::copy_text_empty_and_short_zeroed_buffers` (for example `"é"` into a
two-byte buffer) reaches this loop, so cargo-mutants reports the mutant as
TIMEOUT, which counts as detected. In the real code the loop decreases
`len` and reaches a character boundary after at most three steps, because a
UTF-8 character is at most four bytes and index 0 is always a boundary.
Production code is unchanged and no defect in the real code was found.

## Validation

The two new tests pass in 0.00 seconds. `tools/gate.sh` ended with
`GATE GREEN`. The cargo-mutants command was not run in this row; instead
both `|` to `^` changes were made by hand at the same time, all
`ricemath-qmc-capi` tests passed with them, as the equivalence proof
predicts, and the source was restored to the base version.
