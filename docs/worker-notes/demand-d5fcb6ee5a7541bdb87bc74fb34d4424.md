Implement the CBC generating-vector API and its independent rational/numpy oracle.
Keep changes within the named module, spec, tests, generator and generated data.
Start with a failing replay test, then validate both float types and no_std.
Run the declared gate and record any fixture or scope blockers here.
Read module, float API, spec checker and gate. CodeGraph has no Rust symbols; direct source reads used. Initial test targets the absent CBC API.
Initial Rust test fails with unresolved cbc_generator import, proving the base lacks the API. Added allocation-free search and spec; next generate independent data and expand replay tests.
Oracle exposed f32 ranking loss at n=1021. Ranking now recomputes f64 prefix products for f32 while preserving typed workspace and criterion. Generator regenerates both datasets.
Generated 2166 rows per float type; no near-tie cases dropped. f64 replay, direct-coordinate properties and validation boundary tests pass; f32 replay is running.
All four focused tests pass in 35.75 seconds; both typed oracle vectors and criteria match. Ruff passes. Gate stopped only on three test string-pattern lint findings; corrected them and rerunning gate.
Gate lint stages are green. Full suite is running; validation helper was compacted without changing checks to stay within row size limits.
Full default-feature suite passes CBC in 37.62 seconds. Regenerated data after header wording cleanup; no algorithm or fixture values changed. Awaiting no_std suite and final gate stages.
Default-feature full suite and validation report pass. no_std suite is running. Latest validation-helper cleanup also passes clippy with warnings denied.
no_std CBC replay and properties pass in 37.63 seconds. Both modes stay below one minute; generator rerun succeeds. Remaining gate steps are documentation and target availability checks.
Complete: tools/gate.sh ends GATE GREEN, including std/no_std suites, warning-free clippy/docs, fixture checks and thumbv7em-none-eabihf build. CBC tests pass below 38 seconds; base failure was observed. Only task files and this required note were edited.
