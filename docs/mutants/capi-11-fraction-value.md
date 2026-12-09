Previously not caught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, `fraction_value`, numerator | `\|` to `^` | `u128::from(f.num_lo)` can set only bits 0–63 and `u128::from(f.num_hi) << 64` only bits 64–127, so OR equals XOR for every input. |
| `capi/src/lib.rs:202`, `fraction_value`, denominator | `\|` to `^` | `u128::from(f.den_lo)` can set only bits 0–63 and `u128::from(f.den_hi) << 64` only bits 64–127, so OR equals XOR for every input. |

No test can tell either mutant from the real code, so this row adds no test.
The join at the 64-bit boundary is already checked in
`capi/tests/mutants_10_fraction_value.rs`.

## Timeout

`capi/src/lib.rs:125`, `copy_text`, `len -= 1` to `len /= 1`: no limit stops
the changed loop. Division by one leaves `len` unchanged, so
`while !text.is_char_boundary(len)` never ends when `len` is inside a
multi-byte character. The test
`tests::copy_text_empty_and_short_zeroed_buffers` reaches that case. In the
real code `len` decreases to a character boundary, and index 0 is always one.

## Validation

The cargo-mutants command was not run: the permission mode of the session
refused it. Both `|` to `^` changes were instead made by hand at the same time,
all `ricemath-qmc-capi` tests passed with them, and the source was restored.
The timeout entry comes from reading the code; that mutant was not run.
