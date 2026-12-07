# Worker notes: demand-69ba7ceb927148acbb5c7f479ea1dc8f (QMC-FIXTURES-2-SVERIF deconflict)

Plan: resolve the merge of dev-001 into task/qmc-fixtures-2-sverif-20261207-x.
Conflicted: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Merge the generator script and test by keeping both sides' intent; regenerate the TSV with the
merged script instead of hand-editing it (fixture rule: never type a fixture value).
Then run the sverif test and tools/gate.sh.

- Start: reading the conflicts.
- sverif.rs: kept HEAD's shared_float_input helper, moved dev's D3.11 corner rule (only inner values
  in (0,1) are witnesses) into it, and kept dev's `else if !D35_INDICES.contains` branch.
- fresh_points.py: kept HEAD's --prior freshness line and added dev's Grids header line.
- Next: build dense prior tables (gen_fixtures.py --density 10 --out target/dense-fixtures), then regenerate the TSV with --prior.
- Done: dense tables built; fresh_points.tsv regenerated (5318 rows, both header lines present, first rows
  match HEAD). `cargo test --test sverif`: 40 passed. tools/gate.sh call was refused by the permission
  layer, so I did not run it. Stop: no conflict markers remain.
- 2026-12-07T21:53:27Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-69ba7ceb927148acbb5c7f479ea1dc8f.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T21:54:27Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-69ba7ceb927148acbb5c7f479ea1dc8f.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
