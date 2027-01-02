KEY_TAIL: SVERIF-FIX-R5-1-SCOPE-EXCLUSION
TITLE: Resolve the missing PoissonDisk exclusion in the scope definition
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F3 (B), D1.8 remains open. PLAN.md excludes Latin hypercube sampling but does not name PoissonDisk. The preceding repair note claimed both were excluded; direct reading disproves that claim. The Later-list regression checks implemented functions, not PoissonDisk. No numerical defect was demonstrated. The owner must confirm whether PoissonDisk is excluded, then authorize the corresponding scope documentation and audit updates. The recheck does not change library code or frozen audit definitions. All nine F1 repair checks passed independently; their evidence is now in docs/sverif/report.md.
Pass when: the focused Rust scope/audit tests pass and tools/gate.sh exits 0 with last line GATE GREEN in the factory.
CRITERIA:
1. Given the owner-confirmed PoissonDisk scope decision, When tests/sverif.rs checks the scope paragraph, Then the paragraph states that decision explicitly and the test checks PoissonDisk by name.
2. Given that explicit scope decision, When tests/sverif.rs checks D1.8 and the current finding table in docs/sverif/report.md, Then D1.8 records the supported result and F3 is closed only with its matching evidence.
3. Given no other open findings, When tests/sverif.rs checks the report and docs/sverif/followups.md, Then the last report line has grade A and the follow-ups contain only No follow-up rows: grade A.
