KEY_TAIL: SVERIF-FIX-R2-1-MPMATH-SCIPY-ROUTES
TITLE: Run the 50-digit and upstream oracle routes in the fresh table
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D2.1 to D2.22, D3.x). No ignored test exists; this row turns on the mpmath and scipy columns of the fresh replay in tests/sverif.rs. Use `python3 -I`, or the shared environment `python -I` when mpmath is missing. Report a route that stays unavailable with its reason. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator and an environment with mpmath and scipy, When tools/sverif/fresh_points.py regenerates tests/sverif/generated/fresh_points.tsv, Then its header names both package versions and no route is UNAVAILABLE.
2. Given the regenerated table, When tests/sverif.rs replays it, Then every populated mpmath and scipy value meets the shared route bounds for both float types.

KEY_TAIL: SVERIF-FIX-R2-2-FRESH-CAMPAIGN-SIZES
TITLE: Extend the fresh campaigns to the sizes of the definitions
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D2.x sample sizes, D3.x grids, D4.x properties). No ignored test exists; the SKIPPED statements gain checks of the prescribed size or an explicit exclusion. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the sample sizes of dod.md for D2.x, When tests/sverif.rs replays the extended table, Then each function and type has at least the prescribed count of oracle-checked inputs.
2. Given the D3.x boundary grids and D4.x property thresholds, When tests/sverif.rs runs them, Then each statement passes or is listed in the report as excluded with a reason.

KEY_TAIL: SVERIF-FIX-R2-3-DOC-AND-PROCESS-AUDIT
TITLE: Check doc comments and the verification process statements
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F2 (D6.1, D6.2, D6.6) and the SKIPPED D7.x statements. No ignored test exists. Add tests that check the f32 rule and the citation of every public item, and record the D7 evidence (route-to-test map, tolerance comparison). Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public items of the crate, When tests/sverif.rs scans the doc comments, Then each item states its f32 rule and its source or range contract, or the report names it as a gap.
2. Given the D7.2, D7.3 and D7.5 statements, When tests/sverif.rs reads docs/sverif/report.md, Then each has a command and its output, or stays SKIPPED with its reason.
