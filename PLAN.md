# PLAN: ricemath-qmc

Status 2026-12-01: all rows of release 0.1 are done. Version 0.1.0 is ready for the owner;
the owner publishes. Nothing is published, and `publish = false` remains set. Plan source: the owner's
`ricemathplan` directory (domains/stat-statistics-mc.md row STAT-2; 08-owner-decisions.md;
14-citations-and-validation.md).

## Scope of release 0.1

Quasi-Monte Carlo point sets and discrepancies, for `f32` and `f64`:

- The radical inverse in any base, the van der Corput sequence, Halton points (the first 1000 primes as
  bases), Halton points with a random affine permutation of each digit (scrambled), leaped Halton points,
  Hammersley points, and many Halton points into one caller slice.
- Rank-1 lattice rules with a caller generating vector, the Korobov generating vector, and the shift modulo 1.
- Nested uniform scrambling in base 2 (the scrambling of Owen) by a hash of the leading bits.
- Sobol points in base 2 with direction numbers that this crate makes itself (NOT the numbers of Joe and Kuo),
  in dimension 1 to 1000, as 64-bit fixed-point values and as floats, and with nested uniform scrambling.
- The squares of four discrepancies: L2-star (Warnock formula), centered L2, wrap-around L2 and mixture.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; `no_std` with the default feature
`std`; no allocation (caller slices); no unsafe code; `publish = false` until the owner publishes; no
dependency on another ricemath crate (a private git dependency cannot be fetched by the offline gate).

Adjustments to the recommended scope (2026-11-30):

1. No dependency at all, also not `libm`: the crate uses only integer arithmetic and `+ - * /`, `abs` and
   comparisons of floats, which are exact or correctly rounded in IEEE 754. So the results are the same bits
   on every platform without `libm`. The owner rule "transcendental math through `libm`" has nothing to
   act on here. (Owner may change: add `libm` if a later function needs `sqrt` or `exp`.)
2. Sobol with the direction numbers of Joe and Kuo is later, not in 0.1: their data file was not read and its
   licence is not checked. It waits for a licence check by the owner. Release 0.1 has Sobol points with the
   crate's own direction numbers (design point Q8): every primitive polynomial over GF(2) in order, and initial
   numbers from the stated hash rule. They are valid Sobol points (the net property holds and is tested), but
   their quality in high dimension is not tuned. The docs say so.
3. The scrambling of the Halton digits is a random AFFINE permutation `d -> (a d + c) mod b` of each digit
   position (design point Q5), not a uniform random permutation of all `b!` permutations: it needs no table
   (a base can be 7919), no allocation, and it is fixed by the stated rule.
4. Every point function is exact: the result is the truncation of an exact fraction (design point Q2), so a
   fixture row holds the value bit for bit (tolerance 0). The tolerance of the discrepancies comes from a float
   mirror of the stated method (design point Q9).
5. The discrepancy functions return the SQUARE of the discrepancy (names end in `_squared`), for all four.
   scipy returns the square for `CD`, `WD`, `MD` and the root for `L2-star`; the fixtures square it.
6. Maximum dimension 1000 for every point function (Halton primes and Sobol table). The discrepancies have no
   size limit; their work is `n * n * dim`.

Later, not in 0.1: Sobol with the direction numbers of Joe and Kuo (licence check by the owner); the
generalized Halton permutations of the literature (no source read); a random number generator interface;
Latin hypercube sampling (it belongs to `ricemath-sampling`, STAT-3); the Python package (its own
repository), calculator pages, other languages, the platform matrix of the owner decision of 2026-11-28.

Moved out of the Later list because they are implemented, each with a spec under spec/: a uniform random
permutation of each digit (`permuted_halton`); lattice rules with searched generating vectors by
component-by-component construction (`cbc_generator`); embedded lattice sequences (`embedded_lattice`);
higher-order digital nets by interlacing (`interlaced_sobol`); the star discrepancy, the sup norm, in one and
two dimensions (`star_discrepancy`).

## Design points

| # | Point |
|---|---|
| Q1 | A sealed trait `Float`, implemented for `f32` and `f64` only: `ZERO`, `ONE`, `HALF`, `EPSILON`, `MANTISSA_DIGITS`, `LEAST_POSITION` (149 or 1074: the smallest positive value is `2^-LEAST_POSITION`), `from_u64`, `from_f64`, `to_f64`, `abs`, `is_nan`, `is_finite`, `times_pow2_neg` (multiplication by exact powers of two). No transcendental function, no dependency. |
| Q2 | Truncation. Every coordinate of a point function is an exact fraction `num / den` of integers (`0 <= num < den <= 2^128`, in `u128`). The float result is the LARGEST value of the type that is NOT ABOVE the fraction (`crate::exact::truncate_ratio`: long division bit by bit, no overflow; subnormal values follow the same rule). So a coordinate is never 1 (rounding to nearest gives 1 for `1 - 2^-64` in `f32`), and each result is fixed bit for bit. A 64-bit fixed-point value `x` is the fraction `x / 2^64` (`unit_from_u64`). |
| Q3 | The hash (module `hash`): `mix64` is the output step of SplitMix64 (`z = x + 0x9E3779B97F4A7C15; z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9; z = (z ^ (z >> 27)) * 0x94D049BB133111EB; z ^ (z >> 31)`, modulo `2^64`). The seed of coordinate `j` of a scrambled point: `dimension_seed(seed, j) = mix64(seed ^ mix64(j + 1))`. No random number generator. `mix64` is not a cryptographic hash. |
| Q4 | The radical inverse: `n = sum d_i b^i` gives `sum d_i b^-(i+1) = num / b^k`, `k` the number of digits (`radical_inverse_exact`, `(0, 1)` for `n = 0`; `den < b * 2^64`). Any base `2 <= b <= u32::MAX`. The van der Corput sequence is base 2 (`reverse_bits(n) / 2^64`). Halton coordinate `j` uses the prime `nth_prime(j)` (2, 3, 5, ..., 7919; generated table `src/generated/primes.rs`). Point 0 is the origin: no point is left out, the caller chooses the first index. Hammersley point `i` of `N`: `(i / N, Halton point of i)`. |
| Q5 | Scrambled Halton: for digit position `i = 0 .. J-1` (`J` the smallest with `b^J >= 2^64`, so the zero digits above the last digit of `n` are permuted too), `h = mix64(seed ^ mix64(i))`, `a = 1 + h mod (b - 1)` (`a = 1` for `b = 2`), `c = (h >> 32) mod b`, digit `d -> (a d + c) mod b`; `den = b^J`. The base must be one of the 1000 primes. Coordinate `j` uses `dimension_seed(seed, j)`. Leaped Halton: the Halton point of index `n * leap` (overflow is an error). |
| Q6 | Lattice rules: `x_j = ((n mod N)(g_j mod N) mod N) / N`, products in `u128`. Korobov vector: `g_j = a^j mod N`. The shift is first made `D_j = floor(shift_j 2^64)` (bits below `2^-64` are dropped), then `x_j = frac(n g_j / N + D_j / 2^64)` exactly as the fraction `(r_j 2^64 + D_j N) mod (N 2^64)` over `N 2^64`. |
| Q7 | Nested uniform scrambling in base 2 on 64-bit fixed-point values: bit `j` from the top (`j = 0 .. 63`) is flipped when `mix64(seed ^ mix64(prefix_j | 1 << j)) >> 63` is 1, `prefix_j` = the `j` leading bits of the input. Each node of the binary tree gets its own flip bit: this is a nested uniform scrambling of all 64 bits, a bijection, and it keeps the `(t, m, s)`-net property. The hash form is this crate's own rule. |
| Q8 | Sobol points: coordinate 0 has `m_k = 1`; coordinate `j >= 1` uses the `j`-th primitive polynomial over GF(2) (all primitive polynomials, by degree and then by value: `x + 1`, `x^2 + x + 1`, ...; degree up to 13 for 999 polynomials) and initial numbers `m_k = 2 (mix64((j << 8) | k) mod 2^(k-1)) + 1` for `k = 1 .. degree`; the recurrence `m_k = m_(k-s) ^ (m_(k-s) << s) ^ XOR of (a_i m_(k-i) << i)` gives `m_k` up to `k = 64`; `v_k = m_k << (64 - k)`. Point `n` (natural order, not Gray code) is the XOR of `v_k` over the set bits of `n`. The table (degree, polynomial, initial numbers) is generated into `src/generated/sobol.rs`. NOT the numbers of Joe and Kuo. |
| Q9 | Discrepancies (squares): `D^2 = t1 - c1 s1 / n + s2 / n^2` with `t1 = c^dim` (`1/3`, `13/12`, `-(4/3)` for wrap-around, `19/12`), `s1 = sum_i prod_k f(x_ik)`, `s2 = sum_i sum_j prod_k g(x_ik, x_jk)` (the formulas are in the stub docs and specs). The stated order of operations (the stub docs) is the method of the rows; the fixture bound is `k eps scale`, `scale = |t1| + |c1 s1 / n| + |s2 / n^2|`, `k` the smallest power of two at least 4 times the error of a float mirror of the stated method (numpy, same type), at least 16. The formulas were checked against `scipy.stats.qmc.discrepancy` (agreement within `1e-9 scale` for every set). |
| Q10 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` and `LengthMismatch { name, expected, got }`. Input rules, checked first, in the order of each stub doc: a dimension (`out.len()` or `dim`) is 1 to 1000 (`"out"` or `"dim"`); a base is at least 2 (`"base"`; a prime of the table for the scrambled radical inverse); `N >= 1` (`"n_points"`); `leap >= 1`; `i < N`; an index times a leap, or a first index plus a row count, must not overflow `u64`; a shift is finite and in `[0, 1)`; a discrepancy point is not NaN and in `[0, 1]` (`"points"`). A function that fails a check does not change `out`. |
| Q11 | One public module per row (`permuted`, `lattice`, `owen`, `sobol`, `owen_sobol`, `batch`, `discrepancy`, `discrepancy_periodic`), declared in the seed. A stub holds only its doc (row, signatures, spec names, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. The formulas are the definitions of
the quasi-Monte Carlo literature as written here; each spec cites the original authors with `read: none` and no
locator. No code of scipy or of another library was read or copied: scipy is a source of reference values only.

| Route | What | Where |
|---|---|---|
| O | Points: the exact fraction in Python integers (`tools/oracle/oracle.py`), then the truncation rule. Discrepancies: mpmath at 50 digits | the `o` and `exact` columns |
| S | A second calculation in the generator: the radical inverse by the digit string and by the recursion `phi(n) = (n mod b + phi(n div b)) / b`; the digit scrambling by a full permutation table (also a bijection check); the nested scrambling in numpy `uint64`; the Sobol points again in Gray-code order; the lattice points as a Fraction; the discrepancies in exact rational arithmetic with the symmetric double sum (largest difference to O: `2.6e-50` of the scale) and the L2-star discrepancy as the integral of the local discrepancy (dimension 1 and 2). The generator stops when O and S differ | the generator only |
| X | `scipy.stats.qmc`: `Halton(scramble=False)` (640 rows of each point file), `Sobol(d=1, scramble=False)` in Gray-code order (van der Corput), `discrepancy` (all 48 rows of each file); Python float formulas for the radical inverse, the lattice points and `i / N`. A coarse check | the `x` column |
| P | Properties: every coordinate in `[0, 1)`; stratification of the first `b^m` points; the `(t, m, s)`-net property of Sobol points with `t = sum (degree - 1)`, also after the nested scrambling (checked by the generator for `s <= 4`, `m <= 8`, and in the row tests); coordinate 0 of Halton and Sobol is van der Corput; invariance of the discrepancies (point order; reflection for centered and mixture; shift modulo 1 for wrap-around) | `tests/common/`, the test files |

There is no independent package with the same scrambling rules or Sobol numbers: for those functions route X
is a second implementation in the generator (numpy `uint64`), and the fixture rows are exact.

Hard cases in the fixtures: index 0; indices near `2^32`, `2^53` and `2^64 - 1`; the f32 value of `1 - 2^-64`
(truncated to `1 - 2^-24`; rounding to nearest gives 1); bases 7919, 65521 and `4294967291`; dimension 1000 for
Halton, scrambled Halton, Sobol and scrambled Sobol; a lattice with `N = 2^64 - 59` and generators near `2^64`;
shifts near 1 and below `2^-64`; discrepancy sets with points on the boundary (`0` and `1`), all points equal,
one point, dimension 20, and 256 points (wrap-around in f64 has the largest bound factor, `k = 1024`).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `src/generated/` or `tests/common/`. The point rows are
exact (the value bit for bit); the discrepancy tolerances come from the float mirror of the stated method, not
from the code of the row. If a row cannot meet a fixture row with a method that follows its stub doc, the author
does not change the fixture and writes in the commit message: the function, the fixture rows (arguments and
value), the largest measured error (for a discrepancy in units of the fixture bound), and the method used. The
owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, exact core, hash, `radical`, `halton`, oracle, fixtures, stubs, specs, gate | - |
| SCRAMBLED-AND-LEAPED-HALTON | `permuted`: 3 functions | - |
| RANK-1-LATTICE-AND-KOROBOV | `lattice`: 3 functions | - |
| OWEN-SCRAMBLING-BASE-2 | `owen`: 2 functions | - |
| SOBOL-OWN-DIRECTION-NUMBERS | `sobol`: 2 functions | - |
| HAMMERSLEY-AND-BATCH-FILL | `batch`: 2 functions | - |
| L2-STAR-AND-CENTERED-DISCREPANCY | `discrepancy`: 2 functions | - |
| WRAP-AROUND-AND-MIXTURE-DISCREPANCY | `discrepancy_periodic`: 2 functions | - |
| OWEN-SCRAMBLED-SOBOL | `owen_sobol`: 1 function | Sobol row, nested scrambling row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for every public function in f64 and f32, Sobol table, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/`, private JavaScript wrapper, types, fixture replay, docs/wasm.md and checked Node example | C library rows |
| PYTHON-1 to -4 | Python package `python/`: ctypes bindings, fixture replay, thread test, docs/python.md and checked example | C library rows |

Each function row edits only its own module file and spec files and creates its own test file, so the seven
rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove that
  the oracle values meet them and that broken values fail (`tests/replay_guard.rs`).
- The quality of the crate's own Sobol direction numbers in high dimension is not measured (only the net property
  of the first coordinates is checked). Joe-Kuo numbers wait for the owner's licence check.
- The speed is not measured. A Halton point of dimension 1000 costs about 100 000 steps of the exact core.
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not installed.
  `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
