# ricemath-qmc

Quasi-Monte Carlo point sets in Rust for `f32` and `f64`: the radical inverse, the van der Corput sequence,
Halton points (plain, leaped and scrambled), Hammersley points, rank-1 lattice rules with the Korobov vector
and a shift, Sobol points, nested uniform scrambling in base 2, and the squares of the L2-star, centered,
wrap-around and mixture discrepancies. `no_std`, no allocation (points go into caller slices), no unsafe code,
no dependency.

Each coordinate is computed as an exact fraction of integers and then truncated to the float type (the largest
value that is not above the exact value). So each coordinate is in `[0, 1)`, never 1, and each result is the
same bits on every platform.

## Status: release 0.1 ready for the owner

All release 0.1 rows are done. Version 0.1.0 is ready for the owner to publish using the
[release checklist](docs/release-checklist-0.1.md). Nothing is on crates.io yet;
the crate keeps `publish = false`.

Every point function is checked bit for bit against an exact oracle (Python integers) that a second
independent calculation confirms, against `scipy.stats.qmc` where scipy has the same point set, and by
properties (stratification, the net property of Sobol points). The discrepancies are checked against mpmath
at 50 digits, exact rational arithmetic and `scipy.stats.qmc.discrepancy`.

The Sobol points of release 0.1 use direction numbers that this crate makes itself from the primitive
polynomials over GF(2) and a stated rule. They are NOT the direction numbers of Joe and Kuo, so they differ
from the Sobol points of other libraries (except in the first coordinate).

```rust
use ricemath_qmc::sobol_point;

let mut p = [0.0_f64; 3];
sobol_point(1, &mut p).unwrap(); // the Sobol point of index 1 in dimension 3
assert_eq!(p[0], 0.5);
```

## Functions

The 25 functions measured in [the validation report](docs/validation-report.json) are below.
For float point functions, N is the number of rows **per type**, for both `f64` and `f32`;
integer functions have one set of N rows. Counts include error cases, which check rejection
rather than numeric agreement. Discrepancies show the largest route O error per type in
units of `eps * scale`, where scale is the fixture's discrepancy scale. These are measured
fixture results, not a bound for all inputs. Summaries and ranges follow `spec/*.yaml`.

| Function | What it gives | Stated range | Measured agreement |
|---|---|---|---|
| `halton_points` | consecutive Halton points written row by row into one slice | dimension 1–1000; slice length multiple of dimension; last index fits u64 | bit for bit, 52 rows |
| `hammersley_point` | point i of the Hammersley set of N points | dimension 1–1000; N ≥ 1; i < N | bit for bit, 94 rows |
| `l2_star_discrepancy_squared` | the square of the L2-star discrepancy (Warnock formula) | dimension ≥ 1; nonempty complete rows; coordinates in [0, 1]; work n² × dimension | f64: 16.4; f32: 43.83 eps × scale |
| `centered_discrepancy_squared` | the square of the centered L2 discrepancy | dimension ≥ 1; nonempty complete rows; coordinates in [0, 1]; work n² × dimension | f64: 2.456; f32: 54.37 eps × scale |
| `wrap_around_discrepancy_squared` | the square of the wrap-around L2 discrepancy | dimension ≥ 1; nonempty complete rows; coordinates in [0, 1]; work n² × dimension | f64: 147.8; f32: 40.18 eps × scale |
| `mixture_discrepancy_squared` | the square of the mixture discrepancy | dimension ≥ 1; nonempty complete rows; coordinates in [0, 1]; work n² × dimension | f64: 83.25; f32: 12.89 eps × scale |
| `nth_prime` | the prime of index j (the base of Halton coordinate j) | 0 ≤ j < 1000 | bit for bit, 7 rows |
| `halton_point` | the Halton point of index n in dimension out.len() (bases: the first primes) | dimension 1–1000; every u64 index; point 0 is origin | bit for bit, 4962 rows |
| `mix64` | the 64-bit mixer of the scrambling functions (the output step of SplitMix64) | every u64; a bijection; not a cryptographic hash | bit for bit, 6 rows |
| `dimension_seed` | the seed of coordinate j of a scrambled point | every seed and every j | bit for bit, 9 rows |
| `lattice_point` | the point n of a rank-1 lattice rule with N points and a generating vector | N ≥ 1; nonempty output; generator length matches; every u64 index (period N) | bit for bit, 124 rows |
| `korobov_generator` | the Korobov generating vector (1, a, a^2, ...) modulo N | N ≥ 1; every a; empty output allowed | bit for bit, 24 rows |
| `shifted_lattice_point` | the point n of a rank-1 lattice rule with a shift modulo 1 | lattice_point checks; matching finite shifts in [0, 1) | bit for bit, 90 rows |
| `owen_scramble_u64` | nested uniform scrambling of a 64-bit fixed-point value | every x and seed; a bijection of u64 | bit for bit, 36 rows |
| `owen_van_der_corput` | the van der Corput sequence with nested uniform scrambling | every n and seed; the result is in [0, 1) | bit for bit, 90 rows |
| `owen_sobol_point` | the Sobol point of index n with nested uniform scrambling of each coordinate | dimension 1–1000; every index and seed | bit for bit, 1142 rows |
| `scrambled_radical_inverse` | the radical inverse with a random affine permutation of each digit | base among first 1000 primes; every index and seed | bit for bit, 364 rows |
| `scrambled_halton_point` | the scrambled Halton point with a random affine permutation of each digit | dimension 1–1000; coordinate j uses dimension_seed(seed, j) | bit for bit, 1282 rows |
| `leaped_halton_point` | the Halton point of index n * leap | dimension 1–1000; leap ≥ 1; n × leap fits u64 | bit for bit, 192 rows |
| `radical_inverse_exact` | the radical inverse of n in a base as an exact fraction (num, den), den = base^(number of digits of n) | base ≥ 2; every u64 index; denominator < base × 2^64 | bit for bit, 602 rows |
| `radical_inverse` | the radical inverse of n in a base, truncated to the type | base ≥ 2; every u64 index; result in [0, 1) | bit for bit, 302 rows |
| `van_der_corput` | the van der Corput sequence (base 2) | every u64; the result is in [0, 1), also for u64::MAX | bit for bit, 30 rows |
| `unit_from_u64` | the conversion of a 64-bit fixed-point value | every u64; the result is in [0, 1), also for u64::MAX | bit for bit, 13 rows |
| `sobol_point_u64` | the Sobol point of index n as 64-bit fixed-point values (direction numbers of this crate) | dimension 1–1000; every u64 index | bit for bit, 3242 rows |
| `sobol_point` | the Sobol point of index n, truncated to the type | dimension 1–1000; every u64 index; result in [0, 1) | bit for bit, 3242 rows |

The checkout also provides `SobolTable::new`, `sobol_point_u64_with`, `sobol_point_with`
and `sobol_points_with` for caller-owned cached directions and batches. Their checks are in
`tests/sobol_table.rs`; the report above has no separate measurements for these APIs.
See `spec/sobol_table.yaml` for their ranges.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
