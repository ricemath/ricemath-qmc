Not caught before this row: 24. Killed by this row: 0. Listed as equivalent: 24.

# Row 9 mutants: discrepancy, float, lattice, permuted, periodic discrepancy, exact

Each mutant below gives the same result as the real code for every valid input. The tests in
`tests/mutants_9_discrepancy_float.rs` pin the boundary values that each reason relies on
(ties, values exactly at a limit, signed zero, the unit boundary).

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| `src/discrepancy.rs:516` `star_discrepancy_1d` | `<` to `<=` | When `gap` is exactly 0 the mutant computes `0 - 0`, which is `+0`, the same value as `gap`. |
| `src/discrepancy.rs:517` `star_discrepancy_1d` | `>` to `>=` | When `gap == largest` the mutant stores an equal nonnegative value, so `largest` does not change. |
| `src/discrepancy.rs:572` `star_discrepancy_2d` | `<` to `<=` | The fold picks a minimum; on a tie it stores an equal value, and `-0.0` and `0.0` compare equal in the later `*x == a` test and give equal gaps. |
| `src/discrepancy.rs:591` `star_discrepancy_2d` | `>` to `>=` | The `*x == a` case is taken by the first branch, so `*x >= a` in the `else` branch is the same as `*x > a`. |
| `src/discrepancy.rs:591` `star_discrepancy_2d` | `<` to `<=` | When `*x == next` the mutant stores an equal value in `next`. |
| `src/discrepancy.rs:608` `star_discrepancy_2d` | `>` to `>=` | When `gap == largest` the mutant stores an equal value; `largest` starts at `+0` and only grows. |
| `src/discrepancy.rs:620` `star_discrepancy_2d` | `>` to `>=` | When `gap == largest` the mutant stores an equal value. |
| `src/discrepancy.rs:624` `star_discrepancy_2d` | `<` to `<=` | A `y == 1` in the open strip is already a strip value `b = 1`, and the open-strip loop computes `a - i/n` with `i` the count of `y < 1`, which is the value the real code gives. |
| `src/discrepancy.rs:625` `star_discrepancy_2d` | `*` to `/` | `a * 1` and `a / 1` are both exactly `a` in IEEE arithmetic. |
| `src/discrepancy.rs:630` `star_discrepancy_2d` | `>` to `>=` | When `gap == largest` the mutant stores an equal value. |
| `src/discrepancy.rs:658` `sort_coordinates` | `>` to `<` | `sort_unstable_by` uses only `compare(a, b) == Less`, which the first branch (`a < b`) decides alone, so the `Greater`/`Equal` choice is never read. |
| `src/discrepancy.rs:658` `sort_coordinates` | `>` to `==` | Same reason: the sort reads only whether the answer is `Less`. |
| `src/discrepancy.rs:658` `sort_coordinates` | `>` to `>=` | Same reason: the sort reads only whether the answer is `Less`. |
| `src/discrepancy_periodic.rs:105` `wrap_around_discrepancy_squared` | `-` to `+` | `t1 - 0` and `t1 + 0` are both exactly `t1`, because `t1 = -(4/3)^dim` is never zero. |
| `src/exact.rs:32` `truncate_ratio` | `\|` to `^` | The low bit of `q << 1` is always 0, so OR and XOR with a 0/1 value are the same. |
| `src/float.rs:86` `integer_bits` | `>` to `>=` | When `exponent == fraction_bits`, `rounded_shift(value, 0)` returns `value` and `value << 0` is `value`. |
| `src/float.rs:118` `narrow_f64` | `\|` to `^` | `fraction < 2^52`, so bit 52 is clear and OR equals XOR. |
| `src/float.rs:122` `narrow_f64` | `\|` to `^` | `fraction < 2^52`, so bit 52 is clear and OR equals XOR. |
| `src/float.rs:125` `narrow_f64` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff` (the largest is `0x7fc0_0000 \| (fraction >> 29)` or `0x7f80_0000`), so the bits do not overlap. |
| `src/lattice.rs:270` `shifted_numerator` | `\|` to `^` | The fraction field is below `2^52`, so bit 52 is clear and OR equals XOR. |
| `src/lattice.rs:273` `shifted_numerator` | `<` to `<=` | When `exponent == 1011` the shift amount is 0 in both branches, so `significand >> 0` equals `significand << 0`. |
| `src/lattice.rs:337` `cbc_generator` | `/` to `*` | Every extra candidate `z` in `n/2 < z <= 2n` either is not coprime with `n` or has `z mod n` or `n - (z mod n)` in `1..=n/2`, and `cbc_q(r) == cbc_q(n - r)` exactly, so its score is bit-equal to an earlier one and the strict `score < minimum - tolerance` never replaces `best`. |
| `src/permuted.rs:76` `scrambled_radical_inverse` | `>` to `>=` | For `base == 2` the mutant computes `1 + h % 1`, which is 1, the same as the `else` branch. |
| `src/permuted.rs:81` `scrambled_radical_inverse` | `%` to `+` | `c` is used only in `(a * d + c) % base`, and `c + base` is congruent to `c` mod `base`; the sum stays below `2^34`, so no overflow. |

No mutant showed a fault in the real code.
