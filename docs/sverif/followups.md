KEY_TAIL: SVERIF-FIX-R3-1-DOC-COMMENTS-AND-PLAN-LATER-LIST
TITLE: State the f32 rule and the source of every public item
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2 (D6.1, D6.2, D6.6). No ignored test exists; the doc scan test in tests/sverif.rs lists 35 gaps. Add the f32 rule and the source or range contract to each listed doc comment, shrink the gap list of the scan test to match, and move the implemented items out of the PLAN.md Later list. Change no code line, only `///` prose. Files it may change: src/*.rs (doc comments only), PLAN.md, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public items of src/, When tests/sverif.rs given_public_items_when_doc_comments_scanned_then_rules_are_stated_or_gaps_reported runs, Then it reports no gap.
2. Given PLAN.md, When the Later list is read by a test in tests/sverif.rs, Then it names no function that has a spec under spec/.
3. Given the changed src/ files, When they are compared with the base, Then only `///` lines differ and the tests/ suites pass unchanged.

KEY_TAIL: SVERIF-FIX-R3-2-BOUNDARY-GRIDS
TITLE: Run the D3 boundary and special-value grids
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D2.3, D2.10, D2.13, D2.22, D3.1 to D3.3, D3.5, D3.8 to D3.14). No ignored test exists. Add the grids of dod.md to the fresh generator and replay them, or name each part that cannot be generated. A failing grid point gets an ignored test with its finding id, and no fix. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the D3.x grids of dod.md, When tests/sverif.rs replays the regenerated table, Then each grid point meets its error or bound for both float types.
2. Given D2.3, D2.10, D2.13 and D2.22, When tests/sverif.rs counts the fresh rows, Then each function has the prescribed count, or the report keeps the statement SKIPPED with a reason.
3. Given D3.5, When tests/sverif.rs runs route O at the extreme indices, Then each value is bit-exact.

KEY_TAIL: SVERIF-FIX-R3-3-PROPERTY-GRIDS
TITLE: Run the D4 property campaigns at the prescribed grids
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D4.2, D4.3, D4.7, D4.10, D4.11, D4.12, D4.16). No ignored test exists. Add property tests at the grids of dod.md; a universal claim that a finite test cannot prove stays SKIPPED with that reason. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the D4.2 and D4.3 base, exponent, s and m grids, When tests/sverif.rs checks stratification and net properties, Then each grid point passes.
2. Given D4.7, D4.10 and D4.16, When tests/sverif.rs runs the coprime, symmetry and criterion campaigns, Then each passes in under 5 seconds.
3. Given D4.11 and D4.12, When docs/sverif/report.md is read by tests/sverif.rs, Then each is yes with a test name or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-4-API-AND-CGO-CHECKS
TITLE: Probe the sealed trait and the cgo extension calls
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D1.5, D5.7). No ignored test exists. Add a compile-fail probe that a foreign type cannot implement the sealed trait, and the six-code error grid for the cgo functions that exist; name each absent cgo extension function. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a foreign implementation of the sealed trait, When tests/sverif.rs compiles it with rustc, Then the compile fails with the sealed-trait error.
2. Given the present cgo functions, When tests/sverif.rs reads the cgo error replay, Then each of the six codes is reached, or the report names the absent functions.

KEY_TAIL: SVERIF-FIX-R3-5-PROCESS-AUDIT
TITLE: Finish the D6.5 and D7 process audits
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D6.5, D7.2, D7.3, D7.6). No ignored test exists. Compare the literal tolerance of each test file with its spec bound, read each test file for oracle independence, and record the mutation score per campaign. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the spec bounds and the tolerances of the test files, When tests/sverif.rs compares them, Then no test tolerance is wider than its spec bound.
2. Given D7.2 and D7.6, When tests/sverif.rs reads docs/sverif/report.md, Then each has a command and its output, or stays SKIPPED with its reason.
3. Given D6.5, When docs/sverif/report.md is read by tests/sverif.rs, Then it is yes with evidence or SKIPPED with a reason.
