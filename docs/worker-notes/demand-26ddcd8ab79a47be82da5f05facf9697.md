Plan: the gate failure on src/lattice.rs is the fn-docs lint (tools/lint/check_fn_docs.py): cbc_generator lacked # Usage and # See also.
Done: added both sections to cbc_generator in src/lattice.rs. No cargo on this machine, so cargo tests were not run.
Left alone: discrepancy.rs has the same lint gap in star_discrepancy_1d/2d; it belongs to another row.
