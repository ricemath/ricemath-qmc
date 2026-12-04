Previously not caught: 5; killed by this row: 3; equivalent: 2.

The locations below refer to `capi/src/lib.rs`; production lines retain their
original numbers because all source additions are inside the final test module.

| Location | Mutation | Classification and checkable reason |
|---|---|---|
| `fraction_value`, line 201, column 30 | Numerator `\|` to `^` | Equivalent: converting each half from `u64` and shifting the high half left by 64 makes the two bit ranges disjoint, so OR and XOR agree for every input. |
| `fraction_value`, line 202, column 30 | Denominator `\|` to `^` | Equivalent: converting each half from `u64` and shifting the high half left by 64 makes the two bit ranges disjoint, so OR and XOR agree for every input. |
| `fraction_value`, line 202, column 54 | Denominator `<<` to `>>` | Killed: `exported_fraction_preserves_high_denominator_bits` reconstructs the exported exact radical inverse at `u64::MAX` in base 2 and compares it with the core result, w <<cut 43 chars by kit>>
| `with_table`, line 584, column 42 | Argument position `-` to `+` | Killed: `cached_exports_identify_null_output_at_each_argument_position` requires null output to identify argument 2 for single-point exports and argument 3 for batch expor <<cut 5 chars by kit>>
| `with_table`, line 584, column 42 | Argument position `-` to `/` | Killed: the batch null-output tests require argument 3, whereas dividing the five-entry input list length by 2 identifies argument 2. |

All named integration tests are in `capi/tests/mutants_1_fraction_value.rs`.
The tests also check exact status codes, exported kind decoding and names,
cleared numeric detail fields and bits, field and reason text, and successful
output bits against the core implementation. Null-output checks cover all five
cached exports with zero, short, and full point lengths.

## Timeout

`copy_text`, line 125, column 13, `-=` to `/=` has no effective loop limit:
when the truncation length splits a UTF-8 character, dividing that length by
one leaves it unchanged and the boundary condition remains false forever.
The real subtraction strictly decreases the length until a character boundary
(at latest zero). No production fix is made in this row.
`detail_text_truncates_before_split_utf8_and_keeps_final_nul` exercises both
31-byte and 127-byte text limits with split multibyte characters, plus exact
ASCII capacity. The private unit test
`tests::copy_text_empty_and_short_zeroed_buffers` covers empty, one-byte,
short, and exact multibyte buffers, always using the helper's zeroed-buffer
contract. The timeout mutant must be stopped by the mutation runner.

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 1 bytes)

## Verification

With cargo-mutants 27.1.0, the focused run selecting `fraction_value|with_table`
and running only `--test mutants_1_fraction_value` tests 13 mutants:
11 are caught and only the two equivalent XOR mutations are missed.
This directly verifies that the new integration tests kill all three assigned
non-equivalent survivors. It also verifies reconstruction of a high numerator
from the core result at `u64::MAX - 1` in base `u32::MAX`.
The four integration tests complete together in less than one second, and the
private helper test completes in less than one second.

The first full `capi/src/lib.rs` run tests 74 mutants: 61 caught, 10
unviable, the two equivalent XOR mutants missed, and the documented
`copy_text` division mutation timed out after the automatically selected
906 seconds. Its nonzero mutation-runner exit status reflects those expected
survivors and timeout, not a failure of the unmutated tests.

The second full run uses `--timeout 240 --jobserver-tasks 2` to bound the
known infinite loop. It again tests 74 mutants: 61 caught, 10 unviable, and
three timeouts. Besides `copy_text`, the two equivalent XOR mutations reach
that shorter deadline while running the existing fixture replays concurrently
with the gate. They pass in the first full run and in the focused run; the
disjoint-bit proof above establishes equivalence independently of timing.
No additional MISSED mutant is reported by either full run.

`tools/gate.sh` exits 0 and ends with `GATE GREEN` when run with
`XDG_CACHE_HOME="$PWD/target/cache"` and
`GOLANGCI_LINT_CACHE="$PWD/target/cache/golangci-lint"`; these redirect
otherwise read-only lint caches into the ignored build directory.
