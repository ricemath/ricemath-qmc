KEY_TAIL: SVERIF-FIX-1-FRESH-ORACLES
TITLE: Complete independent fresh oracle and boundary verification
SIZE: m
DEPENDS_ON: none
TEXT:
Address F1 numerical checks. Extend tools/sverif/fresh_points.py and tests/sverif.rs; generate tests/sverif/generated/fresh_points.tsv. Update docs/sverif/report.md with evidence. No ignored tests currently exist to enable. Do not change src/, specs, protected fixtures, shared helpers or oracle definitions. Use available licensed oracle packages; report unavailable routes explicitly. Cover every public function and rounded-input freshness, including range ends, regime changes, precedence and special values. Keep every new test below one minute and each replay below five seconds. Complete within 40 minutes of writing or create a dependent continuation at a useful boundary. No whole-board reads or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every spec function and both float types, When tests/sverif.rs replays the generated table, Then independent oracle values meet the shared route bounds, with no skipped available route.
2. Given tests/sverif/generated/fresh_points.tsv, When tests/sverif.rs checks its header and rounded input keys, Then the generator/date/package versions are named and no input duplicates tests/fixtures/ or tests/data/.
3. Given spec range ends and competing invalid inputs, When tests/sverif.rs runs its boundary matrix, Then both sides and the first error field are checked without modifying implementation.

KEY_TAIL: SVERIF-FIX-2-BINDING-EVIDENCE
TITLE: Complete binding replay and error-path evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Address F1 binding checks. May change capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, perl/t/, tests/sverif.rs and docs/sverif/report.md. Limits: tests only. No ignored tests currently exist to enable. Retain all passing tests. Test the binding surfaces present when this row is planned; do not require functions reserved for open extension rows. Record those exclusions explicitly. Add fresh cross-binding agreement and bad-input/error-field coverage, respecting safe boundaries; do not manufacture panic paths. Keep new tests under one minute, no whole-board reads and no Petri change. Bound writing to 40 minutes or create a dependent continuation.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given existing binding exports and 100 independent fresh inputs, When capi/tests/replay.rs, wasm/tests/replay.mjs, go/cgo/qmccgo_test.go and python/tests/test_replay.py run, Then available functions match native bits and omissions are explicitly classified.
2. Given ten invalid calls per present binding, When capi/tests/replay.rs, wasm/tests/replay.mjs, go/cgo/qmccgo_test.go, python/tests/test_replay.py and perl/t/ error tests run, Then observable error kinds, argument fields and output preservation match the core contract.

KEY_TAIL: SVERIF-FIX-3-DOC-CONTRACTS
TITLE: Reconcile documentation and verification contracts
SIZE: m
DEPENDS_ON: none
TEXT:
Address F2 and F3. May change public doc comments in src/, README.md, PLAN.md, docs/sverif/dod.md after owner agreement, docs/sverif/report.md and tests/sverif.rs; change no function body, signature or formula. No ignored tests currently exist to enable. Explain f32 arithmetic/truncation and citations for every item, update stale scope prose, and distinguish natural Sobol order, valid scrambling bases, attainable radical ranges, weighted subset identities and current C name count. Do not amend a planned task packet. Tests stay under one minute; no whole-board reads or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given public item docs, When tests/sverif.rs checks precision and citation coverage and doctests run, Then each item states its applicable f32 rule and source/range contract without changing behavior.
2. Given owner-agreed verification definitions, When tests/sverif.rs checks scope/order/weighted identities and exported names, Then the report explains every F3 discrepancy with an observable regression or explicit exclusion.
