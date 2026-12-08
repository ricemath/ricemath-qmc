# Worker notes: QMC-MUTANTS-9-DISCREPANCY-FLOAT-LATTICE-PERMUTED

Plan: read the code at each of the 24 missed mutant places, write tests that kill them
(public API tests in tests/mutants_9_discrepancy_float.rs, private helpers in #[cfg(test)] modules),
list the equivalent mutants in docs/mutants/9-discrepancy-float.md, then run gate.
- start: reading src/discrepancy.rs, float.rs, lattice.rs, permuted.rs, exact.rs, discrepancy_periodic.rs.
