# QMC-INTERLACED-HIGHER-ORDER-SOBOL
Plan: add interlaced_sobol_point(_u64) to src/sobol.rs, generator tools/oracle/gen_interlaced.py, data, tests/interlaced_sobol.rs, spec. Tests first (they must fail), then code. Why: PLAN.md higher-order nets.
t0: read sobol.rs, oracle, gate; next write generator and test.
gen+data+test written; test fails to compile without code (expected). next sobol.rs, spec
