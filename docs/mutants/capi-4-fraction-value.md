Previously uncaught: 2; killed by this row: 0; equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:201`, `fraction_value`, numerator | `\|` to `^` | Widening `num_lo: u64` sets only bits 0–63 and widening then shifting `num_hi: u64` by 64 sets only bits 64–127, so the operands never overlap and OR equals XOR for every input. |
| `capi/src/lib.rs:202`, `fraction_value`, denominator | `\|` to `^` | Widening `den_lo: u64` sets only bits 0–63 and widening then shifting `den_hi: u64` by 64 sets only bits 64–127, so the operands never overlap and OR equals XOR for every input. |

No test can distinguish either equivalent mutation. The new tests in
`capi/tests/mutants_4_fraction_value.rs` check every reconstructed integer bit,
compare exported exact fractions with the core at integer boundaries, and check
invalid-base and null-output status codes. These are boundary regression tests;
they do not claim to kill the equivalent mutations.

The timeout at `capi/src/lib.rs:125`, `copy_text`, replaces `len -= 1` with
`len /= 1`. The original loop terminates: `len` decreases on each iteration and
zero is a UTF-8 boundary. The mutation leaves `len` unchanged and has no iteration
limit, so truncation inside a multibyte character loops forever. For example,
a field of 30 ASCII bytes followed by `é` has initial `len = 31`, inside that
character. The existing `detail_text_truncates_before_split_utf8_and_keeps_final_nul`
test in `capi/tests/mutants_1_fraction_value.rs` exercises this case. A timeout
here is evidence of nontermination in the mutant; production code is unchanged.

Validation with cargo-mutants 27.1.0: the focused run selected exactly the three
mutations above and ran `mutants_1_fraction_value` and `mutants_4_fraction_value`;
it reported the two OR-to-XOR mutations as MISSED (equivalent) and the text-copy
mutation as TIMEOUT with a 10-second test bound. Its unmutated baseline passed,
and all three new tests completed in 0.00 seconds.

The requested full 74-mutation command passed its unmutated baseline (345 seconds
of tests) before interruption because its automatic per-mutant timeout was
1,728 seconds. A full rerun with optimized test builds and a 120-second bound
timed out in its unmutated baseline, before testing any mutation. Consequently,
these runs do not establish the outcome of all 74 mutations.

The gate passed workspace and no_std tests, lint checks, C checks, Go race tests
and cross builds, and WebAssembly replay. It was interrupted at the session
limit during the final Perl tests; `GATE GREEN` was not observed.
