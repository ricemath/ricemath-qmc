Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/owen.rs:70`, `owen_scramble_u64`, key construction | `prefix \| (1_u64 << j)` to `prefix ^ (1_u64 << j)` | For `j = 0`, `prefix` is zero; for `1 <= j <= 63`, `prefix = x >> (64 - j)` is less than `2^j`, so its bit `j` is clear and OR and XOR with `1_u64 << j` produce identical keys for every input and seed. |

No regression test can distinguish this mutant: identical keys yield identical flip bits,
outputs, and sequence conversions for every valid input. Production code is unchanged.
