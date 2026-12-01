Implement the 1-D and 2-D star discrepancy row within its named file set.
Use the owner-corrected closed/open count formula in the oracle and Rust.
First add replay tests and establish failure, then generate data and implement.
Run focused tests in both feature modes and the project gate.
Added replay/property tests; the first focused run fails on absent APIs and generated data. Reuse point validation and implement corrected closed/open formula next.
Implemented allocation-free Rust routines and the exact integer/rational grid oracle with independent NumPy brute-force counts. Data generation is running; checking strict lints next.
Generated both datasets (1,792 numeric and 13 error rows each); clippy and Ruff pass. Focused replay is running; the midpoint and corrected single-point test passes.
