Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, `fraction_value`, numerator | `\|` to `^` | Converting `num_lo: u64` to `u128` sets only bits 0–63, while converting `num_hi: u64` and shifting left by 64 sets only bits 64–127, so OR and XOR agree for every input. |
| `capi/src/lib.rs:202`, `fraction_value`, denominator | `\|` to `^` | Converting `den_lo: u64` to `u128` sets only bits 0–63, while converting `den_hi: u64` and shifting left by 64 sets only bits 64–127, so OR and XOR agree for every input. |

No test can distinguish either equivalent mutation through the helper or a C
export. The new test
`capi/tests/mutants_6_fraction_value.rs::exported_fraction_reconstructs_core_at_every_base_width`
checks C output reconstruction against the core at base-width boundaries,
including zero and maximum indices; it does not claim to kill these mutations.

## Timeout audit

At `capi/src/lib.rs:125`, `copy_text`, changing `len -= 1` to `len /= 1`
leaves `len` unchanged. If truncation splits a UTF-8 character, the loop
condition remains true forever; there is no independent iteration limit.
The existing unit test `tests::copy_text_empty_and_short_zeroed_buffers`
reaches this case with `"é"` and a two-byte zeroed output buffer.
The real decrement reaches a character boundary in at most three iterations
because UTF-8 characters have at most four bytes. Production code is unchanged.

## Validation

The first full cargo-mutants 27.1.0 pass tested 74 mutations: 19 caught,
54 unviable, one timeout, and no MISSED results (exit status 3).
Unviable results establish no coverage; equivalence of the two listed joins
rests on the disjoint-bit proofs above.
The focused integration test passed in 0.00 seconds, as did formatting and
focused Clippy with warnings denied.

The required second full pass tested 74 mutations: 2 missed, 61 caught,
10 unviable, and one timeout (exit status 3). Its MISSED entries were exactly
the numerator and denominator XOR mutations in the table; the timeout was
`copy_text` changing `-=` to `/=` (608 seconds). No additional MISSED entries
were reported. Unviable results are not counted as killed.

The complete project gate passed with exit status 0 and final line
`GATE GREEN`, including the workspace tests, no-std checks and C, Go,
WebAssembly and Perl validation.
