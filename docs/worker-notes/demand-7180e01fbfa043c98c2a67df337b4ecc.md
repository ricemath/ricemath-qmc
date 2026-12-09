# Notes demand-7180e01f
- Plan: move the two retired macOS runners in wheels.yml and docs/python-wheels.md to the current runners.
- Add a retired-runner check to .github/workflows/gate-prerequisites.mjs (runs in gate) with tests.
- Done: wheels.yml, docs, check + 4 tests; node --test 49/49 pass; --check-workflows passes.
- Gate run in progress (Go cross builds slow); verify GATE GREEN.
- 2026-12-09T00:44:33Z launcher: no commit for 60 s; 725 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-7180e01fbfa043c98c2a67df337b4ecc.md.
- 2026-12-09T00:45:34Z launcher: no commit for 60 s; 786 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-7180e01fbfa043c98c2a67df337b4ecc.md.
- 2026-12-09T00:46:34Z launcher: no commit for 60 s; 846 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-7180e01fbfa043c98c2a67df337b4ecc.md.
- 2026-12-09T00:48:06Z launcher: no commit for 60 s; 938 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-7180e01fbfa043c98c2a67df337b4ecc.md, python/pyrmathqmc/_lib/libricemath_qmc_capi.so.
- 2026-12-09T00:49:07Z launcher: no commit for 60 s; 999 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-7180e01fbfa043c98c2a67df337b4ecc.md, python/pyrmathqmc/_lib/libricemath_qmc_capi.so.
