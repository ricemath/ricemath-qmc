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

## Validation method

The 28 existing tests in the ordinary, interlaced, reusable-table, Owen and LMS
Sobol integration suites passed in the default test profile.
The full-package optimized mutation baseline also passed.

Mutation workers are limited to two by the repository CPU rule.
To avoid repeating unrelated expensive discrepancy and CBC tests for each
mutation, the source-wide sweep uses optimized tests and the five Sobol suites:

```sh
CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_OPT_LEVEL=2 nice -n 10 \
  cargo mutants -p ricemath-qmc -f src/sobol.rs --no-shuffle -j 2 \
  -o target/mutants-sobol-focused -- --test sobol --test interlaced_sobol \
  --test sobol_table --test owen_sobol --test lms_sobol
```

The full project gate uses `CARGO_PROFILE_TEST_OPT_LEVEL=2 nice -n 10 tools/gate.sh`
with every gate step and its original test selection retained.

Completed focused sweep: 89 mutants tested; 85 caught, 1 missed (the equivalent
mutation in the table), and 3 timeouts (the audited updates above).
The mutation tool returned status 3 for those findings.

The optimized gate passed all prerequisite, fixture, specification, documentation,
formatting and lint checks, the complete std workspace tests (including C fixture
replay and doctests), and validation-report comparison. At the last check it
had completed the no_std build and started its tests; the remaining gate steps
and final `GATE GREEN` result could not be verified before the session deadline.
