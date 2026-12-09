# Notes demand-7180e01f
- Plan: move the two retired macOS runners in wheels.yml and docs/python-wheels.md to the current runners.
- Add a retired-runner check to .github/workflows/gate-prerequisites.mjs (runs in gate) with tests.
- Done: wheels.yml, docs, check + 4 tests; node --test 49/49 pass; --check-workflows passes.
- Gate run in progress (Go cross builds slow); verify GATE GREEN.
