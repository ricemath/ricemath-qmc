# QMC-SVERIF-FIX-R3-2-BOUNDARY-GRIDS worker notes
Plan: extend tools/sverif/fresh_points.py with D3.x boundary grids (D3.5 extreme indices as route O rows,
D3.8 lattice moduli), regenerate the TSV with python3 -I, replay in tests/sverif.rs, and add Rust grid tests for
the error/special-value grids (D3.1-3, D3.9-14). Update docs/sverif/report.md; name what cannot be generated.
Failing points get #[ignore] tests with finding id, no fix. Keep tools/gate.sh green.
