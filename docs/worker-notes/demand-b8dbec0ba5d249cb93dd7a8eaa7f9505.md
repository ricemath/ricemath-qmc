Implement the eight requested C exports using existing wrapper macros and error details.
Read the repository plan and source provenance before implementation.
Write failing unit coverage first, then update replay, C smoke coverage and generated declarations.
Run the focused C API tests and the declared project gate; keep all edits in the authorized checkout.
Confirmed all eight core signatures and existing error/pointer macros; integer-only APIs follow the documented single-export convention. Adding unit tests before wrappers.
New unit tests failed on missing exports before implementation, then all three typed groups passed after adding wrappers. Header regenerated without generator changes; adding replay and C smoke coverage next.
Added all eight APIs to replay coverage, including embedded integer numerators from the embedded fixture inputs. C smoke references were extracted from generated tables; documentation lists all 13 new symbols. Focused full-package tests and gate are running.
First gate found a replay helper above the 80-line clippy limit and a missing semicolon. Split out embedded-integer replay and fixed the semicolon without lint exceptions; rerunning the gate.
Split integer tests to meet cognitive-complexity limits and moved the unsafe-call safety comment onto the formatted operation. Existing package replay includes expensive CBC cases; new export unit tests remain fast.
Rust lint checks now pass with no new exceptions. C lint rejected identical branches for an exact zero smoke value; simplified that comparison. Eight new replay shards passed in 10.15 seconds before the embedded-integer addition; final gate rerun underway.
Rust/C lint checks pass without new exceptions; the full gate has reached workspace tests. The existing CBC replay cases dominate package test time; all new typed unit tests and initial replay shards passed.
Gate still running workspace build/tests; no further source edits are needed at this stage. Waiting for the required checks before handoff.
Gate core tests are passing so far; continuing through the full test matrix. All requested APIs are present, with float twins and one export for each integer-only API per existing convention.
Existing CBC oracle tests remain the long-running gate step, with no failures. Compacted test macro invocations using the established replay-table style to keep the change below the 400-line limit.
Corrected item-macro brace syntax after compacting tests; rerunning focused lint validation while the gate continues through existing core oracle coverage.
- 2026-12-04T12:32:24Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: capi/include/ricemath_qmc.h, capi/src/lib.rs, capi/tests/replay.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-b8dbec0ba5d249cb93dd7a8eaa7f9505.md.
Focused clippy passes after compacting tests. Gate passed core CBC oracle coverage and is progressing through the remaining core suites; no failures so far.
Final new unit tests pass (four groups, 0.06 seconds); generated header check passes. Gate passed core lattice, permuted, LMS/interlaced and cached Sobol suites and continues through discrepancy tests.
Full C API package tests passed: 105 replay tests plus unit, thread and doc tests. All eight new replay shards passed, including embedded integer numerators. Gate continues through its workspace matrix.
- 2026-12-04T12:34:56Z launcher: no commit for 60 s; 728 s elapsed. Files changed so far: capi/include/ricemath_qmc.h, capi/src/lib.rs, capi/tests/replay.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-b8dbec0ba5d249cb93dd7a8eaa7f9505.md.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Required gate remains under observation; completed tests have passed, and remaining matrix checks are still running.
Gate passed all Rust/no_std/doc/header checks and 479 C smoke checks, then staticcheck failed because its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME under target/ to give tools writable temporary cache storage.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
Full gate rerun uses a writable tool cache; watching for any remaining validation failure before handoff.
