Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/owen.rs:70`, `owen_scramble_u64`, key construction | `prefix \| (1_u64 << j)` to `prefix ^ (1_u64 << j)` | For `j = 0`, `prefix` is zero; for `1 <= j <= 63`, `prefix = x >> (64 - j)` is less than `2^j`, so its bit `j` is clear and OR and XOR with `1_u64 << j` produce identical keys for every input and seed. |

No regression test can distinguish this mutant: identical keys yield identical flip bits,
outputs, and sequence conversions for every valid input. Production code is unchanged.

The proof covers both boundary depths: at `j = 0` the prefix is zero,
and at `j = 63` even the largest input has prefix `2^63 - 1`.
The seed cannot affect the equivalence because both operators supply the same key
before either hash is evaluated. No additional regression test is applicable.

Validation with cargo-mutants 27.1.0 tested all 18 mutations against
`tests/owen.rs`, `tests/owen_sobol.rs`, and `tests/doc_examples.rs`:
16 caught, 1 unviable, and only the equivalent mutation above missed; no timeouts.
The full-suite mutation run passed its unmutated baseline but was stopped because
each baseline took 247 seconds; mutation validation used the focused tests instead.
Both runs used two jobs to respect the repository CPU limit.
