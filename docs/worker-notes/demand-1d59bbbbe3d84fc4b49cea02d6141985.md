# Worker notes: QMC-OWEN-SCRAMBLED-SOBOL

- Plan: write tests/owen_sobol.rs first (replay + route P), see it fail, then write owen_sobol_point per the module doc, set spec status, run tools/gate.sh.
- Why: the stub module src/owen_sobol.rs has no function yet; fixtures already exist.
- Tests written; tools/gate.sh failed as expected (unresolved import owen_sobol_point). Direct cargo call needed approval (not retried); mw-test cannot find cargo; using gate.sh.
- Function written; next: spec status, then gate.
