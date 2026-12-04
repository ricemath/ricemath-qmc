Implement the assigned Python fixture replay tests in python/tests/test_replay.py.
Read repository rules and the Rust/JavaScript replay contract before writing helpers.
Verify missing-input failure, coverage, bit equality and structured errors with focused checks.
Run the declared gate and record replay counts and pytest duration for the launcher.
Read replay dispatch and Python signatures; gate currently has no Python step, so run its intended checks explicitly without changing protected files.
Added the replay table and importable decoding/comparison helpers; the initial pytest run fails as required with RICEMATH_QMC_RESULTS named when unset. Building the core replay input next.
Ruff lint and formatting pass. Generated Rust replay input and started all Python tests plus the gate; existing part 1 tests show failures, awaiting the full replay result before diagnosing scope.
The complete Python run exposes failures and replay runtime needs attention. Checking input size and reducing coverage-only parsing while keeping every replay call.
