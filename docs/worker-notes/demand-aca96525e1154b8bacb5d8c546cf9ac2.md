I will review the plan and public APIs to select arithmetic batch candidates.
I will write failing batch tests, then scalar chunk kernels with typed length errors.
I will add specifications and the required user-page entries, then run the gate.
The scalar APIs define every lane result; no dependency or fixture will change.
Selected the four standard squared discrepancies: arithmetic dominates their complete pairwise loops; point generators use integer recurrences and searches are excluded. Next: failing tests with per-lane Result outputs and separate dimension/output length checks.
