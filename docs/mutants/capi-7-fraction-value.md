Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, `fraction_value`, numerator | `\|` to `^` | `num_lo: u64` widened to `u128` occupies only bits 0–63 and the widened `num_hi: u64` shifted left by 64 occupies only bits 64–127, so OR and XOR agree for every input. |
| `capi/src/lib.rs:202`, `fraction_value`, denominator | `\|` to `^` | `den_lo: u64` widened to `u128` occupies only bits 0–63 and the widened `den_hi: u64` shifted left by 64 occupies only bits 64–127, so OR and XOR agree for every input. |

Neither equivalent mutation can be killed by a test, including calls through
C exports. The new test in `capi/tests/mutants_7_fraction_value.rs`,
`exported_fraction_crosses_the_denominator_half_boundary`, compares all four
C output halves and reconstructed integers with the core immediately below
and at the denominator's 64-bit boundary for several bases, plus zero and
maximum indices; it also checks the exact success code, kind, kind name,
and clearing of a previously populated error detail.

## Timeout audit

At `capi/src/lib.rs:125`, `copy_text`, replacing `len -= 1` with `len /= 1`
leaves `len` unchanged: if truncation splits a UTF-8 character, the condition
stays true forever and there is no independent iteration limit.
The existing unit test `tests::copy_text_empty_and_short_zeroed_buffers`
reaches this case with `"é"` and a two-byte zeroed buffer.
The original decrement reaches a character boundary within three iterations
because a UTF-8 character contains at most four bytes.
Production code is unchanged; no real-code defect was identified.

## Validation

The first full cargo-mutants 27.1.0 invocation stopped before testing any
mutations: its unmodified baseline reached the doctest stage and failed with
`Disk quota exceeded` in temporary storage.

The repeated full command used temporary storage under `target/` with debug
information and incremental compilation disabled through environment variables.
Its unmodified baseline passed, and it tested 74 mutants in seven minutes:
61 caught, 10 unviable, two MISSED, and one TIMEOUT (exit status 3).
Both MISSED entries are the equivalent mutations in the table above; the
TIMEOUT is the audited `copy_text` mutation (332 seconds of test execution).
Unviable mutations are not counted as caught.

The focused test passed in 0.00 seconds. Formatting and Clippy with warnings
denied passed. The complete project gate exited 0 with final line `GATE GREEN`,
including workspace tests, no_std checks, and C, Go, WebAssembly and Perl
validation. No production source was changed.
