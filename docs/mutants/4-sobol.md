Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/sobol.rs:170`, `interlace` | `\|` to `^` in `(value << 1) \| bit` | The iterator masks each `bit` with `& 1`, while `value << 1` has its low bit clear, so the operands have no common set bit and OR equals XOR for every fold step. |

No test can distinguish this equivalent mutation from the original code.
Production code is unchanged.

## Timeout audit

`coordinate` (`src/sobol.rs:58–65`) has a `while bits != 0` loop with no
explicit iteration limit; the original update `bits &= bits - 1` clears one
set bit per step, so it terminates after at most 64 iterations.
All three reported mutations are on line 63:

| Mutation | Does a limit stop the mutated loop? |
|---|---|
| `&=` to `\|=` | No: for `n = 1`, `bits \|= bits - 1` leaves `bits` at 1 forever. |
| `-` to `+` | No: for `n = 2`, `bits &= bits + 1` leaves `bits` at 2 forever. |
| `-` to `/` | No: for `n = 1`, `bits &= bits / 1` leaves `bits` at 1 forever. |

These are failures of progress introduced by mutation, not defects in the
original loop; no production fix is made in this tests-only row.
