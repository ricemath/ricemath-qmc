# QMC-SVERIF-FIX-R3-2-BOUNDARY-GRIDS worker notes
Plan: extend tools/sverif/fresh_points.py with D3.x boundary grids (D3.5 extreme indices as route O rows,
D3.8 lattice moduli), regenerate the TSV with python3 -I, replay in tests/sverif.rs, and add Rust grid tests for
the error/special-value grids (D3.1-3, D3.9-14). Update docs/sverif/report.md; name what cannot be generated.
Failing points get #[ignore] tests with finding id, no fix. Keep tools/gate.sh green.
- 2026-12-07T20:15:34Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-ac3192c9f26d4c6a80b1a2cdaa7ac519.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/build/lib.linux-x86_64-cpython-314/pyrmqmc/__init__.py, python/build/lib.linux-x86_64-cpython-314/pyrmqmc/__init__.pyi, python/build/lib.linux-x86_64-cpython-314/pyrmqmc/_errors.py, python/build/lib.linux-x86_64-cpython-314/pyrmqmc/_functions.py, python/build/lib.linux-x86_64-cpython-314/pyrmqmc/_lib/libricemath_qmc_capi.so.
