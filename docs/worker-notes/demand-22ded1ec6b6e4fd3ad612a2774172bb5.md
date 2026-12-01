Task: document the crate public API and package discovery metadata.
Plan: inspect root exports, specs, validation counts, and gate configuration.
Write README, package metadata, and matching public-API example tests.
Validate examples first, then run tools/gate.sh; keep fixture and implementation files unchanged.
Inspected root exports and report: 28 functions; report covers 25 with 27980 rows and 2404 X comparisons.
CodeGraph index contains no Rust source; using direct repository reads for API documentation.
- 2026-12-01T16:10:46Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-22ded1ec6b6e4fd3ad612a2774172bb5.md, tests/doc_examples.rs.
Added failing README index coverage test; it identified the three omitted cached Sobol exports.
Rewrote README and package metadata; added exact README example-body parity check.
Running focused examples, metadata checks, and then the complete offline gate.
Focused tests pass (3/3); TOML checks pass: descriptions 176/287 characters, 20 topics, 20 search phrases.
Full gate passed formatting, clippy, lint checks and current test suites; awaiting remaining Sobol validation and no_std stages.
Complete: tools/gate.sh ended GATE GREEN, including default/no_std tests, report equality, rustdoc, and thumbv7em-none-eabihf build.
Final: README covers all 28 root functions; example parity and metadata limits checked; planned guides remain for their assigned rows.
