Not caught before this row: 27. Killed by this row: 3. Listed as equivalent: 24.

# Mutants of discrepancy, float, lattice, permuted, discrepancy_periodic and exact

The three killed mutants are on the `shift >= 64` line of `rounded_shift` in `src/float.rs`
(`==` to `!=`, `>` to `==`, `>` to `>=`). The test
`rounded_shift_by_64_or_more_rounds_to_nearest_even` in the `#[cfg(test)]` module of
`src/float.rs` calls the function with `value = 2^63` (the tie) and `shift = 65`. No public
function reaches that line with such a value, because `narrow_f64` passes a significand below
`2^53`. `tests/mutants_6_discrepancy_float.rs` pins the star discrepancy at the boundaries
where the equivalent mutants of `src/discrepancy.rs` act.

Line numbers are those of the mutation run; find each place by its function and operator.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/discrepancy.rs:516` `star_discrepancy_1d` | `gap < T::ZERO` to `<=` | At `gap == 0` both branches give a zero, and `T::ONE / twice + 0` has the same bits for `+0` and `-0`. |
| `src/discrepancy.rs:517` `star_discrepancy_1d` | `gap > largest` to `>=` | On equality the mutant stores an equal value, so `largest` keeps its value (a `-0` is erased by the addition to `1 / twice`). |
| `src/discrepancy.rs:572` `star_discrepancy_2d` | fold `x < a` to `<=` | On equality the fold replaces `a` with an equal `x`, so the minimum is the same. |
| `src/discrepancy.rs:591` `star_discrepancy_2d` | `*x > a` to `>=` | The branch before it already takes `*x == a`, so `>=` and `>` see the same values. |
| `src/discrepancy.rs:591` `star_discrepancy_2d` | `*x < next` to `<=` | On equality `next` is set to an equal value. |
| `src/discrepancy.rs:608` `star_discrepancy_2d` | `gap > largest` to `>=` | On equality an equal value is stored, and a `-0` stored this way is later replaced, because the result is at least the star discrepancy `>= 1 / (2n)` of the x coordinates (boxes with `b` equal to 1). |
| `src/discrepancy.rs:620` `star_discrepancy_2d` | `gap > largest` to `>=` | Same reason as line 608: equal values, and the final maximum is positive. |
| `src/discrepancy.rs:624` `star_discrepancy_2d` | `*y < T::ONE` to `<=` | When the open strip holds a `y == 1`, the open-strip loop above already evaluates `a * 1 - i / n` with `i` the count of `y < 1`, which is the real gap of line 628, so the maximum does not change. |
| `src/discrepancy.rs:625` `star_discrepancy_2d` | `a * T::ONE` to `a / T::ONE` | Multiplication and division by exactly 1 both return `a` bit for bit. |
| `src/discrepancy.rs:630` `star_discrepancy_2d` | `gap > largest` to `>=` | Same reason as line 608. |
| `src/discrepancy.rs:658` `sort_coordinates` | `a > b` to `<` | `sort_unstable_by` uses only whether the comparator returns `Less`, and the first branch `a < b` alone decides that. |
| `src/discrepancy.rs:658` `sort_coordinates` | `a > b` to `==` | Same reason: only the `Less` answer of the comparator is used by the sort. |
| `src/discrepancy.rs:658` `sort_coordinates` | `a > b` to `>=` | Same reason: only the `Less` answer of the comparator is used by the sort. |
| `src/discrepancy_periodic.rs:105` `wrap_around_discrepancy_squared` | `t1 - T::ZERO` to `t1 + T::ZERO` | `t1 = -(4/3)^dim` is never zero, so adding or subtracting zero returns `t1` bit for bit. |
| `src/exact.rs:32` `truncate_ratio` | `(q << 1) \| bit` to `^` | The low bit of `q << 1` is 0, so OR and XOR with a 0-or-1 value are equal. |
| `src/float.rs:86` `integer_bits` | `exponent > fraction_bits` to `>=` | At equality the mutant calls `rounded_shift(value, 0)`, which returns `value`, the same as `value << 0`. |
| `src/float.rs:118` `narrow_f64` | `(1 << 52) \| fraction` to `^` | `fraction` is masked below `2^52`, so bit 52 is never set in it. |
| `src/float.rs:122` `narrow_f64` | `(1 << 52) \| fraction` to `^` | Same mask: `fraction < 2^52`. |
| `src/float.rs:125` `narrow_f64` | `sign \| magnitude` to `^` | `sign` is only bit 31 and every `magnitude` is at most `0x7fff_ffff`, so the bits do not overlap. |
| `src/lattice.rs:270` `shifted_numerator` | `fraction \| (1 << 52)` to `^` | The fraction is masked below `2^52`, so bit 52 is never set in it. |
| `src/lattice.rs:273` `shifted_numerator` | `exponent < 1011` to `<=` | At `exponent == 1011` both branches shift by 0 and give `significand`. |
| `src/lattice.rs:337` `cbc_generator` | `n_points / 2` to `n_points * 2` | `cbc_q(r) == cbc_q(n - r)` exactly, so a candidate `z > n/2` has the same score bits as `n - z` (and `z > n` as `z - n`), and the strict `score < minimum - tolerance` keeps the earlier one. |
| `src/permuted.rs:76` `scrambled_radical_inverse` | `base > 2` to `>=` | For `base == 2` the mutant gives `1 + h % 1 = 1`, the same as the else branch. |
| `src/permuted.rs:81` `scrambled_radical_inverse` | `(h >> 32) % base` to `(h >> 32) + base` | `c` is used only in `(a * d + c) % base`, where `c` and `c mod base` give the same digit, and the sum stays below `2^33`, so it cannot overflow. |
