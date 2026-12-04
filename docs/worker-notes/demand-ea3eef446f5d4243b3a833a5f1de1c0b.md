# QMC-C-EXPORT-2-LATTICE-PERMUTED-OWEN-SOBOL-SOBOL

What: add C exports for 8 functions (lattice, permuted, owen_sobol, sobol) in the same form as existing capi exports.
Why: MATLAB and XLL wrappers stand on the C library and cannot cover these public Rust functions yet.
How: read AGENTS.md, PLAN.md, and the present export pattern; write unit tests first; add rm_qmc_* and _f32 twins; regenerate the header; update smoke, replay, and docs; keep tools/gate.sh green.
Constraint: no new file, no src/ edits, no new error kind, lint v1, at most 400 lines.
- 2026-12-04T13:56:14Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/mutants_1_fraction_value.rs, docs/go.md, docs/mutants/capi-1-fraction-value.md, docs/worker-notes/demand-2abbf657aa664e6cbf215c8055b69776.md, docs/worker-notes/demand-ea3eef446f5d4243b3a833a5f1de1c0b.md, go/cgo/doc.go, go/cgo/qmccgo.go, go/cgo/qmccgo_test.go.
- 2026-12-04T13:57:15Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/mutants_1_fraction_value.rs, docs/go.md, docs/mutants/capi-1-fraction-value.md, docs/worker-notes/demand-2abbf657aa664e6cbf215c8055b69776.md, docs/worker-notes/demand-ea3eef446f5d4243b3a833a5f1de1c0b.md, go/cgo/doc.go, go/cgo/qmccgo.go, go/cgo/qmccgo_test.go.
- 2026-12-04T13:58:15Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/mutants_1_fraction_value.rs, docs/go.md, docs/mutants/capi-1-fraction-value.md, docs/worker-notes/demand-2abbf657aa664e6cbf215c8055b69776.md, docs/worker-notes/demand-ea3eef446f5d4243b3a833a5f1de1c0b.md, go/cgo/doc.go, go/cgo/qmccgo.go, go/cgo/qmccgo_test.go.
