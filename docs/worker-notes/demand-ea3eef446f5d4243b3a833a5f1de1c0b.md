# QMC-C-EXPORT-2-LATTICE-PERMUTED-OWEN-SOBOL-SOBOL

What: add C exports for 8 functions (lattice, permuted, owen_sobol, sobol) in the same form as existing capi exports.
Why: MATLAB and XLL wrappers stand on the C library and cannot cover these public Rust functions yet.
How: read AGENTS.md, PLAN.md, and the present export pattern; write unit tests first; add rm_qmc_* and _f32 twins; regenerate the header; update smoke, replay, and docs; keep tools/gate.sh green.
Constraint: no new file, no src/ edits, no new error kind, lint v1, at most 400 lines.
