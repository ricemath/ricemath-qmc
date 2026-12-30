# Release notes

The wheel, the npm package, the C archive and the Go module carry NOTICE with the licence texts of the crates they compile in. `tools/third_party_notices.py` writes that section and the gate checks it. The libm crate is MIT only.

A review runs only the gate steps of the languages that its change touches: a review sets `SKYBUILD_REVIEW_BASE` to the base commit and `tools/gate_scope.py` leaves out the other languages' steps. The merge gate runs every step as before.

Optional `simd` kernels use AVX2 (x86-64) or NEON (ARM64) for discrepancy batches. Results keep scalar bits.

This file lists what is new for a user. The list of functions is in [docs/pages/functions.md](docs/pages/functions.md).

## Unreleased

<!-- parts -->
- Kotlin, PHP, Swift and Visual Basic: each language has a page that says the package is in preparation and names the page to use now.
- C: the shared library no longer records a build folder; a program linked against it on macOS or Linux finds it where it is installed.

- Python: all public names have complete types; the gate requires pyright to verify 100% type completeness.

- Python: each wheel built by `wheels.yml` stages LICENSE-MIT, LICENSE-APACHE and NOTICE into `python/` before `maturin build`, and checks that each wheel holds them (`tools/python/stage_licences.sh`, `tools/python/check_wheel_licences.py`) before the upload.

- The gate and the platform runs test the crate package as a user gets it: the package is unpacked outside the repository and `cargo test` runs there with no python3, node or git. Tests of documents, lint and generators stay in the repository and are left out of the package.
- The GitHub gate runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests, not for each `task/...` branch; a new push cancels the older gate run of the same ref except on tags and release branches.
- Python: `wheels.yml` builds a source package that needs no built C library, and wheels for free-threaded Python 3.14t. Both are artifacts only and not on PyPI yet. See [python/README.md](python/README.md).
- The C release adds an archive for Windows on ARM64, and archives for `x86-64-v3` and `x86-64-v4` on Linux and Windows. The normal archives stay baseline. See [docs/c-api.md](docs/c-api.md).
- Ada adds `halton_points`, `hammersley_point`, `embedded_lattice_point`, `embedded_lattice_point_u64` and `lattice_criterion`, tested against the reference data. See [docs/ada.md](docs/ada.md).
- COBOL: the page and a replay test (`cobol/test_data.sh`) now cover 17 more functions of the C library, such as `lms_sobol_point`, `cbc_generator` and `star_discrepancy_2d`.

- Rust adds four discrepancy batch functions with scalar kernels, per-lane results, and typed length errors. `batch_kernel()` returns `"scalar"`.

- The C library, the Go module and the Perl module are in this repository. They are in no package registry. Build them from a checkout. See [docs/c-api.md](docs/c-api.md), [docs/go.md](docs/go.md) and [docs/perl.md](docs/perl.md).

- The C# binding has a NuGet package, `RiceMath.Qmc`, with the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. No C library is needed. The workflow `nuget.yml` builds and tests it; a `v*` tag publishes it. See [csharp/README.md](csharp/README.md).

## Rust crate `ricemath-qmc` and Python package `pyrmathqmc` 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## JavaScript and TypeScript package `@ricemath/qmc` 0.1.1 (2026-12-11)

- First release on npm.
- A WebAssembly module with a JavaScript wrapper. Each function works with `f64` and `f32`.
- Type declarations for TypeScript.
- See [docs/wasm.md](docs/wasm.md).

## Python package `pyrmathqmc` 0.1.1 (2026-12-13)

- First release on PyPI.
- The package calls the C library. It has the same functions as the Rust crate.
- See [docs/python.md](docs/python.md).

## Rust crate `ricemath-qmc` 0.1.1 (2026-12-08)

- Release 0.1.1 of the crate on crates.io.

## Rust crate `ricemath-qmc` 0.1.0 (2026-12-08)

- First release on crates.io.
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
- Every function works with `f32` and `f64`. The crate has no dependencies, uses no unsafe code,
  works without the standard library and does not allocate memory. Results are the same on every
  platform.
- A [validation report](docs/validation-report.json) shows how the results agree with exact reference values.
