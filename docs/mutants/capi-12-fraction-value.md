Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| capi/src/lib.rs line 201, `fraction_value` | `\|` to `^` (numerator) | `u128::from(num_lo)` is below 2^64 and `u128::from(num_hi) << 64` has its low 64 bits zero, so the operands share no set bit and OR equals XOR. |
| capi/src/lib.rs line 202, `fraction_value` | `\|` to `^` (denominator) | `u128::from(den_lo)` is below 2^64 and `u128::from(den_hi) << 64` has its low 64 bits zero, so the operands share no set bit and OR equals XOR. |

## TIMEOUT

| Location | Mutation | Loop limit |
|---|---|---|
| capi/src/lib.rs line 125, `copy_text` | `-=` to `/=` | Real code: the `while` loop in `copy_text` steps `len` down by 1 and stops at a char boundary, at the latest at 0 (index 0 is always a boundary). Mutant: `len /= 1` leaves `len` unchanged, so for text cut inside a multi-byte character the loop has no limit and runs forever. The test run stops it by timeout. |

The real code is correct. The code is not changed in this row. A test cannot catch the mutant in finite time, so the timeout is the detection.
