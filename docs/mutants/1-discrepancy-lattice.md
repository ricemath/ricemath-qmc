23 mutants not caught before this row; 7 killed by this row; 15 listed as equivalent; 1 not killed and not shown equivalent (last paragraph).

Killed (tests in `tests/mutants_1_discrepancy_lattice.rs` and in the test module of `src/lattice.rs`): `halton_points` `>` to `>=`; `star_discrepancy_2d` the three mutants of the open count test, and `/` to `*` of the open count; `shifted_numerator` `<` to `<=` at the wrap; `scrambled_radical_inverse` `<` to `<=` of the digit loop.

Equivalent mutants (location by function and operator; line numbers are those of the task list):

| Location | Mutation | Reason |
|---|---|---|
| `star_discrepancy_1d` (line 297) | `<` to `<=` in `gap < 0` | A gap of 0 gives `0 - 0`, which is 0 again, so the value is the same. |
| `star_discrepancy_1d` (line 298) | `>` to `>=` in `gap > largest` | When the two are equal the assignment stores the same value. |
| `star_discrepancy_2d` (line 368) | `>` to `>=` in `gap > largest` | When the two are equal the assignment stores the same value. |
| `sort_coordinates` (line 389) | `<` to `<=` | `sort_unstable_by` only asks whether the order is `Less`; equal values may be swapped and look the same. |
| `sort_coordinates` (line 391) | `>` to `<`, `==`, `>=` | The sort reads only the `Less` result, and the `Greater` and `Equal` arms are never used. |
| `wrap_around_discrepancy_squared` (line 102) | `-` to `+` in `t1 - 0` | `t1` is `-(4/3)^dim`, not zero, so `t1 - 0` and `t1 + 0` are the same bits. |
| `truncate_ratio` (line 32) | `\|` to `^` | `q << 1` has bit 0 clear, so OR and XOR with the digit are the same. |
| `truncate_ratio` (line 35) | `\|\|` to `&&` (rem == 0) | After the remainder is 0 only 0 digits follow, so `q * 2^-position` has the same value; the loop stops at `MANTISSA_DIGITS` or `LEAST_POSITION`. |
| `shifted_numerator` (line 264) | `\|` to `^` | The mask `(1 << 52) - 1` clears bit 52, so OR and XOR with `1 << 52` are the same. |
| `shifted_numerator` (line 267) | `<` to `<=` for exponent 1011 | The shift is `>> 0` or `<< 0`, which are the same. |
| `cbc_generator` (line 329) | `/` to `*` in `n_points / 2` | The score of `n - z` equals that of `z` within the tolerance, and ties keep the first (smaller) `z`, so the extra candidates never win. |
| `permuted` (line 77) | `>` to `>=` in `base > 2` | For base 2, `1 + h % (2 - 1)` is 1, the same as the constant 1. |
| `permuted` (line 82) | `%` to `+` in `c` | `c` is only used modulo `base`, and `(h >> 32) + base` has the same residue; no overflow in `u64`. |

Not shown by a test (no input found): `cbc_generator` (line 335) `<` to `<=` in `score < minimum - tolerance`. It differs only when a score equals `minimum - 32 * EPSILON * scale` exactly. The first score is compared with infinity, and no test built an exact tie.
