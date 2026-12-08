# Worker notes: demand-80d4e8ecb6f54c72a48bcc3ca0cb25f0
- Plan: resolve the README.md merge conflict with origin/dev-001, then run the gate.
- Why: the head restructured the README; the base renamed the Python package (to pyrmathqmc) and edited the old sections.
- Done: conflict resolved (kept the head layout, ported the pyrmathqmc rename into 'Other languages > Python'). Next: gate.
- Gate failed on the old name in this note; reworded, rerun. python/tests README test expects the old headings; check it next.
- 2026-12-08T18:50:02Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .git-msg/qmc-pypi-name-pyrmath.txt, .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-80d4e8ecb6f54c72a48bcc3ca0cb25f0.md, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py.
- 2026-12-08T18:51:03Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .git-msg/qmc-pypi-name-pyrmath.txt, .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-80d4e8ecb6f54c72a48bcc3ca0cb25f0.md, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyo3/tests/conftest.py.
