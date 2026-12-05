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
