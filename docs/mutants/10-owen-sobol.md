Not caught before this row: 2; killed by this row: 0; equivalent: 2.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| `src/owen.rs:70`, `owen_scramble_u64`, key construction | `prefix \| (1_u64 << j)` to `prefix ^ (1_u64 << j)` | `prefix` is 0 when `j = 0` and is `x >> (64 - j)`, which is below `2^j`, when `1 <= j <= 63`, so bit `j` of `prefix` is never set and OR and XOR with `1_u64 << j` make the same key. |
| `src/sobol.rs:178`, `interlace`, fold step | `(value << 1) \| bit` to `(value << 1) ^ bit` | Bit 0 of `value << 1` is always clear and `bit` is `(part >> (63 - b)) & 1`, which is 0 or 1, so OR and XOR make the same value at each step. |

For both mutants, the two operands of the changed operator have no set bit in common, so each
result bit is the same for every input. No test can tell these mutants from the real code. This
row adds no test file and changes no line of `src/`.

## Mutants with a test run over 120 seconds

The three mutants are in the loop `while bits != 0 { ...; bits &= bits - 1; }` of `coordinate`
(`src/sobol.rs:70`). The loop has no iteration limit: it stops only when `bits` becomes 0.

| Location | Mutation | Iteration limit? |
|---|---|---|
| `src/sobol.rs:70`, `coordinate` | `bits &= bits - 1` to `bits \|= bits - 1` | No limit: for a nonzero `bits` the result keeps each set bit of `bits`, so `bits` never becomes 0 and the loop does not stop. |
| `src/sobol.rs:70`, `coordinate` | `bits &= bits - 1` to `bits &= bits + 1` | No limit: when bit 0 of `bits` is clear, `bits + 1` keeps each other bit of `bits`, so `bits & (bits + 1) == bits` and the loop does not stop for an even nonzero index. |
| `src/sobol.rs:70`, `coordinate` | `bits &= bits - 1` to `bits &= bits / 1` | No limit: `bits / 1 == bits`, so `bits` does not change and the loop does not stop for a nonzero index. |

The existing tests catch each of these mutants by the timeout of the mutation tool: each test
with a nonzero index does not stop. A changed line can make this loop run with no limit. This row
changes no code and gives the location `src/sobol.rs:70` (`coordinate`) in its answer.
