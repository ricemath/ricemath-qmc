# Worker notes: QMC-MUTANTS-7-OWEN-SOBOL
Plan: inspect the 2 MISSED mutants (owen.rs key `|`->`^`, sobol.rs interlace fold `|`->`^`).
Both look equivalent: the OR'ed operands share no set bit, so XOR gives the same value.
Write docs/mutants/7-owen-sobol.md with the table and the TIMEOUT analysis (coordinate loop has no iteration limit).
Rerun cargo mutants on the two files, then tools/gate.sh.
- Wrote docs/mutants/7-owen-sobol.md: both MISSED are equivalent (disjoint bits); 3 TIMEOUT mutants in coordinate loop have no iteration limit. Started cargo mutants rerun.
