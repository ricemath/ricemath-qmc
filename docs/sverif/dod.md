SVERIF definitions of done, written from the inputs only, 2026-12-06, base 04f11f5407f4

## Input limits

Read: PLAN.md (section "Scope of release 0.1", design points Q1 to Q11, items not in 0.1), all 33 files of spec/,
PROVENANCE.md, `pub use` and `pub fn` lines of src/ and src/lib.rs, the C header, and the exported names of wasm/,
go/, go/cgo/ and python/. Not read: function bodies, tests/, capi/tests/, go/*_test.go, python tests, tools/oracle/.
No test was run.

SKIPPED: scipy 1.16.3 (`scipy.stats.qmc`) is not installed on this machine and no download was tried. The upstream
module names below (Sobol, Halton, LatinHypercube, MultivariateNormalQMC, MultinomialQMC, PoissonDisk,
QMCEngine, discrepancy, update_discrepancy, scale, geometric_discrepancy, van_der_corput) are taken from the
public documentation names as known to the writer, not from a source at the pinned version; SVERIF-2 must confirm
the list with the installed package. Joe-Kuo direction numbers are not used and not read (AGENTS.md).

Routes: O = exact oracle (Python integers, mpmath 50 digits), X = scipy, P = property. "Fresh point" means a point
that is not in tests/fixtures/ or tests/data/, drawn by SVERIF-2 with the oracle generators in tools/oracle.

## Statements

| id | statement | input | how SVERIF-2 checks it |
|---|---|---|---|
| D1.1 | Each function of the PLAN.md scope list exists: radical_inverse, van_der_corput, halton_point, scrambled_halton_point, leaped_halton_point, hammersley_point, halton_points, lattice_point, korobov_generator, shifted_lattice_point, owen_scramble_u64, owen_van_der_corput, sobol_point_u64, sobol_point, owen_sobol_point, the four `_squared` discrepancies | PLAN.md lines 8-24 | `grep -rn 'pub fn <name>' src/` for each name; yes if one hit each |
| D1.2 | Each function named in spec/*.yaml `functions` exists with the spec signature, generic over `T: Float` (f32 and f64) where the spec says so (33 files, about 50 functions) | spec `functions`, `signatures` | script: parse the YAML, grep `pub fn` in src/, compare the signature text |
| D1.3 | The helper functions radical_inverse_exact, unit_from_u64, nth_prime, mix64, dimension_seed and the constant MAX_DIMENSION = 1000 exist | PLAN.md Q1-Q4; spec/mix64, dimension_seed, nth_prime | grep; `MAX_DIMENSION == 1000` by a doc test or a read |
| D1.4 | The type `Error` has the variants InvalidInput { name, reason } and LengthMismatch { name, expected, got }, is `#[non_exhaustive]`, has `Display` and `core::error::Error` | PLAN.md Q10 | grep src/error.rs |
| D1.5 | The sealed trait `Float` is implemented for f32 and f64 only, and `SobolTable<const D: usize>` with `new(dim)` exists | PLAN.md Q1; spec/sobol_table | grep; compile a probe that `impl Float for f16`-like foreign type fails |
| D1.6 | Beyond the PLAN.md scope the crate has these spec rows: cbc_generator, lattice_criterion, embedded_lattice_point(_u64), interlaced_sobol_point(_u64), digital_shift_sobol_point, lms_sobol_point(_u64), permuted_radical_inverse, permuted_halton_point, star_discrepancy_1d and 2d, symmetric and unanchored, weighted L2-star and centered. PLAN.md lists CBC, embedded lattice, interlacing and the star discrepancy as "later, not in 0.1"; a statement that they are present is a doc finding, not a code finding | PLAN.md "Later" paragraph; spec files | report as a doc finding if PLAN.md is not updated |
| D1.7 | Upstream scipy.stats.qmc `Halton`, `Sobol`, `van_der_corput`, `discrepancy` are in scope (Halton, Sobol, van_der_corput, discrepancy kinds L2-star, CD, WD, MD) | PLAN.md scope; STAT-2 shelf row | each has a crate function (D1.1) |
| D1.8 | Upstream `LatinHypercube`, `PoissonDisk` are excluded: Latin hypercube belongs to ricemath-sampling (STAT-3) | PLAN.md "Later" paragraph | read the sentence; yes if present |
| D1.9 | Upstream `MultivariateNormalQMC`, `MultinomialQMC`, `QMCEngine`, `scale`, `update_discrepancy`, `geometric_discrepancy` are in neither the scope nor the exclusion list of PLAN.md: SVERIF-2 reports each as "in neither" (a random number generator interface is excluded; the rest is not named) | PLAN.md "Later" paragraph | grep PLAN.md for each name; no hit means finding |
| D1.10 | Joe-Kuo direction numbers are excluded with the reason "licence not checked" and Sobol uses the crate's own numbers | PLAN.md adjustment 2, Q8; PROVENANCE.md | read; no Joe-Kuo table in src/generated/ |
| D1.11 | No `todo!`, `unimplemented!`, `unreachable!` stub, "not implemented" error text or `status: planned` remains | spec `status` | `grep -rn 'todo!\|unimplemented!' src/`; `grep -L 'status: implemented' spec/*.yaml` gives no file |
| D1.12 | Each function of src/ marked `pub` in a module is reachable from the crate (root re-export or public module path); the root re-exports only the seed subset, so the others need `ricemath_qmc::<module>::<name>` | PLAN.md Q11; src/lib.rs 94-108 | compile a probe that calls each function by its documented path |
| D2.1 | radical_inverse(n, b) equals the exact fraction truncated to the type, bit for bit, at 50 fresh points per type with b in {2, 3, 7, 7919, 65521, 4294967291} and n near 2^32, 2^53, 2^64-1 | PLAN.md Q2, Q4; spec/radical_inverse | route O, ulps 0 |
| D2.2 | van_der_corput(n) = reverse_bits(n) / 2^64 truncated; equals scipy van_der_corput within 1 ulp for n < 2^20 | Q4; spec/van_der_corput | routes O and X |
| D2.3 | halton_point(n) coordinate j uses nth_prime(j); coordinates 0..999 agree with route O for 20 fresh n per type; point 0 is the origin | Q4; spec/halton | route O, ulps 0; route X for 100 points with scrambling off |
| D2.4 | scrambled_halton_point follows Q5 (J digit positions, affine map a d + c mod b, seed dimension_seed(seed, j)); 20 fresh (n, seed) points agree with a full permutation table | Q5; spec/scrambled_halton | route O/S, ulps 0 |
| D2.5 | leaped_halton_point(n, leap) equals halton_point(n * leap) for fresh n, leap | spec/leaped_halton | route O |
| D2.6 | hammersley_point(i, N): coordinate 0 is i / N truncated, the rest are Halton coordinates 0..dim-2 of bases 2, 3, ... (as the spec states) | spec/hammersley | route O |
| D2.7 | halton_points writes rows start..start+rows-1, each row equal to halton_point | spec/halton_points | property over 20 fresh (start, dim) |
| D2.8 | lattice_point follows x_j = ((n mod N)(g_j mod N) mod N) / N with u128 products, including N = 2^64 - 59 and g near 2^64 | Q6; spec/lattice | route O, ulps 0 |
| D2.9 | korobov_generator gives g_j = a^j mod N, g_0 = 1 | Q6; spec/korobov | integer pow-mod oracle |
| D2.10 | shifted_lattice_point equals frac(n g / N + floor(shift 2^64) / 2^64) exactly; shifts near 1 and below 2^-64 | Q6; spec/shifted_lattice | route O, ulps 0 |
| D2.11 | mix64 is the SplitMix64 output step and dimension_seed(seed, j) = mix64(seed ^ mix64(j + 1)) | Q3; spec/mix64, dimension_seed | 100 fresh u64 against the Python integer formula |
| D2.12 | owen_scramble_u64 flips bit j when mix64(seed ^ mix64(prefix_j | 1 << j)) >> 63 is 1; owen_van_der_corput(n, seed) is unit_from_u64 of the scrambled reversed bits | Q7; spec/owen_scramble, owen_van_der_corput | 100 fresh (x, seed), numpy uint64 route S |
| D2.13 | sobol_point_u64 uses the Q8 direction numbers (primitive polynomial order, m_k hash rule); coordinates 0..999 for 20 fresh n agree with the generator's Gray-code route | Q8; spec/sobol_u64 | route O/S, exact |
| D2.14 | sobol_point equals sobol_point_u64 converted by the truncation rule; coordinate 0 equals van_der_corput in Gray-code order (scipy Sobol d=1, scramble off) | Q8; spec/sobol | routes O and X |
| D2.15 | owen_sobol_point equals owen_scramble_u64 applied per coordinate with dimension_seed(seed, j) to sobol_point_u64 | spec/owen_sobol | route S |
| D2.16 | The four discrepancy functions follow D^2 = t1 - c1 s1 / n + s2 / n^2 with t1 = 1/3, 13/12, -(4/3), 19/12; 20 fresh sets (n 1..60, dim 1..8) agree with mpmath at 50 digits within the spec bound k eps scale | Q9; spec/*_discrepancy | route O with the spec tolerance |
| D2.17 | The four squares agree with scipy.stats.qmc.discrepancy (squared for L2-star) within 1e-9 of the scale on 20 fresh sets | PROVENANCE.md; PLAN.md adjustment 5 | route X, only if scipy is installed (it is not on this machine: SKIPPED) |
| D2.18 | cbc_generator, lattice_criterion, embedded_lattice_point(_u64) agree with their oracle (gen_cbc, gen_lattice_criterion, gen_embedded_lattice) on 10 fresh inputs each, within the spec tolerance | spec/cbc_generator, lattice_criterion, embedded_lattice | fresh oracle point |
| D2.19 | interlaced_sobol_point, digital_shift_sobol_point, lms_sobol_point(_u64) agree with their oracle on 10 fresh inputs each | spec/interlaced_sobol, lms_sobol | fresh oracle point |
| D2.20 | star_discrepancy_1d/2d, symmetric, unanchored, weighted L2-star and weighted centered agree with their oracle on 10 fresh sets each | spec/star_discrepancy, symmetric_unanchored, weighted_discrepancy | fresh oracle point |
| D2.21 | permuted_radical_inverse and permuted_halton_point agree with the oracle (gen_permuted_halton) on 10 fresh inputs | spec/permuted_halton | fresh oracle point |
| D2.22 | Every point function result is the largest value of the type not above the exact fraction (never rounded up, never 1) | Q2 | for 1000 fresh points compare with the exact fraction: result <= fraction < next float |
| D3.1 | Every `range_note` end of the 33 specs is tested at both sides: the last valid value returns Ok and the first invalid value returns the named error with the named `name` | spec `range_note` | per spec, one call at each end; compare `name` |
| D3.2 | Each input check order stated in a spec is kept: when two inputs are bad, the first named in the spec is reported | spec `range_note` (e.g. embedded_lattice, hammersley) | 2 calls per spec with two bad inputs |
| D3.3 | Dimension 1, 1000 return Ok and 0, 1001 return InvalidInput name "out" or "dim" for each point function | Q10; spec/halton | table of 20+ functions |
| D3.4 | Base 2, 3, 4294967295 for radical_inverse return Ok; base 0 and 1 return InvalidInput "base"; scrambled bases not in the 1000 primes return InvalidInput | Q4, Q5, Q10 | calls |
| D3.5 | n = 0, 1, 2^32, 2^53, 2^64 - 1 return Ok in every point function that accepts every u64 | spec `range_note` | calls, compare with route O |
| D3.6 | f32: the exact value 1 - 2^-64 gives 1 - 2^-24 (not 1) | PLAN.md "Hard cases" | one call, bit compare |
| D3.7 | Subnormal results follow the same truncation rule for radical inverse in base 4294967291 | Q2 | route O, ulps 0 |
| D3.8 | Lattice N = 1 returns all zeros; N = 2^64 - 1 and 2^64 - 59 do not overflow; n >= N is reduced modulo N | Q6 | calls |
| D3.9 | Shift inputs: 0, 1 - 2^-53, below 2^-64, negative, NaN, infinity and 1 or above: the spec states which are errors; each statement of the spec is tested; no panic | spec/shifted_lattice | grid of 8 values per type, no panic, error as the spec says |
| D3.10 | Each discrepancy function with NaN, +-infinity, negative, subnormal and f::MAX coordinates returns the input error the spec names (or the stated value) for f32 and f64; no panic and no silent NaN | spec/*_discrepancy `range_note` | 6 values x 2 types x 8+ functions |
| D3.11 | Coordinates exactly 0 and 1 are accepted by the discrepancies; all points equal and a single point give the closed form | PLAN.md hard cases | closed form in exact rationals |
| D3.12 | Weights: NaN, infinity, negative and zero for the weighted functions, cbc_generator and lattice_criterion follow the spec | spec/weighted_discrepancy, cbc_generator | same grid as D3.10 |
| D3.13 | f32 overflow: a sum that is finite in f64 but above f32::MAX (n * n * dim large, large coordinates) is reported by the spec rule or computed in f64 and rounded once; no inf returned without the spec saying so | PLAN.md Q9; spec `range_note` | read spec, then a call |
| D3.14 | Sobol: dimension 1000 gives 999 primitive polynomials up to degree 13; interlaced alpha 0 and 5 return InvalidInput "alpha"; out.len() * alpha > 1000 returns InvalidInput "out" | Q8; spec/interlaced_sobol | calls |
| D3.15 | cbc_generator n = 1 and n = 2^20 + 1 return InvalidInput "n_points"; work length not n returns LengthMismatch | spec/cbc_generator | calls |
| D3.16 | embedded_lattice_point m_max 0 and 64 return InvalidInput "m_max"; out empty returns InvalidInput "out"; unequal lengths return LengthMismatch | spec/embedded_lattice | calls |
| D3.17 | hammersley_point i >= N returns InvalidInput "i"; N = 0 returns InvalidInput "n_points"; halton_points with start + rows overflow returns InvalidInput "start" | spec/hammersley, halton_points | calls |
| D3.18 | nth_prime(0) = 2, nth_prime(999) = 7919, nth_prime(1000) returns an error | Q4 | calls; compare with a sieve |
| D3.19 | Every variant of Error (InvalidInput, LengthMismatch) is reachable from a public call, and the `Display` text names the input | Q10 | one call each; print |
| D3.20 | Sobol table: SobolTable::new(0) and new(1001) return InvalidInput; a table with D smaller than the point dimension returns the spec error; n at 2^64 - 1 is accepted | spec/sobol_table | calls |
| D4.1 | Every coordinate of every point function is in [0, 1) for f32 and f64 (1000 fresh points per function) | PLAN.md Q2; spec | property |
| D4.2 | Stratification: the first b^m points of the radical inverse in base b hit each interval of width b^-m exactly once | PLAN.md Q4, route P | property for b in {2, 3, 5, 7}, m up to 6 |
| D4.3 | Sobol (t, m, s)-net property with t = sum(degree - 1), also after owen_sobol_point and lms and digital-shift variants, for s <= 4, m <= 8 | PLAN.md Q7, Q8 | property |
| D4.4 | Owen scrambling is a bijection on u64: it is injective on 2^16 random inputs for fixed seed, and the first 2^m points of owen_van_der_corput are still one per interval of width 2^-m | Q7 | property |
| D4.5 | The same seed gives the same output; changing the seed changes the output for at least 99 percent of fresh inputs; coordinates use independent seeds | Q3, Q7 | property |
| D4.6 | Coordinate 0 of halton_point, sobol_point and owen-free Sobol equals van_der_corput | route P | property over 1000 n |
| D4.7 | Lattice: the n-th point of a rank-1 rule is periodic in n with period N; the points of one period are distinct for gcd(g_j, N) = 1 | Q6 | property |
| D4.8 | Shifted lattice: shift 0 gives lattice_point; shifts add modulo 1 | Q6 | property on 100 fresh values |
| D4.9 | Leaped Halton: leap 1 equals halton_point | spec/leaped_halton | property |
| D4.10 | Discrepancy squares are invariant under permutation of the points; the centered, wrap-around and mixture ones are invariant under reflection x -> 1 - x; wrap-around is invariant under shift modulo 1 | PLAN.md route P; spec | property on 50 sets |
| D4.11 | The discrepancy squares of a good low-discrepancy set (Sobol, Halton, n = 256) are smaller than the squares of iid points of the same size, and fall as n grows | route P | one comparison with a fixed seed from the oracle |
| D4.12 | L2-star square and centered square are nonnegative for every set; wrap-around square can equal its closed form near 0 only as the spec states (t1 = -(4/3)) | spec | property, no negative value beyond the spec bound |
| D4.13 | One-dimensional closed form: for the points (2i - 1) / (2n) the L2-star square equals 1 / (12 n^2) | Warnock formula (Q9) | exact rational |
| D4.14 | Star discrepancy 1d of (2i - 1) / (2n) equals 1 / (2n); star 2d is at least the 1d value of each marginal | spec/star_discrepancy | exact rational |
| D4.15 | Weighted discrepancies with all weights 1 equal the unweighted ones; weight 0 for a coordinate removes it | spec/weighted_discrepancy | property |
| D4.16 | lattice_criterion is at least 0 and equals its closed form for dim 1, g = 1; cbc_generator output has gcd(g_j, N) = 1 and its criterion is not above that of the Korobov vector for the same N | spec/cbc_generator, lattice_criterion | property |
| D4.17 | embedded_lattice_point(i, m) points for i < 2^m form a rank-1 lattice of 2^m points; the sequence is nested in m | spec/embedded_lattice | property |
| D4.18 | Round trip: unit_from_u64(sobol_point_u64) equals sobol_point; radical_inverse_exact(n, 2) / van_der_corput agree | Q2, Q4 | property |
| D4.19 | Closure: for a fixed set the batch function halton_points(start, dim) equals dim-wise concatenation of halton_point; sobol_points_with equals repeated sobol_point_with | spec/halton_points, sobol_table | property |
| D4.20 | The result is the same for the same inputs on every platform (no libm, no dependency): the Cargo.toml has no [dependencies] | PLAN.md adjustment 1 | read Cargo.toml |
| D5.1 | C (capi/include/ricemath_qmc.h) declares 86 `rm_qmc_*` names; each public Rust function of D1.1-D1.6 has a C function for f32 and f64 where generic, or SVERIF-2 lists the missing ones | capi header; spec | script: names of the header against the spec list |
| D5.2 | C maps every Error variant: RM_QMC_INVALID_INPUT 1, RM_QMC_LENGTH_MISMATCH 2, and also OK 0, NULL_POINTER 3, PANIC 4, UNKNOWN_ERROR 5 (for the non_exhaustive case); the detail name and expected values are readable | header lines 20-26 | one C call per code; compare |
| D5.3 | C replays the fixtures within the route tolerance (ulps 0 for points; the stated k for discrepancies) | AGENTS.md section 2.5 | run the C replay tool of capi/ on tests/fixtures/ |
| D5.4 | wasm (wasm/src/lib.rs, wasm/js/qmc.js, qmc.d.ts) exposes every function of the Rust list through `call(function, args, out)` and the JS wrappers, and maps both error variants to a JS error with the name | wasm/ names | list of the exports against the spec list; node script |
| D5.5 | wasm replays the fixtures within tolerance for f32 and f64 | AGENTS.md section 2.5 | node script on tests/fixtures/ |
| D5.6 | Go pure (go/*.go; exported names in discrepancy.go, discrepancy_periodic.go, halton.go, hash.go, lattice.go, owen.go, owen_sobol.go, permuted.go, radical.go, sobol.go, sobol_table.go) exposes every public function and maps errors in errors.go | go/ names | `grep -n '^func [A-Z]' go/*.go` against the spec list |
| D5.7 | Go cgo (go/cgo/qmccgo.go) exposes every public function and maps the six C codes to Go errors | go/cgo | grep; one call per code |
| D5.8 | Go pure and Go cgo replay the fixtures within tolerance and agree with each other bit for bit on 100 fresh points | AGENTS.md section 2.5 | `go test` is run by SVERIF-2 only |
| D5.9 | Python ctypes (python/ricemath_qmc/__init__.py `__all__`, _functions.py, _errors.py, __init__.pyi) exposes every public function, with InvalidInputError and a length error class, and a stub for each | python/ names | compare `__all__` with the spec list |
| D5.10 | Python replays the fixtures within tolerance; Python values equal the Rust values bit for bit on 100 fresh points | AGENTS.md section 2.5 | script |
| D5.11 | A binding absent from the base (pyo3, SIMD) is not a finding; SVERIF-2 lists the surfaces present and absent | task text | `ls` |
| D5.12 | Every binding rejects the same bad inputs as Rust with the same error kind (D3.3, D3.4, D3.17 sampled) | spec `range_note` | one table of 10 bad calls per binding |
| D6.1 | Every public item (functions, types, constants, error variants) has a doc comment with units or range, valid range, citation and the f32 rule | owner decision D45; spec `citations` | script over `cargo doc` output or a read of each `///` block |
| D6.2 | The doc of each function says which f32 rule it uses: formulas with published f64 coefficients compute in f64 and round once, general algorithms use the caller's type | decision D45 | grep for the rule words in each doc |
| D6.3 | Each public function has one example that compiles and passes (`cargo test --doc` lists one doctest per function) | task text D6 | `cargo test --doc` count against the function count |
| D6.4 | The docs of the Sobol functions say that the direction numbers are the crate's own and not tuned in high dimension | PLAN.md adjustment 2 | grep |
| D6.5 | Every spec has `citations` with `read:` fields that match PROVENANCE.md, and no citation locator is written that was not read | AGENTS.md; PROVENANCE.md | compare spec `citations` with PROVENANCE.md rows |
| D6.6 | PLAN.md, README and spec statements about bindings, CBC, embedded lattices, interlacing and the star discrepancy match the code (PLAN.md still lists them as later) | PLAN.md "Later" paragraph | each mismatch is a doc finding |
| D6.7 | Code, comments and docs name no build machine, no development branch and no absolute path | AGENTS.md section 1.5 | `grep -rn '/home/\|/data/' src docs spec` has no hit |
| D7.1 | Fixtures under tests/fixtures/ and tests/data/ come from tools/oracle or upstream, and `tools/check_fixtures.py` accepts the MANIFEST hashes | AGENTS.md section 2 | run `python3 tools/check_fixtures.py` |
| D7.2 | No test builds its expected value with the crate function it checks (no route P value is used as a point reference) | AGENTS.md 2.4 | read of the tests, 1 test per function sampled |
| D7.3 | No tolerance in a test is wider than the spec bound (ulps 0 for points; k eps scale for discrepancies; the stated k) | spec `validation`; fixture headers | grep the test tolerances against the spec |
| D7.4 | No test is `#[ignore]` without a reason string, and no test is empty | task text D7 | `grep -rn '#\[ignore' tests src` |
| D7.5 | Each spec `validation` entry has a test that names it | spec `validation` | table spec to test |
| D7.6 | Mutation score is at the bar the plan states, and each surviving mutant is listed with a reason | PLAN.md status | read the mutants report, if any |
| D7.7 | The gate runs: `tools/gate.sh` exits 0 and its last line is `GATE GREEN` | AGENTS.md | run the gate |

## Grade input for SVERIF-2

Grade A: every D1, D2, D3, D4 and D7 statement passes and the only findings are doc findings. B: at most 3 failed
statements, none in D2. C: a failed D2 statement or 4 to 8 failures. D: more than 8 failures. F: the gate is not green
or a stub remains.
