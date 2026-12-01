Implement the CBC generating-vector API and its independent rational/numpy oracle.
Keep changes within the named module, spec, tests, generator and generated data.
Start with a failing replay test, then validate both float types and no_std.
Run the declared gate and record any fixture or scope blockers here.
Read module, float API, spec checker and gate. CodeGraph has no Rust symbols; direct source reads used. Initial test targets the absent CBC API.
Initial Rust test fails with unresolved cbc_generator import, proving the base lacks the API. Added allocation-free search and spec; next generate independent data and expand replay tests.
Oracle exposed f32 ranking loss at n=1021. Ranking now recomputes f64 prefix products for f32 while preserving typed workspace and criterion. Generator regenerates both datasets.
