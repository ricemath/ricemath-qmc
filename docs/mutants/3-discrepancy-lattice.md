Previously uncaught: 20; killed by this row: 7; equivalent: 13.

The locations below refer to the production source (unchanged by this row).
The regression suite is `tests/mutants_3_discrepancy_lattice.rs`, plus a private unit test in `src/exact.rs`.

| Location | Mutation | Checkable reason for equivalence |
|---|---|---|
| `discrepancy.rs:495`, `star_discrepancy_1d` | `<` to `<=` | At equality the gap is zero, and either sign of zero leaves the positive final discrepancy unchanged. |
| `discrepancy.rs:496`, `star_discrepancy_1d` | `>` to `>=` | Assigning an equal absolute gap leaves the maximum unchanged. |
| `discrepancy.rs:566`, `star_discrepancy_2d` | `>` to `>=` | Equal nonzero gaps have the same bits, and the final (1, 1) box supplies positive-zero or positive gaps that normalize any zero-sign tie. |
| `discrepancy.rs:589`, `sort_coordinates` | `>` to `<` | After the first branch the comparator still returns Less exactly when `a < b`, and Rust's unstable sort consumes only that predicate. |
| `discrepancy.rs:589`, `sort_coordinates` | `>` to `==` | Changing Greater to Equal or Equal to Greater does not change the Less predicate consumed by Rust's unstable sort. |
| `discrepancy.rs:589`, `sort_coordinates` | `>` to `>=` | Equality returns Greater instead of Equal, leaving the Less predicate consumed by Rust's unstable sort unchanged. |
| `discrepancy_periodic.rs:102`, `wrap_around_discrepancy_squared` | `-` to `+` | Adding or subtracting positive zero from negative `t1` produces the same value, including negative infinity on overflow. |
| `exact.rs:32`, `truncate_ratio` | `\|` to `^` | The left shift clears the low bit before a zero-or-one bit is inserted. |
| `lattice.rs:264`, `shifted_numerator` | `\|` to `^` | The mask clears bit 52 before the implicit leading bit is inserted. |
| `lattice.rs:267`, `shifted_numerator` | `<` to `<=` | At exponent 1011 the two branches shift the significand right or left by zero, giving the same integer. |
| `owen.rs:70`, `owen_scramble_u64` | `\|` to `^` | A j-bit prefix is below `1 << j`, so the length marker and prefix have no set bit in common. |
| `permuted.rs:76`, `scrambled_radical_inverse` | `>` to `>=` | For the only changed case, base two, `1 + h % (base - 1)` is identically one. |
| `permuted.rs:81`, `scrambled_radical_inverse` | `%` to `+` | The following digit reduction modulo the base removes the added base, and `h >> 32` plus the bounded affine digit product cannot overflow u64. |

| Location | Mutation killed | Regression test |
|---|---|---|
| `discrepancy.rs:587`, `sort_coordinates` | `<` to `<=` | `star_work_preserves_two_equal_zero_bits` observes the workspace bits for two equal signed zeros. |
| `exact.rs:35:74`, `truncate_ratio` | `\|\|` to `&&` | Unit test `exact::tests::subnormal_ratio_truncates_at_the_least_position` checks the exact integer floor of 2^46/(3*2^23 - 1) in f32 subnormal units. |
| `lattice.rs:335`, `cbc_generator` | `<` to `<=` | `cbc_keeps_earlier_candidate_at_tolerance_boundary` checks retention of the earlier component at exactly the tolerance. |
| `lattice.rs:435`, `lattice_criterion` | `>` to `==` | `lattice_criterion_dimension_limit` accepts exactly MAX_DIMENSION and rejects MAX_DIMENSION + 1 before a length error. |
| `lattice.rs:435`, `lattice_criterion` | `>` to `>=` | `lattice_criterion_dimension_limit` accepts exactly MAX_DIMENSION. |
| `lattice.rs:458:51`, `lattice_criterion` | `%` to `+` | `lattice_criterion_reduces_generator_modulo_point_count` exercises u64::MAX, where adding the modulus overflows although reduction is valid. |
| `permuted.rs:295`, `permuted_radical_inverse` | `<` to `<=` | `permuted_base_two_can_represent_zero_exactly` observes a spurious 65th digit at an exact zero. |

The sorting equivalences describe the current Rust sorting implementation's observable
Less predicate, not a claim that the mutated comparators are total orders. The signed-zero
workspace check records existing behavior for two elements, without assuming stability
for arbitrary equal-key sorts.

Timeout review:

| Location | Mutation | Iteration limit |
|---|---|---|
| `discrepancy.rs:199`, `symmetric_discrepancy_squared` | `-` to `/` | All iterations traverse finite input slices or `0..dim`; division may produce nonfinite values but cannot extend an iteration or create an unbounded loop. |
| `lattice.rs:329`, `cbc_generator` | `/` to `*` | The candidate range changes from `1..=n_points / 2` to `1..=n_points * 2`; validation bounds n_points by 2^20, so the range is finite, although quadratic scoring can become expensive. |

No production defect or newly unbounded loop was identified. Production source was not changed.

Validation: cargo-mutants 27.1.0 tested the twenty listed mutations together with
`--lib --test mutants_3_discrepancy_lattice`: seven were caught and thirteen were
missed, exactly the thirteen equivalence rows above. The focused original-code
suite and Clippy pass. The unrestricted campaign includes 769 mutations; its
first unoptimized baseline took 455 seconds before testing individual mutations.
The unrestricted before/after campaigns were started and interrupted for the
session time limit; the optimized after baseline alone took 246 seconds to build
and 114 seconds to test. Their complete 769-case results remain unverified.
The final two-seed permutation test was separately rerun against its mutation
and still caught it; its original-code suite takes less than one second in
both default and no-default-features modes.

The complete gate was run against an unchanged copy under `target/` to bypass a
held build lock, with optimized test builds. Lint, full Rust workspace tests,
validation-report equality, full no_std tests, documentation, microcontroller
builds and C library checks passed. The hard session limit required stopping
during Go staticcheck/golangci-lint, after Go build/vet and formatting passed; the remaining gate stages and its final GATE GREEN
are unverified. No gate failure was reported before interruption.
