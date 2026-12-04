# Changelog

## Unreleased

- Python package `python/ricemath_qmc` (ctypes over the C library, checked example, not published); see [docs/python.md](docs/python.md).

- WebAssembly module and private JavaScript wrapper with f64 and f32 calls, type declarations, fixture replay and a checked example; see [docs/wasm.md](docs/wasm.md) (not published).

- C library `capi/` (static and shared library, `no_std` static library, generated header `capi/include/ricemath_qmc.h`, every function in f64 and f32, a caller-owned Sobol table, not published).

## 0.1.0 (not yet published)

- Exact radical inverses and conversions: `radical_inverse`, `radical_inverse_exact`,
  `van_der_corput`, `unit_from_u64`.
- Halton and Hammersley points: `nth_prime`, `halton_point`, `halton_points`,
  `hammersley_point`, `scrambled_radical_inverse`, `scrambled_halton_point`,
  `leaped_halton_point`.
- Rank-1 lattice rules: `lattice_point`, `korobov_generator`, `shifted_lattice_point`.
- Scrambling and coordinate seeds: `mix64`, `dimension_seed`, `owen_scramble_u64`,
  `owen_van_der_corput`, `owen_sobol_point`.
- Sobol points with the crate's own direction numbers: `sobol_point_u64`, `sobol_point`.
  Caller-owned cached directions: `SobolTable::new`, `sobol_point_u64_with`,
  `sobol_point_with`, `sobol_points_with`.
- Squared discrepancies: `l2_star_discrepancy_squared`, `centered_discrepancy_squared`,
  `wrap_around_discrepancy_squared`, `mixture_discrepancy_squared`.
- Sealed `Float` trait for f32 and f64, `Error`, exact fraction truncation, `no_std`,
  caller slices, no allocation, no unsafe code and no dependencies.
- [Validation report](docs/validation-report.json): exact oracle agreement for point and
  integer functions, and measured route O discrepancy errors for f64 and f32. The gate
  regenerates and compares the report. Independent references and properties supplement it.
- README function table and [owner release checklist](docs/release-checklist-0.1.md).
  Publishing remains disabled until the owner completes the first-publish steps.
