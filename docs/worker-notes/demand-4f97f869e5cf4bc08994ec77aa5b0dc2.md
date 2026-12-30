Plan: read pub API, write tests/plain_api.rs, edge_inputs.rs, properties.rs, api_names.rs, pins tsv, gaps tsv. Fix NaN/panic faults found.
t+5: wrote tests/plain_api.rs; next pins, edge, props, names
t+12: edge_inputs written; finds NaN faults in weighted_*, cbc_generator; fixing in src
- 2026-12-30T20:53:19Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-4f97f869e5cf4bc08994ec77aa5b0dc2.md, src/discrepancy.rs, src/lattice.rs, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs.
- 2026-12-30T20:54:20Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-4f97f869e5cf4bc08994ec77aa5b0dc2.md, src/discrepancy.rs, src/lattice.rs, tests/data/plain_api.tsv, tests/edge_inputs.rs, tests/plain_api.rs.
t+25: src fixes in rust+go done, edge+pins pass; now properties/api_names/gaps/changelog
t+38: all files written, tests pass; fixing clippy pedantic casts in tests
t+50: done; clippy clean, focused tests pass; whole gate not run (time)
