# Worker notes: QMC-MUTANTS-7-OWEN-SOBOL
Plan: inspect the 2 MISSED mutants (owen.rs key `|`->`^`, sobol.rs interlace fold `|`->`^`).
Both look equivalent: the OR'ed operands share no set bit, so XOR gives the same value.
Write docs/mutants/7-owen-sobol.md with the table and the TIMEOUT analysis (coordinate loop has no iteration limit).
Rerun cargo mutants on the two files, then tools/gate.sh.
- Wrote docs/mutants/7-owen-sobol.md: both MISSED are equivalent (disjoint bits); 3 TIMEOUT mutants in coordinate loop have no iteration limit. Started cargo mutants rerun.
- 2026-12-07T19:50:36Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T19:51:36Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T19:52:36Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T19:53:37Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T19:54:37Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T19:55:38Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T19:56:38Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T19:57:39Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T19:58:39Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T19:59:40Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- cargo mutants run was not approved in this session; equivalence argued from bit facts. Gate running (>10 min).
- 2026-12-07T20:01:10Z launcher: no commit for 60 s; 725 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md.
- 2026-12-07T20:02:41Z launcher: no commit for 60 s; 816 s elapsed. Files changed so far: docs/mutants/7-owen-sobol.md, docs/worker-notes/demand-b472be9d602d4f0aae83fa7dc885c491.md, python/build/lib.linux-x86_64-cpython-314/pyrmqmc/_lib/libricemath_qmc_capi.so.
- Last: tools/gate.sh ended GATE GREEN. Done; cargo mutants rerun left for the factory (not approved here).
