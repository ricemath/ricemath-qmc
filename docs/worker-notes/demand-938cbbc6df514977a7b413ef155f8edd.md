# Worker notes: QMC-MUTANTS-9-DISCREPANCY-FLOAT-LATTICE-PERMUTED

Plan: read the code at each of the 24 missed mutant places, write tests that kill them
(public API tests in tests/mutants_9_discrepancy_float.rs, private helpers in #[cfg(test)] modules),
list the equivalent mutants in docs/mutants/9-discrepancy-float.md, then run gate.
- start: reading src/discrepancy.rs, float.rs, lattice.rs, permuted.rs, exact.rs, discrepancy_periodic.rs.
- 2026-12-08T22:03:31Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-938cbbc6df514977a7b413ef155f8edd.md.
- 2026-12-08T22:05:32Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/mutants/9-discrepancy-float.md, docs/worker-notes/demand-938cbbc6df514977a7b413ef155f8edd.md, src/discrepancy.rs, tests/mutants_9_discrepancy_float.rs.
