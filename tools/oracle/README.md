# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `oracle.py` | The definitions of `PLAN.md` (design points Q2 to Q9) in exact Python integers: the truncation rule, `mix64`, the primes, the radical inverse, the scrambled radical inverse, the lattice points and the shift, the nested scrambling, the primitive polynomials and the Sobol direction numbers, the Hammersley points. The discrepancies in mpmath (route O) and in exact rational arithmetic (route S), and the L2-star discrepancy as an integral of the local discrepancy. |
| `gen_fixtures.py` | Writes `points.tsv`, `points_f32.tsv`, `integers.tsv`, `cases.tsv`, `sets.tsv`, `discrepancy.tsv`, `discrepancy_f32.tsv`, `src/generated/primes.rs`, `src/generated/sobol.rs` and `MANIFEST`. It stops when a route S calculation differs from route O, when scipy differs from a discrepancy by more than `1e-9` of the scale, or when a property (stratification, the net property of Sobol points with and without scrambling) fails. It holds the float mirror of the discrepancy method that sets the tolerance factors. |

Run from the repository root (about 30 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `oracle.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until the
generator is run again. Function rows do not run it and do not edit this directory.

Use `--density K` (a positive integer, default 1) to retain the original inputs and add samples between them, saturating finite integer domains.
For K > 1, `--out DIR` is required and must be separate from `tests/fixtures/` and source directories; for example, `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out target/dense-fixtures` writes density-labelled fixtures without changing the generated Rust tables.
