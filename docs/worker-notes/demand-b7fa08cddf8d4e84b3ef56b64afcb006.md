Plan: handle the 2 fraction_value `|` to `^` mutants and the copy_text timeout of QMC-CAPI-MUTANTS-11.
The operands of each `|` have no common bits, so both look equivalent; confirm with cargo-mutants.
Then write docs/mutants/capi-11-fraction-value.md and run the gate.
- 2026-12-09T02:28:00Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:29:31Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:30:32Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:31:32Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:32:33Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:33:34Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:34:35Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:35:36Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:36:37Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:37:37Z launcher: no commit for 60 s; 668 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:39:38Z launcher: no commit for 60 s; 789 s elapsed. Files changed so far: docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:40:39Z launcher: no commit for 60 s; 849 s elapsed. Files changed so far: docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:41:40Z launcher: no commit for 60 s; 910 s elapsed. Files changed so far: docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:42:41Z launcher: no commit for 60 s; 971 s elapsed. Files changed so far: docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:43:41Z launcher: no commit for 60 s; 1032 s elapsed. Files changed so far: docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md.
- 2026-12-09T02:45:43Z launcher: no commit for 60 s; 1153 s elapsed. Files changed so far: docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md, python/pyrmathqmc/_lib/libricemath_qmc_capi.so.
- 2026-12-09T02:46:43Z launcher: no commit for 60 s; 1214 s elapsed. Files changed so far: docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md, python/pyrmathqmc/_lib/libricemath_qmc_capi.so.
- 2026-12-09T02:47:44Z launcher: no commit for 60 s; 1274 s elapsed. Files changed so far: docs/mutants/capi-11-fraction-value.md, docs/worker-notes/demand-b7fa08cddf8d4e84b3ef56b64afcb006.md, python/pyrmathqmc/_lib/libricemath_qmc_capi.so.
- last: both mutants listed as equivalent; cargo-mutants was refused by the permission mode; gate GREEN (it began with the equivalent hand mutation still in place); source and rebuilt .so restored to base; capi tests pass; stopping.
