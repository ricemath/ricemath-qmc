# Worker notes: QMC-OWEN-SCRAMBLED-SOBOL

- Plan: write tests/owen_sobol.rs first (replay + route P), see it fail, then write owen_sobol_point per the module doc, set spec status, run tools/gate.sh.
- Why: the stub module src/owen_sobol.rs has no function yet; fixtures already exist.
- Tests written; tools/gate.sh failed as expected (unresolved import owen_sobol_point). Direct cargo call needed approval (not retried); mw-test cannot find cargo; using gate.sh.
- Function written; next: spec status, then gate.
- Fixed rustfmt and a lossy float literal; tests pass in std and no_std; gate prints GATE GREEN.
- But the "lint standard v1" step prints a fault the gate does not stop on (left side of `&&` under `set -e`). Removed 2 of 3 expects (fixed_point reads the float bits, equal to (y * 2^64) as u64).
- Last: `check_lints: tests/owen_sobol.rs: exception count 1 differs from baseline 0` (the dead_code expect for `mod common;`). The fix is a line in tools/lint/baseline.txt, which the task forbids: asked in NEEDS_OWNER.json. Stop.
