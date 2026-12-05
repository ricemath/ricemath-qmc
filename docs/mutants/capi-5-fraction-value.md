Previously not caught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, column 30, `fraction_value` numerator | `\|` to `^` | The widened `num_lo: u64` occupies only bits 0–63 and `u128::from(num_hi) << 64` occupies only bits 64–127, so the operands have no common set bit and OR equals XOR for every input. |
| `capi/src/lib.rs:202`, column 30, `fraction_value` denominator | `\|` to `^` | The widened `den_lo: u64` occupies only bits 0–63 and `u128::from(den_hi) << 64` occupies only bits 64–127, so the operands have no common set bit and OR equals XOR for every input. |

No test can kill these equivalent mutants. The new integration tests compare
exported exact fractions against the core at every index-bit boundary, check
four-byte UTF-8 truncation and terminators in error details, and check every
exported error kind and name with argument bits present.

The TIMEOUT mutation at `capi/src/lib.rs:125`, column 13, `copy_text`, changes
`len -= 1` to `len /= 1`. The original loop decreases a nonnegative byte index
until it reaches a UTF-8 boundary, with zero always a boundary. The mutant
leaves the index unchanged and has no loop limit: for example, eight four-byte
characters truncated to the 31-byte field capacity start inside a character
and loop forever. The new `detail_truncates_four_byte_characters_and_preserves_final_nul`
test exercises this path via `fault_of(...).detail()`. Production code is unchanged;
there is no defect in the original loop.

Validation with cargo-mutants 27.1.0 selected the three listed mutations using
`--re 'replace [|] with \^ in fraction_value|replace -= with /= in copy_text'`
and ran `--test mutants_5_fraction_value` with a ten-second test timeout.
The baseline passed; both XOR mutations were MISSED and the division mutation
was TIMEOUT, as predicted. All three new tests pass in 0.00 seconds on the
unmutated code, and focused clippy and formatting checks pass.

The first requested full 74-mutant command passed its unmutated baseline
(8 seconds build, 146 seconds tests) and selected an automatic 731-second
per-mutant timeout. It was interrupted at a 240-second command bound before
reporting any mutant outcome; this does not establish full-file coverage.

The requested full command was run again with `CARGO_PROFILE_TEST_OPT_LEVEL=3`
and `CARGO_BUILD_JOBS=2`; its baseline passed (70 seconds build, 40 seconds
tests), and its automatic test timeout was 201 seconds. The command reached
a 600-second wall-clock bound before completing all 74 mutations.
Its completed outcomes were 31 caught, 4 unviable,
1 timeout and 0 missed; the timeout was the listed `copy_text` division.
These bounded full runs do not establish full-file mutation coverage.

A final optimized full run also passed its baseline (79 seconds build,
40 seconds tests). It was stopped to reserve CPU and session time for the
required gate after 17 completed outcomes (14 caught, three unviable,
zero missed). It adds no full-file coverage claim.

`nice -n 10 tools/gate.sh` exited 0 with final line `GATE GREEN`.
Its workspace run passed all three new tests in 0.00 seconds; no production
source, fixtures, dependency declarations or existing tests were changed.
