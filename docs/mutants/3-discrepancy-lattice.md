Previously uncaught: 20; killed by this row: 7; equivalent: 13.

The locations below refer to the production source (unchanged by this row).
The regression suite is `tests/mutants_3_discrepancy_lattice.rs`.

| Location | Mutation | Checkable reason for equivalence |
|---|---|---|
| `discrepancy.rs:495`, `star_discrepancy_1d` | `<` to `<=` | At equality the gap is zero, and either sign of zero leaves the positive final discrepancy unchanged. |
| `discrepancy.rs:496`, `star_discrepancy_1d` | `>` to `>=` | Assigning an equal absolute gap leaves the maximum unchanged. |
| `discrepancy.rs:566`, `star_discrepancy_2d` | `>` to `>=` | Assigning an equal gap leaves the positive maximum unchanged (the closed box of a point attaining both coordinate maxima has positive excess unless both maxima are one, when an open boundary box has positive excess). |
| `discrepancy.rs:589`, `sort_coordinates` | `>` to `<` | After the first branch the comparator still returns Less exactly when `a < b`, and Rust's unstable sort consumes only that predicate. |
| `discrepancy.rs:589`, `sort_coordinates` | `>` to `==` | Changing Greater to Equal or Equal to Greater does not change the Less predicate consumed by Rust's unstable sort. |
| `discrepancy.rs:589`, `sort_coordinates` | `>` to `>=` | Equality returns Greater instead of Equal, leaving the Less predicate consumed by Rust's unstable sort unchanged. |
| `discrepancy_periodic.rs:102`, `wrap_around_discrepancy_squared` | `-` to `+` | Adding or subtracting positive zero from negative `t1` produces the same value, including negative infinity on overflow. |
| `exact.rs:32`, `truncate_ratio` | `\|` to `^` | The left shift clears the low bit before a zero-or-one bit is inserted. |
| `exact.rs:35:74`, `truncate_ratio` | `\|\|` to `&&` | Dropping early termination at zero remainder merely appends zero bits until the mantissa limit, preserving the exact dyadic value; a u128 denominator cannot require the f32/f64 least-position limit before that. |
| `lattice.rs:264`, `shifted_numerator` | `\|` to `^` | The mask clears bit 52 before the implicit leading bit is inserted. |
| `owen.rs:70`, `owen_scramble_u64` | `\|` to `^` | A j-bit prefix is below `1 << j`, so the length marker and prefix have no set bit in common. |
| `permuted.rs:76`, `scrambled_radical_inverse` | `>` to `>=` | For the only changed case, base two, `1 + h % (base - 1)` is identically one. |
| `permuted.rs:81`, `scrambled_radical_inverse` | `%` to `+` | The following digit reduction modulo the base removes the added base, and `h >> 32` plus the bounded affine digit product cannot overflow u64. |

| Location | Mutation killed | Regression test |
|---|---|---|
| `discrepancy.rs:587`, `sort_coordinates` | `<` to `<=` | `star_work_preserves_two_equal_zero_bits` observes the workspace bits for two equal signed zeros. |
| `lattice.rs:267`, `shifted_numerator` | `<` to `<=` | `shifted_lattice_exact_wrap_returns_zero` checks reduction at exactly the modulus through the public API (also covered by an existing private unit test). |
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
