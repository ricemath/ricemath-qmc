Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, column 30, `fraction_value` numerator | `\|` to `^` | Widening `num_lo: u64` occupies only bits 0–63 and shifting the widened `num_hi: u64` by 64 occupies only bits 64–127, so the operands have no common set bit and OR equals XOR for every input. |
| `capi/src/lib.rs:202`, column 30, `fraction_value` denominator | `\|` to `^` | Widening `den_lo: u64` occupies only bits 0–63 and shifting the widened `den_hi: u64` by 64 occupies only bits 64–127, so the operands have no common set bit and OR equals XOR for every input. |

Neither mutation can be distinguished by a test. The new tests in
`capi/tests/mutants_13_fraction_value.rs` check exported exact fractions
against the core around radix powers, including zero and the largest index,
and verify exact statuses, kind names, cleared details and preserved outputs.
These boundary checks support the audit; they do not kill equivalent mutants.

## Timeout audit

At `capi/src/lib.rs:125`, column 13, `copy_text`, replacing `len -= 1`
with `len /= 1` leaves `len` unchanged. When truncation splits a UTF-8
character, the condition stays true and there is no independent loop limit.
The real loop decreases `len` to a character boundary in at most three
iterations. The existing unit test
`tests::copy_text_empty_and_short_zeroed_buffers` exercises the split with
`"é"` and a two-byte buffer. No production change is needed or made.

## Validation

Validation is in progress; results will be recorded after the runs finish.
