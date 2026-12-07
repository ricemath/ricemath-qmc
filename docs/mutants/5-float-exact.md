Previously uncaught: 12; killed by this row: 4; equivalent: 8.

# Mutants of `src/float.rs` and `src/exact.rs`

The tests in `tests/mutants_5_float_exact.rs` kill these mutants:

| Location | Mutation | Test that kills it |
| --- | --- | --- |
| `src/float.rs` `rounded_shift`, `shift == 64 && value > (1_u64 << 63)` | `&&` to `\|\|` | `values_far_below_half_the_least_f32_subnormal_narrow_to_signed_zero` (2^-161 narrows to 1 instead of 0) |
| `src/float.rs` `rounded_shift`, same line | `>` to `<` | `values_far_below_half_the_least_f32_subnormal_narrow_to_signed_zero` |
| `src/float.rs` `rounded_shift`, same line | `<<` to `>>` | `values_far_below_half_the_least_f32_subnormal_narrow_to_signed_zero` |
| `src/float.rs` `narrow_f64`, `0x7fc0_0000 \| (fraction >> 29)` | `>>` to `<<` | `nan_inputs_with_low_payload_bits_narrow_to_nan` (a NaN with fraction 8 narrows to 0.0) |

## Equivalent mutants

| Location | Mutation | Why no test can tell it from the real code |
| --- | --- | --- |
| `src/exact.rs` `truncate_ratio`, `(q << 1) \| u64::from(one)` | `\|` to `^` | The low bit of `q << 1` is always 0, so OR and XOR with a 0-or-1 value give the same result. |
| `src/float.rs` `rounded_shift`, `shift == 64 && value > (1_u64 << 63)` | `==` to `!=` | The only caller that reaches `shift >= 64` is the subnormal branch of `narrow_f64`, which passes `value < 2^53`, so `value > 2^63` is false and the result is 0 for both operators. |
| `src/float.rs` `rounded_shift`, same line | `>` to `==` | The value is below `2^53` at this line (see above), so `value == 2^63` is false like `value > 2^63`. |
| `src/float.rs` `rounded_shift`, same line | `>` to `>=` | The value is below `2^53` at this line (see above), so `value >= 2^63` is false like `value > 2^63`. |
| `src/float.rs` `integer_bits`, `if exponent > fraction_bits` | `>` to `>=` | When `exponent == fraction_bits` the new branch calls `rounded_shift(value, 0)`, which returns `value`, the same as `value << 0` in the old branch. |
| `src/float.rs` `narrow_f64`, normal branch, `(1_u64 << 52) \| fraction` | `\|` to `^` | `fraction` is masked to bits 0..52, so it never has bit 52 set, and OR equals XOR. |
| `src/float.rs` `narrow_f64`, subnormal branch, `(1_u64 << 52) \| fraction` | `\|` to `^` | `fraction` is masked to bits 0..52, so it never has bit 52 set, and OR equals XOR. |
| `src/float.rs` `narrow_f64`, `sign \| magnitude` | `\|` to `^` | `sign` has only bit 31, and `magnitude` is at most `0x7fff_ffff` in every branch (infinity `0x7f80_0000`, NaN `0x7fc0_0000` OR a value below `2^23`, finite at most `0x7f80_0000`), so the two never share a bit. |

## Real code faults

The 12 mutants show no fault in the real code.

## Method

The mutants were checked by hand: each killable mutation was put into the source, the tests were run and
failed, and the change was undone. The cargo-mutants run was not done in this row because it needs approval
that this session did not have.
