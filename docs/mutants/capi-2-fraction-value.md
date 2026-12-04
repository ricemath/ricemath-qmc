Previously not caught: 2; killed by this row: 0; equivalent: 2.

Locations refer to `capi/src/lib.rs` at the start of this row.

| Location | Mutation | Checkable reason |
|---|---|---|
| `fraction_value`, line 201, column 30 | Numerator `\|` to `^` | Equivalent: `num_lo` converts from `u64` into bits 0–63 of `u128`, while `num_hi` converts from `u64` and shifts into bits 64–127, so the operands never share a set bit and OR equals XOR for every input. |
| `fraction_value`, line 202, column 30 | Denominator `\|` to `^` | Equivalent: `den_lo` converts from `u64` into bits 0–63 of `u128`, while `den_hi` converts from `u64` and shifts into bits 64–127, so the operands never share a set bit and OR equals XOR for every input. |

These identities hold for every combination of the four C integer halves,
including zero and `u64::MAX`; no test can kill either mutation.
No new test is needed for an equivalent mutation. Existing coverage in
`capi/tests/mutants_1_fraction_value.rs` compares exported fractions and their
reconstruction against `ricemath_qmc::radical_inverse_exact`, including a high
numerator and a denominator of `2^64`.

## Timeout

At `copy_text`, line 125, column 13, changing `len -= 1` to `len /= 1`
removes progress whenever the selected length splits a UTF-8 character:
`len` stays constant and `is_char_boundary(len)` stays false, with no
iteration limit or other exit. The real loop strictly decreases `len` and
must stop at a character boundary, at latest zero, within its initial
length in iterations. This is a fault of the mutation, not the real code.
No production change is made.

Existing `tests::copy_text_empty_and_short_zeroed_buffers` in
`capi/src/lib.rs` exercises a two-byte buffer with `"é"`, where the initial
length is one, and
`detail_text_truncates_before_split_utf8_and_keeps_final_nul` in
`capi/tests/mutants_1_fraction_value.rs` exercises the actual detail capacities.
The mutation runner must enforce a timeout for this nonterminating mutant;
the unmutated tests finish in less than a second.

## Verification

Using cargo-mutants 27.1.0, the first debug full-suite attempt found 74
candidates but stopped when its unmodified fixture replay exceeded the
120-second test deadline; it did not test any mutations. The retry uses
`--profile release --timeout 120` and retains the full C test suite.
Both this route and an additional unit/regression route reproduce the
`copy_text` division timeout.

The additional route selects all 74 candidates with:

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants \
  -p ricemath-qmc-capi -f capi/src/lib.rs --no-shuffle \
  -j 2 --jobserver-tasks 2 --timeout 30 \
  -o target/mutants-capi-2-regression -- --lib --test mutants_1_fraction_value
```

Two workers follow the repository CPU limit. The full fixture suite remains
covered by the broad release scan and the configured project gate.
The four existing C regression tests and the private short-buffer test
pass in 0.00 seconds in focused debug runs.
The unit/regression scan completed all 74 candidates in nine minutes:
61 caught, 10 unviable, two missed, and one timeout. Its only MISSED entries
are the two equivalent `fraction_value` mutations listed above; its timeout
is the documented `copy_text` mutation. Exit status 3 reflects these expected
misses and timeout, rather than a failure of unmodified tests.
The debug `cargo test --offline --locked -j 2 --workspace` step passed,
including all 105 C fixture replay tests.
The broad release scan and final gate checks are still running.
