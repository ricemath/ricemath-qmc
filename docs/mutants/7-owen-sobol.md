Not caught before this row: 2; killed by this row: 0; equivalent: 2.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| `src/owen.rs:70`, `owen_scramble_u64`, key construction | `prefix \| (1_u64 << j)` to `prefix ^ (1_u64 << j)` | `prefix` is 0 for `j = 0` and `x >> (64 - j) < 2^j` for `1 <= j <= 63`, so bit `j` of `prefix` is always clear and OR and XOR with `1_u64 << j` give the same key. |
| `src/sobol.rs:178`, `interlace`, fold step | `(value << 1) \| bit` to `(value << 1) ^ bit` | `value << 1` always has bit 0 clear and `bit` is `(part >> (63 - b)) & 1`, which is 0 or 1, so OR and XOR give the same value at every step. |

No test can tell these mutants from the real code: the operands of the changed operator never
have a set bit in common, so every result bit is the same for every input. No test file is added,
and no line of `src/` is changed.

## Mutants with a test run over 120 seconds

All three are in the loop `while bits != 0 { ...; bits &= bits - 1; }` of `coordinate`
(`src/sobol.rs:70`). The loop has no iteration limit: it stops only when `bits` becomes 0.

| Location | Mutation | Iteration limit? |
|---|---|---|
| `src/sobol.rs:70`, `coordinate` | `bits &= bits - 1` to `bits \|= bits - 1` | No limit: for nonzero `bits` the result keeps every set bit of `bits` (and sets the bits below the lowest one), so `bits` never becomes 0 and the loop does not stop. |
| `src/sobol.rs:70`, `coordinate` | `bits &= bits - 1` to `bits &= bits + 1` | No limit: when bit 0 of `bits` is clear, `bits + 1` keeps every other bit of `bits`, so `bits & (bits + 1) == bits` and the loop does not stop for any even nonzero index. |
| `src/sobol.rs:70`, `coordinate` | `bits &= bits - 1` to `bits &= bits / 1` | No limit: `bits / 1 == bits`, so `bits` does not change and the loop does not stop for any nonzero index. |

The existing tests catch each of these mutants by the timeout of the mutation tool (every test
with a nonzero index hangs). A changed line can make this loop run with no limit; this row
changes no code and reports the location `src/sobol.rs:70` (`coordinate`) in its answer.
