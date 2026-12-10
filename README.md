# ricemath-qmc

This Rust crate calculates quasi-Monte Carlo (QMC) points and point-set discrepancies for engineers and scientists.
It uses the van der Corput, Halton, Hammersley, Sobol and rank-1 lattice methods.
It also scrambles points and calculates squared L2 discrepancies.
All results are dimensionless.

- `no_std` without the default `std` feature.
- No dependencies, no allocation and no unsafe code.
- `f32` and `f64`.
- Point coordinates have the same bits on every platform.

## Install

```sh
cargo add ricemath-qmc
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-qmc = "0.1"
```

For `no_std`, use `ricemath-qmc = { version = "0.1", default-features = false }`.
The package name has hyphens. Rust code imports `ricemath_qmc`.

## Example

This example writes consecutive Halton points into your slice.
Then it calculates their centered discrepancy.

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

Put this code in a function that returns `Result<(), Error>`.
The test `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs) runs it.

## What you can calculate

- [Compute radical inverses and van der Corput sequences](docs/guide/compute-radical-inverse.md), including exact integer fractions.
- [Generate Halton and Hammersley points](docs/guide/generate-halton-and-hammersley-points.md), including leaped Halton and batches.
- [Generate Sobol points](docs/guide/generate-sobol-points.md), including fixed-point values and caller-owned cached tables.
- [Generate rank-1 lattice points](docs/guide/generate-rank-1-lattice-points.md) with Korobov vectors and Cranley–Patterson shifts.
- [Scramble quasi-Monte Carlo points](docs/guide/scramble-quasi-monte-carlo-points.md) with affine Halton digits or hash-based Owen scrambling.
- [Compute point-set discrepancy](docs/guide/compute-point-set-discrepancy.md): squared L2-star (Warnock), centered, wrap-around and mixture discrepancies.

To select a page, use the [guide index and “Which function do I need?” map](docs/guide/index.md).

## Functions

This table lists each public function that [src/lib.rs](src/lib.rs) re-exports.
All quantities are dimensionless. Indices, counts, bases, seeds and generator entries are integers.
Float coordinates are in `[0, 1)`. A fixed-point integer represents its value divided by `2^64`.
Functions that write a slice return `Result<(), Error>`. The table gives the content of the output.
Other functions that can fail return `Result<value, Error>`.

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

For the cached Sobol functions, make a table with `ricemath_qmc::sobol_table::SobolTable::<D>::new(dim)`.
It returns `Result<SobolTable<D>, Error>`. It requires `1 <= dim <= min(D, 1000)`.
The type is public in its module. The crate root does not re-export it.

Sobol uses the direction numbers of this crate, in natural index order. Coordinate zero is van der Corput.
These numbers differ from the Joe–Kuo direction numbers in other libraries. The quality in high dimensions is not tuned.
Halton scrambling uses affine permutations of digits. It does not select uniformly from all digit permutations.
For the exact definitions, see design points Q5, Q7 and Q8 in [PLAN.md](PLAN.md).

## Errors and number types

The root type `Error` is non-exhaustive. It implements `Display` and `core::error::Error`.
`Error::InvalidInput { name, reason }` identifies a domain or shape error.
`Error::LengthMismatch { name, expected, got }` identifies a slice with the wrong length.
Each function checks its input before it changes the output. For the order of the checks, see its rustdoc.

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

`mix64`, `dimension_seed`, `owen_scramble_u64`, `owen_van_der_corput`, `van_der_corput` and `unit_from_u64` cannot fail.
Discrepancy functions accept boundary coordinates, which include 1.
They have no limit on point count or dimension. Their work is proportional to `n * n * dim`.

Float functions use the sealed `Float` trait. Only `f32` and `f64` implement it.
To select the type, give a typed output slice or a type parameter such as `van_der_corput::<f32>(n)`.
Point functions truncate exact fractions toward zero. Thus coordinates stay below 1 and have platform-independent bits.
Discrepancy arithmetic uses the selected float type. Its tests use tolerances.

## Accuracy and validation

The [validation report](docs/validation-report.json) records 27,980 typed fixture rows for 25 functions.
These rows include 64 error cases. Also, 2,404 rows have route X comparisons.
Route O uses exact integer fractions for points and mpmath at 50 digits for discrepancies.
Point and integer rows agree bit for bit.
Route X uses scipy reference values where the methods match.
For the rules of this crate, route X uses independent generator calculations.
Route P checks mathematical properties in Rust tests ([PLAN.md](PLAN.md)).
Discrepancy `worst` values give the error in units of `epsilon * scale`.
They describe these fixtures only. They are not an accuracy bound for other inputs.
[tests/sobol_table.rs](tests/sobol_table.rs) checks the three cached Sobol functions separately.
The report has no separate measurements for them and no count for route P.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (`python/pyrmathqmc`, ctypes, PyPI name `pyrmathqmc`, platform wheels).
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding for C (`capi/`: static, shared and `no_std` static libraries, Rust result bits, `unsafe` only at the boundary).
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding for WebAssembly and JavaScript (`f64` and `f32`, Node and browsers).
Status: complete, not yet published.
Install the JavaScript package with `npm install @ricemath/qmc` (Node 22 or later, ES module).
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (`go/`, package `qmc`, standard library only, `float32` and `float64`).
Status: complete, not yet published.
Install: `go get ricemath.com/qmc@latest`.
See https://pkg.go.dev/ricemath.com/qmc and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`perl/`, FFI::Platypus).
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

## Citations and licence

The [specifications](spec/) record `read: none` for all citations. No source text was read for the definitions.
The literature locators are `missing`. This page claims no page or equation locator.

- Radical inverse and point sets: van der Corput (1935), Halton (1960), Hammersley (1960); leaped Halton: Kocis and Whiten (1997).
- Lattice rules: Korobov (1959), Hlawka (1962), Sloan and Joe (1994); shifts: Cranley and Patterson (1976).
- Nested uniform scrambling: Owen (1995); Sobol sequence and recurrence: Sobol (1967), Bratley and Fox (1988).
- Discrepancies: Warnock (1972), Hickernell (1998), Zhou, Fang and Ning (2013).
- SplitMix64 output step: Steele, Lea and Flood (2014).
- Validation software: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3 (BSD-3-Clause each). Scipy citations record `read: none` and reference-value use only; its source was not read. See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE).

Joe and Kuo direction numbers are not used or read. Their licence check is pending.

Licence: `MIT OR Apache-2.0`, as in [Cargo.toml](Cargo.toml). See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
