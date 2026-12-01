# QMC-INTERLACED-HIGHER-ORDER-SOBOL
Plan: add interlaced_sobol_point(_u64) to src/sobol.rs, generator tools/oracle/gen_interlaced.py, data, tests/interlaced_sobol.rs, spec. Tests first (they must fail), then code. Why: PLAN.md higher-order nets.
t0: read sobol.rs, oracle, gate; next write generator and test.
gen+data+test written; test fails to compile without code (expected). next sobol.rs, spec
- 2026-12-01T18:33:39Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-880542fb4e6f4df8be57acaae335c686.md, spec/interlaced_sobol.yaml, src/sobol.rs, tests/data/interlaced.tsv, tests/data/interlaced_f32.tsv, tests/interlaced_sobol.rs, tools/oracle/gen_interlaced.py.
- 2026-12-01T18:35:09Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-880542fb4e6f4df8be57acaae335c686.md, spec/interlaced_sobol.yaml, src/sobol.rs, tests/data/interlaced.tsv, tests/data/interlaced_f32.tsv, tests/interlaced_sobol.rs, tools/oracle/gen_interlaced.py.
fixed slow test (58s: rows interleaved defeated per-point cache); now no_std + gate
- 2026-12-01T18:37:40Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/worker-notes/demand-880542fb4e6f4df8be57acaae335c686.md, spec/interlaced_sobol.yaml, src/sobol.rs, tests/data/interlaced.tsv, tests/data/interlaced_f32.tsv, tests/interlaced_sobol.rs, tools/oracle/gen_interlaced.py.
tools/gate.sh GATE GREEN (12:37); default and no_std focused tests 7/7; done.
