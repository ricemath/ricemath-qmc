I will review the plan and public APIs to select arithmetic batch candidates.
I will write failing batch tests, then scalar chunk kernels with typed length errors.
I will add specifications and the required user-page entries, then run the gate.
The scalar APIs define every lane result; no dependency or fixture will change.
Selected the four standard squared discrepancies: arithmetic dominates their complete pairwise loops; point generators use integer recurrences and searches are excluded. Next: failing tests with per-lane Result outputs and separate dimension/output length checks.
The tests first failed on the absent batch API. Added four wrappers, typed length errors and a 64-lane stack dispatcher. Tests replay the independent O/X fixtures and compare every lane with scalar results; documentation and specifications come next.
Both batch tests passed in 2.67 seconds total. Added the combined batch specification and Rust/language page entries. MATLAB and Excel pages do not exist here, so no unrelated pages will be created. Finishing lint checks and adding batch entries to the generated validation report.
