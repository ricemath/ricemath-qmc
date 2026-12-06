Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, `fraction_value`, numerator | `\|` to `^` | Widening `num_lo: u64` sets only bits 0–63 and widening then shifting `num_hi: u64` by 64 sets only bits 64–127, so the operands cannot share a set bit and OR equals XOR for every input. |
| `capi/src/lib.rs:202`, `fraction_value`, denominator | `\|` to `^` | Widening `den_lo: u64` sets only bits 0–63 and widening then shifting `den_hi: u64` by 64 sets only bits 64–127, so the operands cannot share a set bit and OR equals XOR for every input. |

No test can distinguish either equivalent mutation from the original code.
`capi/tests/mutants_8_fraction_value.rs` adds
`exported_fraction_limbs_match_core_for_each_index_width`: given indices
with each possible leading bit and odd bases including `u32::MAX`, when
`rm_qmc_radical_inverse_exact` succeeds, then all four limbs and the
reassembled fraction match the core result, the exact status and kind are
zero, the kind name is `ok`, and every detail member is cleared.
The test covers zero, maximum indices, sparse indices, and dense indices
without hand-written fixture values.

## Timeout audit

At `capi/src/lib.rs:125`, `copy_text`, changing `len -= 1` to `len /= 1`
leaves `len` unchanged; if `len` is inside a UTF-8 character, the loop has
no independent iteration limit and runs forever.
The existing unit test `tests::copy_text_empty_and_short_zeroed_buffers`
reaches this case with `"é"` in a two-byte buffer.
The original loop decreases `len` and reaches a character boundary after
at most three decrements because UTF-8 characters occupy at most four bytes.
No production code was changed and no real-code defect was found.

## Validation

The focused test passed in 0.00 seconds; rustfmt and Clippy with warnings
as errors passed. The exact full cargo-mutants 27.1.0 command passed its
unmutated baseline (8 seconds build, 217 seconds test).

An additional full repeat using optimized test builds and `--timeout 120`
stopped at its unmutated baseline: compilation took 150 seconds and existing
CBC fixture replay exceeded the 120-second test cap, so that attempt tested
no mutants. A full repeat with normal profiles and `--timeout 600` also stopped in the
unmodified CBC fixture baseline (63 seconds build, 600 seconds test), so
that attempt likewise tested no mutants. Its output is under
`target/mutants-capi-8-repeat-complete`. Neither baseline timeout is evidence
of a surviving mutation.

The default-profile project gate passed the CBC oracle tests in 947.70
seconds and continued passing subsequent tests; it was interrupted to avoid
repeating that cost in no_std mode within the session limit. The unchanged
gate is being rerun with `CARGO_PROFILE_DEV_OPT_LEVEL=2`,
`CARGO_PROFILE_TEST_OPT_LEVEL=2`, both profile debug levels set to zero,
and `CARGO_INCREMENTAL=0`; no gate checks are disabled.

The original full run completed all 74 mutants in 27 minutes: 61 caught,
10 unviable, one MISSED (the denominator join at line 202), and two TIMEOUTs
(the numerator join at line 201 and `copy_text` at line 125), exiting 3.
Both joins are equivalent by the proofs above; the numerator timeout does
not alter that proof. The denominator case completed its tests in 1078
seconds, while the other two reached the 1086-second limit.

The optimized gate passed the same root CBC oracle tests in 15.57 seconds.
The exact full mutation command was repeated using those optimized
profiles. Its baseline passed (44 seconds build, 74 seconds test), but
mutation compilation was too slow for the remaining session budget; it
was interrupted after six completed cases (four caught, two unviable),
with no MISSED entries. This repeat is incomplete; the completed original
74-mutant pass above supplies the full-run results.

The optimized gate passed all workspace and no_std host tests, the
validation-report comparison, documentation checks, microcontroller builds,
generated-header checks, 511 C smoke checks, and Go build, vet, formatting,
and static analysis (zero issues). It was interrupted at the session limit
while running Go race tests/benchmarks; cross builds, WebAssembly and Perl
checks were not reached. `GATE GREEN` was not observed. Completing the full
gate and a second full mutation pass remains a validation limitation;
all requested test and report changes are written.
