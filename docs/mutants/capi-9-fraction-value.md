Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, `fraction_value`, numerator | `\|` to `^` | Widening `num_lo: u64` occupies only bits 0–63 and widening then shifting `num_hi: u64` by 64 occupies only bits 64–127, so no set bits overlap and OR equals XOR for every input. |
| `capi/src/lib.rs:202`, `fraction_value`, denominator | `\|` to `^` | Widening `den_lo: u64` occupies only bits 0–63 and widening then shifting `den_hi: u64` by 64 occupies only bits 64–127, so no set bits overlap and OR equals XOR for every input. |

Neither equivalent mutant can be killed by a test. The new
`capi/tests/mutants_9_fraction_value.rs` test
`exported_fraction_matches_core_near_largest_base` checks the C fraction
limbs and reconstruction against the core at indices on either side of
the base, zero, and `u64::MAX`, with bases near `u32::MAX`; it also checks
the exact success status, kind, name and cleared detail fields.
`exported_kind_names_match_exact_packed_codes` checks all kind names,
including unknown, with argument-position bits present.
These are boundary checks, not distinguishing tests for equivalent joins.

## Timeout audit

At `capi/src/lib.rs:125`, `copy_text`, replacing `len -= 1` with
`len /= 1` leaves the length unchanged. If the candidate length lies inside
a UTF-8 character, the loop has no independent iteration limit and never
terminates. The existing unit test
`tests::copy_text_empty_and_short_zeroed_buffers` exercises this with
`"é"` and a two-byte zeroed buffer. The original loop decreases the length
to a character boundary within at most three decrements. Production code
is unchanged; no defect in the original code was found.

## Validation

Both new tests pass in 0.00 seconds with ordinary unoptimized profiles.
Formatting and Clippy with warnings as errors pass. The gate passed all
workspace tests, all no_std host tests, documentation checks, the validation
report comparison, microcontroller builds, generated-header checks, C smoke
checks, and Go build, formatting and static analysis (zero issues).

The exact cargo-mutants 27.1.0 command passed its unmodified baseline
(25 seconds build, 61 seconds test). It reproduced the text-copy timeout
(119 seconds build, 307 seconds test) and reported the numerator OR-to-XOR
join as MISSED (115 seconds build, 191 seconds test); that survivor is
covered by the proof above. The denominator join was also MISSED
(131 seconds build, 169 seconds test), also covered by its proof. The first
supervising command was interrupted after both specified survivors were
observed, but its workers continued and accounted for all 74 cases:
61 caught, ten unviable, two MISSED (the equivalent joins above), and one
TIMEOUT (the text-copy mutation above). The exact command was repeated
against the completed test files after the original output lock was released.
The repeat is incomplete at the session limit, so it is not a second full
mutation pass.

The gate also passed Go race tests (544.191 seconds for the Go package)
and benchmarks. It reached Go cross builds before the session limit;
`GATE GREEN` was not observed. Remaining cross builds and later WebAssembly
and Perl checks are not claimed as passed. The full gate and mutation repeat
remain validation limitations; all requested test and report changes are
written.
Optimized Cargo dev and test profiles, with debug information and incremental
compilation disabled, keep the unchanged numerical fixture tests within the
session budget. No checks or tests are excluded.
