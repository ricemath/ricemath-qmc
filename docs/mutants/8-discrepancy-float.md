Not caught before this row: 23. Killed by this row: 1. Listed as equivalent: 22.

# Mutants of discrepancy, float, lattice, discrepancy_periodic, exact and owen

The killed mutant is `exponent < 959` to `<=` in `shifted_numerator` (`src/lattice.rs`). A
shift of exactly `2^-64` has the biased exponent 959, and `floor(2^-64 * 2^64) = 1`, so point 0
of a shifted rule is `2^-64`; the mutant drops the shift and gives 0. The tests are in
`tests/mutants_8_discrepancy_float.rs`.

## Equivalent mutants

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| `src/discrepancy.rs:516` `star_discrepancy_1d` | `gap < T::ZERO` to `<=` | At `gap == +0` (a difference of equal values is `+0`, never `-0`), `0 - gap` is also `+0`, so the absolute value is the same. |
| `src/discrepancy.rs:517` `star_discrepancy_1d` | `gap > largest` to `>=` | On equality the mutant stores the same value; `largest` starts at `+0` and `gap` is never `-0`, so the bits do not change. |
| `src/discrepancy.rs:572` `star_discrepancy_2d` | `x < a` to `<=` in the minimum fold | On a tie the fold keeps an equal value; a `-0`/`+0` tie only changes the sign of `a`, and `*x == a` and every gap `i/n - a*b` compare equal for both signs. |
| `src/discrepancy.rs:591` `star_discrepancy_2d` | `*x > a` to `>=` | `*x == a` is taken by the `if` branch above, so the `else if` only sees `*x != a`. |
| `src/discrepancy.rs:591` `star_discrepancy_2d` | `*x < next` to `<=` | On `*x == next` the mutant stores the same value in `next`. |
| `src/discrepancy.rs:608` `star_discrepancy_2d` | `gap > largest` to `>=` (closed strip) | On equality the mutant stores the same value, and the result is at least `1/(2n) > 0`, so no `-0`/`+0` swap reaches the result. |
| `src/discrepancy.rs:620` `star_discrepancy_2d` | `gap > largest` to `>=` (open strip) | Same as line 608: an equal value is stored and the result is positive. |
| `src/discrepancy.rs:624` `star_discrepancy_2d` | `*y < T::ONE` to `<=` | When a `y == 1` is in the open strip, the open-strip loop already scores `b = 1` at the index of its first copy (the real `open`), and the mutant only gives a larger count, so a smaller gap that does not change the maximum. |
| `src/discrepancy.rs:625` `star_discrepancy_2d` | `a * T::ONE` to `a / T::ONE` | Multiplication and division by 1 are both exact in IEEE arithmetic and give `a`. |
| `src/discrepancy.rs:630` `star_discrepancy_2d` | `gap > largest` to `>=` (b = 1) | Same as line 608: an equal value is stored and the result is positive. |
| `src/discrepancy.rs:658` `sort_coordinates` | `a > b` to `<` | `sort_unstable_by` uses only `compare(a, b) == Less`, which the first branch `a < b` decides; the `Greater`/`Equal` branch result is never read. |
| `src/discrepancy.rs:658` `sort_coordinates` | `a > b` to `==` | Same: only the `Less` answer of the first branch is used by `sort_unstable_by`. |
| `src/discrepancy.rs:658` `sort_coordinates` | `a > b` to `>=` | Same: only the `Less` answer of the first branch is used by `sort_unstable_by`. |
| `src/discrepancy_periodic.rs:105` `wrap_around_discrepancy_squared` | `t1 - T::ZERO` to `t1 + T::ZERO` | `t1 = -(4/3)^dim` is a nonzero finite value, and adding or subtracting `+0` returns it unchanged. |
| `src/exact.rs:32` `truncate_ratio` | `(q << 1) \| u64::from(one)` to `^` | Bit 0 of `q << 1` is always 0, so OR and XOR with a 0/1 value are equal. |
| `src/float.rs:86` `integer_bits` | `exponent > fraction_bits` to `>=` | At `exponent == fraction_bits` the mutant calls `rounded_shift(value, 0)`, which returns `value` at once, the same as `value << 0`. |
| `src/float.rs:118` `narrow_f64` | `(1 << 52) \| fraction` to `^` | `fraction` is masked below `2^52`, so bit 52 is never set in it. |
| `src/float.rs:122` `narrow_f64` | `(1 << 52) \| fraction` to `^` | Same mask: `fraction < 2^52`. |
| `src/float.rs:125` `narrow_f64` | `sign \| magnitude` to `^` | `sign` is only bit 31 and every `magnitude` is at most `0x7fff_ffff`, so the bits do not overlap. |
| `src/lattice.rs:270` `shifted_numerator` | `fraction \| (1 << 52)` to `^` | The fraction is masked below `2^52`, so bit 52 is never set in it. |
| `src/lattice.rs:337` `cbc_generator` | `n_points / 2` to `n_points * 2` | `cbc_score` uses `k * z % n` and `q(r) = q(n - r)` exactly in integers, so each extra candidate `z > n/2` has a score bit-equal to a smaller candidate and never passes the strict `score < minimum - tolerance`. |
| `src/owen.rs:70` `owen_scramble_u64` | `prefix \| (1 << j)` to `^` | `prefix = x >> (64 - j)` has only bits `0..j`, so bit `j` is never set in it. |
