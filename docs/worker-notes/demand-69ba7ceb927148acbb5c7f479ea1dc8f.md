# Worker notes: demand-69ba7ceb927148acbb5c7f479ea1dc8f (QMC-FIXTURES-2-SVERIF deconflict)

Plan: resolve the merge of dev-001 into task/qmc-fixtures-2-sverif-20261207-x.
Conflicted: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv.
Merge the generator script and test by keeping both sides' intent; regenerate the TSV with the
merged script instead of hand-editing it (fixture rule: never type a fixture value).
Then run the sverif test and tools/gate.sh.

- Start: reading the conflicts.
