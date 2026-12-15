Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, column 30, `fraction_value` numerator | `\|` to `^` | Widening `num_lo: u64` occupies only bits 0–63 and shifting the widened `num_hi: u64` by 64 occupies only bits 64–127, so the operands have no common set bit and OR equals XOR for every input. |
| `capi/src/lib.rs:202`, column 30, `fraction_value` denominator | `\|` to `^` | Widening `den_lo: u64` occupies only bits 0–63 and shifting the widened `den_hi: u64` by 64 occupies only bits 64–127, so the operands have no common set bit and OR equals XOR for every input. |

Neither mutation can be distinguished by a test. The new tests in
`capi/tests/mutants_13_fraction_value.rs` check exported exact fractions
against the core around radix powers, including zero and the largest index,
and verify exact statuses, kind names, cleared details and preserved outputs.
These boundary checks support the audit; they do not kill equivalent mutants.

## Timeout audit

At `capi/src/lib.rs:125`, column 13, `copy_text`, replacing `len -= 1`
with `len /= 1` leaves `len` unchanged. When truncation splits a UTF-8
character, the condition stays true and there is no independent loop limit.
The real loop decreases `len` to a character boundary in at most three
iterations. The existing unit test
`tests::copy_text_empty_and_short_zeroed_buffers` exercises the split with
`"é"` and a two-byte buffer. No production change is needed or made.

## Validation

The focused test target passed all three tests in 0.00 seconds. Formatting,
Clippy with warnings as errors, fixture integrity and repository lint checks
passed during the gate.

The first exact cargo-mutants 27.1.0 run completed all 74 cases in eight
minutes: one caught and 73 unviable, with no MISSED or TIMEOUT result.
Its unmodified baseline passed (104 seconds build, 67 seconds test).
Those unviable builds do not establish mutation coverage. The required
repeat completed all 74 cases in eight minutes: 61 caught, ten unviable,
two MISSED and one TIMEOUT (exit status 3). Its baseline passed in 36
seconds build and 25 seconds test. The MISSED cases were exactly the two
fraction XOR replacements in the table; the TIMEOUT was exactly the
text-copy division replacement above (127 seconds of testing). No additional
MISSED cases were reported. The initial gate stopped at
`tests/sverif.rs::given_mutants_reports_when_counted_then_each_campaign_score_is_recorded`
because the verification report lacked this campaign. The narrowly authorized
update adds its score line and changes the campaign count from 23 to 24;
the report-count regression now passes. The continuation gate result and fresh mutation rerun are described below.

Continuation validation: all three focused tests passed in 0.01 seconds,
and the verification-report campaign-count test passed in 0.01 seconds.
The fresh cargo-mutants 27.1.0 rerun passed its unmodified baseline
(102 seconds build, 61 seconds test) and reproduced the `copy_text`
`-=` to `/=` timeout (98 seconds build, 310 seconds test).
It also reported the numerator `|` to `^` mutant at line 201 as
MISSED (74 seconds build, 247 seconds test), matching the table above.
The fresh rerun was interrupted with exit status 130 to reserve session
time for the gate; it provides partial corroboration, not a new complete
74-case result. The two completed runs recorded above remain the full
mutation evidence for the unchanged C library and campaign tests.

The continuation's `cargo test --offline --locked -j 2 --workspace`
stage passed, including all three capi-13 tests, all 46 verification-report
tests, C fixture replay, thread tests, and workspace doctests. The gate
also passed its generated validation-report comparison and reached the
host `--no-default-features` test stage.
The host no_std tests and doctests subsequently passed, along with
warning-free documentation, microcontroller builds, the generated C
header check, and the C99 smoke test (511 checks).
Go build, vet, dependency and formatting checks, and static analysis
also passed (zero issues). The gate was interrupted with exit status 130
at Go race tests and benchmarks as the 40-minute session limit approached.
No completed gate stage failed, but later stages remain unverified and
`GATE GREEN` was not reached. The full gate must finish in a longer
validation session; all requested code and documentation are written.
