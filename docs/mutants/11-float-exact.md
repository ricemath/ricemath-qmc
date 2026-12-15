Mutants not caught before this row: 5; killed by this row: 0; listed as equivalent: 5.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/exact.rs line 32 (truncate_ratio), col 26 | `\|` to `^` | `q << 1` has bit 0 clear and `u64::from(one)` is only bit 0, so OR and XOR give the same value. |
| src/float.rs line 86 (integer_bits), col 35 | `>` to `>=` | At `exponent == fraction_bits` the shift is 0 and `rounded_shift` returns its input for shift 0, which equals `value << 0`. |
| src/float.rs line 118 (narrow_f64), col 64 | `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 set by `1 << 52` is never set in `fraction`, and OR equals XOR. |
| src/float.rs line 122 (narrow_f64), col 37 | `\|` to `^` | Same fact: `fraction` has no bit 52, so `(1 << 52) \| fraction` equals `(1 << 52) ^ fraction`. |
| src/float.rs line 125 (narrow_f64), col 39 | `\|` to `^` | `sign` is only bit 31 and `magnitude` is below 2^31 (at most 0x7f80_0000 plus a rounding carry that stays below bit 31), so the bits never overlap. |
