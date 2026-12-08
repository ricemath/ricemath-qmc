# ricemath-qmc

Quasi-Monte Carlo (QMC) sampling in Rust for engineers and scientists: compute dimensionless low-discrepancy points with van der Corput, Halton, Hammersley, Sobol and rank-1 lattice methods, and measure squared L2 discrepancies.

A pure Go port of every function is in `go/` (package `qmc`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
The Perl binding in `perl/` uses FFI::Platypus and the C shared library; see [docs/perl.md](docs/perl.md).

## What you can compute

- [Compute radical inverses and van der Corput sequences](docs/guide/compute-radical-inverse.md), including exact integer fractions.
- [Generate Halton and Hammersley points](docs/guide/generate-halton-and-hammersley-points.md), including leaped Halton and batches.
- [Generate Sobol points](docs/guide/generate-sobol-points.md), including fixed-point values and caller-owned cached tables.
- [Generate rank-1 lattice points](docs/guide/generate-rank-1-lattice-points.md) with Korobov vectors and Cranley–Patterson shifts.
- [Scramble quasi-Monte Carlo points](docs/guide/scramble-quasi-monte-carlo-points.md) with affine Halton digits or hash-based Owen scrambling.
- [Compute point-set discrepancy](docs/guide/compute-point-set-discrepancy.md): squared L2-star (Warnock), centered, wrap-around and mixture discrepancies.

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a task page.
The function index and input rules below describe the available API.

## Install and generate Halton points

Version 0.1.0 is ready for owner publication, as recorded in [PLAN.md](PLAN.md).
It is not published; `publish = false` remains set. Use a local checkout now:

```toml
[dependencies]
ricemath-qmc = { path = "../ricemath-qmc-rust" }
```

After owner publication, the registry dependency line will be `ricemath-qmc = "0.1.0"`.
The package name uses hyphens; Rust imports use `ricemath_qmc`.
This quick start writes consecutive Halton points into a caller slice and measures their centered discrepancy:

```rust
use ricemath_qmc::{Error, centered_discrepancy_squared, halton_points};
let dim = 2;
let mut points = [0.0_f64; 16];
halton_points(0, dim, &mut points)?;
assert!(points.iter().all(|x| (0.0..1.0).contains(x)));
let squared = centered_discrepancy_squared(&points, dim)?;
assert!(squared.is_finite());
assert!(squared >= 0.0);
assert_eq!(points.len() / dim, 8);
Ok::<(), Error>(())
```

Run this body in a function returning `Result<(), Error>`.
It is tested as `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs).

## Find a function

Every public function re-exported by [src/lib.rs](src/lib.rs) is listed here.
All quantities are dimensionless: indices, counts, bases, seeds and generator entries are integers.
Float coordinates are in `[0, 1)`; fixed-point integers represent their value divided by `2^64`.
Slice-writing functions return `Result<(), Error>`; their output is the value described below.
Other fallible functions return `Result<value, Error>`.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `radical_inverse_exact` | `(num, den)`, exact unitless fraction | `n`: index; `base`: integer radix | Reverses base digits; base at least 2. |
| `radical_inverse` | Unitless radical inverse | `n`: index; `base`: integer radix | Exact fraction truncated to `f32` or `f64`. |
| `van_der_corput` | Unitless base-2 radical inverse | `n`: index | Infallible; includes index zero. |
| `unit_from_u64` | Unitless float `x / 2^64`, truncated | `x`: fixed-point integer | Infallible; even the maximum input stays below 1. |
| `nth_prime` | Integer prime base | `j`: zero-based coordinate index | First 1000 primes, from 2 to 7919. |
| `halton_point` | Unitless coordinates in `out` | `n`: index; `out.len()`: dimension | Prime bases; point zero is the origin. |
| `halton_points` | Unitless coordinates, row by row | `start`: index; `dim`: coordinate count; `out`: slice | Consecutive points; empty output allowed. |
| `hammersley_point` | Unitless coordinates in `out` | `i`: index; `n_points`: count; `out.len()`: dimension | First coordinate is `i / n_points`. |
| `scrambled_radical_inverse` | Unitless scrambled radical inverse | `n`: index; `base`: prime radix; `seed`: integer | Affine digit permutations; first 1000 prime bases only. |
| `scrambled_halton_point` | Unitless coordinates in `out` | `n`: index; `seed`: integer; `out.len()`: dimension | Per-coordinate seeds; affine digit permutations. |
| `leaped_halton_point` | Unitless coordinates in `out` | `n`: index; `leap`: positive integer; `out.len()`: dimension | Halton at `n * leap`; denominator bounds apply. |
| `lattice_point` | Unitless coordinates in `out` | `n`: index; `n_points`: count; `generator`: integer vector | Rank-1 rule; index has period `n_points`. |
| `korobov_generator` | Integer residues in `out` | `a`: integer multiplier; `n_points`: modulus/count | Powers of `a` modulo `n_points`; empty output allowed. |
| `shifted_lattice_point` | Unitless shifted coordinates in `out` | Lattice inputs; `shift`: unitless coordinate offsets | Shifts quantized down to multiples of `2^-64`, then added modulo 1. |
| `mix64` | Mixed 64-bit integer | `x`: integer | SplitMix64 output step; not a cryptographic hash. |
| `dimension_seed` | 64-bit integer seed | `seed`: integer; `j`: coordinate index | Infallible coordinate seed derivation. |
| `owen_scramble_u64` | Scrambled fixed-point integer | `x`: fixed-point integer; `seed`: integer | Infallible hash-based nested uniform scrambling. |
| `owen_van_der_corput` | Unitless scrambled base-2 radical inverse | `n`: index; `seed`: integer | Infallible; nested uniform scrambling. |
| `sobol_point_u64` | Fixed-point integers in `out` | `n`: index; `out.len()`: dimension | Natural index order; crate-defined direction numbers. |
| `sobol_point` | Unitless coordinates in `out` | `n`: index; `out.len()`: dimension | Truncated floats from the fixed-point Sobol values. |
| `sobol_point_u64_with` | Fixed-point integers in `out` | `table`: cached directions; `n`: index; `out`: slice | Nonempty coordinate prefix of the table. |
| `sobol_point_with` | Unitless coordinates in `out` | `table`: cached directions; `n`: index; `out`: slice | Same natural-order values as `sobol_point`. |
| `sobol_points_with` | Unitless coordinates, row by row | `table`: cached directions; `start`: index; `count`: points | Output length must equal `count * table dimension`. |
| `owen_sobol_point` | Unitless scrambled coordinates in `out` | `n`: index; `seed`: integer; `out.len()`: dimension | Per-coordinate hash-based Owen scrambling. |
| `l2_star_discrepancy_squared` | Squared L2-star discrepancy (unitless) | `points`: unitless coordinates; `dim`: coordinate count | Warnock formula; returns the square. |
| `centered_discrepancy_squared` | Squared centered L2 discrepancy (unitless) | `points`: unitless coordinates; `dim`: coordinate count | Hickernell centered discrepancy. |
| `wrap_around_discrepancy_squared` | Squared wrap-around L2 discrepancy (unitless) | `points`: unitless coordinates; `dim`: coordinate count | Hickernell periodic discrepancy. |
| `mixture_discrepancy_squared` | Squared mixture discrepancy (unitless) | `points`: unitless coordinates; `dim`: coordinate count | Zhou, Fang and Ning mixture discrepancy. |

For cached Sobol functions, construct `ricemath_qmc::sobol_table::SobolTable::<D>::new(dim)`.
It returns `Result<SobolTable<D>, Error>` and requires `1 <= dim <= min(D, 1000)`.
The type is public in its module; it is not re-exported at the crate root.

Sobol uses this crate's own direction numbers, in natural index order, with van der Corput as coordinate zero.
The numbers differ from Joe–Kuo direction numbers used by other libraries; high-dimensional quality is not tuned.
Halton scrambling uses affine permutations of digits, not a uniform choice among all digit permutations.
See [PLAN.md](PLAN.md) design points Q5, Q7 and Q8 for the exact definitions.

## Handle errors and choose float or no_std use

The non-exhaustive root type `Error` implements `Display` and `core::error::Error`.
`Error::InvalidInput { name, reason }` identifies a domain or shape error.
`Error::LengthMismatch { name, expected, got }` identifies a required slice length mismatch.
The input checks run before output mutation. See each function's rustdoc for check order.

| Functions | Rejected input and error |
|---|---|
| `radical_inverse`, `radical_inverse_exact` | `InvalidInput` for `base < 2`. |
| `nth_prime` | `InvalidInput` for `j >= MAX_DIMENSION` (1000). |
| Halton single points, Hammersley, Sobol single points, Owen Sobol | `InvalidInput` for output dimension outside 1–1000. |
| `scrambled_radical_inverse` | `InvalidInput` for a base outside the first 1000 primes. |
| `leaped_halton_point` | Also `InvalidInput` for zero leap or a product whose coordinate denominator exceeds `base * 2^64`; some products above `u64::MAX` are accepted. |
| `halton_points` | `InvalidInput` for dimension outside 1–1000, incomplete rows, or last-index overflow; empty output is valid. |
| `hammersley_point` | Also `InvalidInput` for zero `n_points` or `i >= n_points`. |
| `lattice_point`, `shifted_lattice_point` | `InvalidInput` for zero count or empty output; `LengthMismatch` for generator length. |
| `korobov_generator` | `InvalidInput` for zero count; empty output is valid. |
| `shifted_lattice_point` | Also `LengthMismatch` for shift length; `InvalidInput` for nonfinite shifts or shifts outside `[0, 1)`. |
| `sobol_point_u64_with`, `sobol_point_with` | `InvalidInput` for empty output or dimension above the table's active dimension. |
| `sobol_points_with` | `InvalidInput` for `count * dim` overflow or last-index overflow; `LengthMismatch` for output length. Zero count is valid. |
| All four discrepancy functions | `InvalidInput` for zero dimension, empty/incomplete rows, nonfinite coordinates or coordinates outside `[0, 1]`. |

`mix64`, `dimension_seed`, `owen_scramble_u64`, `owen_van_der_corput`, `van_der_corput` and `unit_from_u64` are infallible.
Discrepancies accept boundary coordinates including 1, have no point-count or dimension cap, and do work proportional to `n * n * dim`.

Float functions use the sealed `Float` trait, implemented only for `f32` and `f64`.
Choose a typed output slice or a type parameter such as `van_der_corput::<f32>(n)`.
Point coordinates truncate exact fractions toward zero, so they stay below 1 and have platform-independent bits.
Discrepancy arithmetic runs in the selected float type and uses tolerances.
The crate has no dependencies, allocation or unsafe code.
Disable the default `std` feature for `no_std`: `ricemath-qmc = { path = "../ricemath-qmc-rust", default-features = false }`.

## Understand accuracy and validation

The [validation report](docs/validation-report.json) records 27,980 typed fixture rows for 25 functions, including 64 error cases; 2,404 rows also have route X comparisons.
Route O uses exact integer fractions for points and mpmath at 50 digits for discrepancies; point and integer rows agree bit for bit.
Route X uses scipy reference values where methods match, or independent generator calculations for this crate's rules; route P checks mathematical properties in Rust tests ([PLAN.md](PLAN.md)).
Discrepancy `worst` values measure error in units of `epsilon * scale`; they describe these fixtures, not an accuracy bound for arbitrary inputs.
The three cached Sobol functions have separate checks in [tests/sobol_table.rs](tests/sobol_table.rs) and no separate report measurements; route P has no count in the report.

## Citations and licence

The [specifications](spec/) record `read: none` for all citations: no source text was read for the definitions.
The literature locators are recorded as `missing`; no page or equation locator is claimed here.

- Radical inverse and point sets: van der Corput (1935), Halton (1960), Hammersley (1960); leaped Halton: Kocis and Whiten (1997).
- Lattice rules: Korobov (1959), Hlawka (1962), Sloan and Joe (1994); shifts: Cranley and Patterson (1976).
- Nested uniform scrambling: Owen (1995); Sobol sequence and recurrence: Sobol (1967), Bratley and Fox (1988).
- Discrepancies: Warnock (1972), Hickernell (1998), Zhou, Fang and Ning (2013).
- SplitMix64 output step: Steele, Lea and Flood (2014).
- Validation software: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3 (BSD-3-Clause each). Scipy citations record `read: none` and reference-value use only; its source was not read. See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE).

Joe and Kuo direction numbers are not used or read; their licence check is pending.

## C library

The C library `capi/` exposes every function with the bits of the Rust result as static and shared libraries, and as a `no_std` static library.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The private JavaScript package wraps the WebAssembly module with f64 and f32 calls for Node and browsers.
It is not published; see [docs/wasm.md](docs/wasm.md) for building, calling and running the checked example.

## Python

The Python package `python/pyrmathqmc` calls the C library through ctypes.
It is not published yet; the PyPI package name is `pyrmathqmc` (platform wheels); see [docs/python.md](docs/python.md).

## Licence

Licence: `MIT OR Apache-2.0`, as in [Cargo.toml](Cargo.toml); see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
