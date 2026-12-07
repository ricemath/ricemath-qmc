# SVERIF release audit

Date: 2026-12-06. Audited base: `359013994b3bf0146ed253a6505e64246cdf5868`.
Grade: **B**, using the work packet's grading rubric; the different rubric at the end of dod.md is not used.
No numerical defect was established. B describes incomplete verification and documentation, not proof of correctness at untested inputs.
The original audited base contained the generator but neither tests/sverif.rs nor its generated TSV. The new tests preserve existing passing suites.
No implementation, spec, binding, protected fixture, oracle or shared helper was changed.

Evidence keys: G = project gate command below; S = `python3 -I tools/check_specs.py` (33 specs, 45 functions, all implemented);
L = `python3 -I tools/lint/check_fn_docs.py` (46 public functions, required sections present);
R = `cargo test --offline --locked -j 2 --test sverif`; I = same command followed by `-- --ignored`.
An existing fixture replay supports its sampled inputs only. It does not satisfy a requirement for additional fresh samples.

| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs exports all original scope functions; module replay tests compile and run in G. |
| D1.2 | yes | S checks all 45 spec functions; G compiles f32/f64 fixture consumers and signatures. |
| D1.3 | yes | src/halton.rs, hash.rs, radical.rs and lib.rs expose these helpers and MAX_DIMENSION=1000. |
| D1.4 | yes | src/error.rs has both variants, non_exhaustive, Display and core::error::Error; R reaches both. |
| D1.5 | SKIPPED | F1: sealed trait and SobolTable constructor inspected; a foreign-implementation compile-fail probe was not run. |
| D1.6 | yes | S and public module declarations expose the additional lattice, discrepancy, permutation and Sobol APIs. |
| D1.7 | yes | Recheck 2: `python3 -I` with scipy 1.16.3 lists Halton, Sobol and discrepancy (methods CD, WD, MD, L2-star) in scipy.stats.qmc, and van_der_corput in scipy.stats._qmc; each has a crate function (D1.1). |
| D1.8 | no | F3: PLAN.md explicitly excludes Latin hypercube; it does not name PoissonDisk. |
| D1.9 | yes | PLAN.md places MultivariateNormalQMC, MultinomialQMC, QMCEngine, scale, update_discrepancy and geometric_discrepancy in neither list. Upstream namespace confirmation is D1.7. |
| D1.10 | yes | PLAN.md adjustment 2 and Q8; PROVENANCE.md; src/generated/sobol.rs identifies generated own directions. |
| D1.11 | yes | Literal scan of src for todo!, unimplemented!, unreachable!, panic! and not implemented found no hits; S finds all specs implemented. |
| D1.12 | yes | src/lib.rs declares every function module public. Extensions remain reachable through module paths. |
| D2.1 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 100 radical_inverse rows/type, 50 at bases 2, 3, 7, 7919, 65521, 4294967291 just below 2^32, 2^53, 2^64-1; route O bit equality, X float digit recursion. |
| D2.2 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 van_der_corput rows/type with n < 2^12, route O bit equality and route X scipy 1.16.3 Sobol d=1 within 2 eps. |
| D2.3 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them) has 50 fresh halton_point rows/type (dim 3, O and scipy Halton X); coordinates 3..999 stay on the existing tests/halton.rs dimension-1000 replay, not fresh rows. |
| D2.4 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 scrambled_halton_point rows/type, route O and the full permutation table route. |
| D2.5 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 leaped_halton_point rows/type (leap 3) against halton_point(3n), O and X. |
| D2.6 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 hammersley_point rows/type, O and X. |
| D2.7 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 halton_points rows/type, each row equal to halton_point of the oracle, O and X. |
| D2.8 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 lattice_point rows/type with N in 97, 2^32+15, 2^64-59 and g in [2^63, 2^64), O bit equality and numpy X. |
| D2.9 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 korobov_generator rows/type against the integer pow-mod route. |
| D2.10 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them) has 50 shifted_lattice_point rows/type with random shifts in (0, 1), O and X; shifts near 1 and below 2^-64 are not in the fresh rows (existing tests/lattice.rs only). |
| D2.11 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 100 mix64 and 100 dimension_seed rows/type against the numpy integer formula. |
| D2.12 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 100 owen_scramble_u64 and 100 owen_van_der_corput rows/type against the numpy uint64 route. |
| D2.13 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them) has 50 sobol_point_u64 rows/type (dim 3) against the numpy Gray-code route; coordinates 3..999 for fresh n are not generated. |
| D2.14 | no | F3: src/sobol.rs documents natural order, explicitly not Gray order; R confirms coordinate zero equals van_der_corput(n). Fresh scipy part also unavailable (F1). |
| D2.15 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 owen_sobol_point rows/type against the numpy route S. |
| D2.16 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 sets/type per discrepancy, n 1..60 and dim 1..8 (all eight dims), mpmath 1.3.0 at 50 digits asserted by the generator; replay within 1024 eps 4^dim. |
| D2.17 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): scipy 1.16.3 installed at generation; the generator asserts each of the 50 sets/type within 1024 2^-52 4^dim of the exact value (tighter than 1e-9 of the scale). The gate does not rerun scipy. |
| D2.18 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 rows/type each of cbc_generator, lattice_criterion, embedded_lattice_point and _u64. |
| D2.19 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 rows/type each of interlaced_sobol_point(_u64), digital_shift_sobol_point and lms_sobol_point(_u64). |
| D2.20 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 sets/type each of star_discrepancy_1d/2d, symmetric, unanchored, weighted L2-star and weighted centered. |
| D2.21 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 rows/type each of permuted_radical_inverse and permuted_halton_point against gen_permuted_halton. |
| D2.22 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): the fresh O rows give at least 50 bit-exact truncations per point function and type; 1000 fresh points per function against the exact fraction are not generated. |
| D3.1 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): module replays cover many boundary errors; complete 33-spec, both-sides matrix not established. Not in the tests-only fresh campaign of this row. |
| D3.2 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): tests/batch.rs and embedded_lattice.rs check precedence; two competing-invalid calls per spec not established. Not in the tests-only fresh campaign of this row. |
| D3.3 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): R explicitly tests Halton 0,1,1000,1001 for both types; universal point-function matrix remains unverified. Not in the tests-only fresh campaign of this row. |
| D3.4 | yes | R verifies valid radical bases and invalid 0/1; tests/permuted.rs and spec/scrambled_halton.yaml check rejection outside the first 1000 primes. |
| D3.5 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): R given_extreme_indices_when_every_u64_point_function_runs_then_ok_and_routes_agree checks Ok, [0, 1) and cross-route equality at 0, 1, 2^32, 2^53, 2^64-1; route O rows at these indices are not fresh (0 and 1 are prior fixture indices). |
| D3.6 | yes | R given_range_ends_when_called_then_values_and_error_fields_hold checks f32 predecessor-of-one bits. |
| D3.7 | no | F3: impossible input premise: u64 index and u32 base give nonzero radical fractions above 2^-96, above both types' subnormal ranges. |
| D3.8 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): existing lattice fixture coverage includes extreme moduli; the full requested grid was not audited separately. Not in the tests-only fresh campaign of this row. |
| D3.9 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): tests/lattice.rs covers shifts and validation; complete eight-value/type grid not established. Not in the tests-only fresh campaign of this row. |
| D3.10 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): replay helpers reject NaN, bounds violations; full special-value grid for every discrepancy not established. Not in the tests-only fresh campaign of this row. |
| D3.11 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): corners/singletons/equal sets appear in fixtures and closed-form tests; not every closed form independently audited. Not in the tests-only fresh campaign of this row. |
| D3.12 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): weighted and CBC replay files include errors; full special-weight grid not established for every function. Not in the tests-only fresh campaign of this row. |
| D3.13 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): weighted_discrepancy spec explicitly permits finite-weight overflow; a complete overflow audit was not run. Not in the tests-only fresh campaign of this row. |
| D3.14 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): interlacing replay and alpha validation exist; independent polynomial degree/count audit not run. Not in the tests-only fresh campaign of this row. |
| D3.15 | yes | tests/cbc_generator.rs validation_is_atomic_and_boundaries_work; bounds and work-length errors. |
| D3.16 | yes | tests/embedded_lattice.rs replays errors, checks names/lengths and unchanged outputs for both representations/types. |
| D3.17 | yes | tests/batch.rs checks ordered validation, index bounds and overflow, preserving outputs. |
| D3.18 | yes | tests/halton.rs prime replay and prime/sieve properties cover first/last/out-of-range entries. |
| D3.19 | yes | R reaches both variants through public calls and checks Display includes the input name. |
| D3.20 | yes | tests/sobol_table.rs validates table capacity/dimension and full-u64 indices through fixture replay. |
| D4.1 | yes | R given_1000_fresh_points_when_every_point_function_runs_then_coordinates_are_in_unit_interval: 1000 fresh n per type for 26 point functions. |
| D4.2 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): tests/radical.rs has stratification properties; complete specified base/exponent grid not established. Not in the tests-only fresh campaign of this row. |
| D4.3 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): Sobol/Owen/LMS tests have net properties; exhaustive specified s/m grid not independently audited. Not in the tests-only fresh campaign of this row. |
| D4.4 | yes | R given_random_inputs_when_scrambled_then_sample_is_injective checks 65536 mixed inputs; tests/owen.rs scrambled_sequence_is_stratified checks first-power-of-two bins. |
| D4.5 | yes | R given_1000_fresh_inputs_when_seed_changes_then_at_least_99_percent_of_outputs_change: same seed same output; a seed change alters at least 990 of 1000 outputs for five scrambled functions. |
| D4.6 | yes | R given_fresh_indices_when_sequences_compared_then_first_coordinates_agree checks 1000 indices in natural order. |
| D4.7 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): tests/lattice.rs periodicity and Fibonacci stratification; requested general coprime distinctness not fully audited. Not in the tests-only fresh campaign of this row. |
| D4.8 | yes | R given_100_fresh_values_when_lattice_shifted_then_zero_shift_and_modulo_addition_hold: shift 0 equals lattice_point; shift k/2^16 equals index n+k modulo 2^16. |
| D4.9 | yes | tests/permuted.rs product/identity properties include leap one, both types. |
| D4.10 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): common replay reverses points; selected reflection and wrap-shift tests exist, not exhaustive four-function campaign. Not in the tests-only fresh campaign of this row. |
| D4.11 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): no new oracle iid-versus-QMC quality campaign. A deterministic sample comparison is not a universal monotonicity guarantee. Not in the tests-only fresh campaign of this row. |
| D4.12 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): fixtures check nonnegativity within bounds; universal claim is not proved by finite samples. Not in the tests-only fresh campaign of this row. |
| D4.13 | yes | tests/discrepancy.rs l2_star_square_of_the_eight_midpoints_is_one_over_768 checks the rational closed form. |
| D4.14 | yes | tests/star_discrepancy.rs midpoints_and_single_point plus marginal/geometric replay properties. |
| D4.15 | no | F3: only unit centered weights recover the unweighted function. Product-weighted L2-star includes subset terms; spec/weighted_discrepancy.yaml defines it explicitly. |
| D4.16 | SKIPPED | Excluded (QMC-SVERIF-FIX-R2-2): CBC and criterion existing replay/property tests; unrestricted comparative criterion claim not independently audited. Not in the tests-only fresh campaign of this row. |
| D4.17 | yes | tests/embedded_lattice.rs properties compares sorted prefixes to lattice rules and fixed-point numerators. |
| D4.18 | yes | tests/radical.rs and sobol.rs conversion/coordinate-zero properties, exact fixture replay. |
| D4.19 | yes | tests/batch.rs concatenation and tests/sobol_table.rs random_indices_match_legacy_and_batch. |
| D4.20 | yes | Cargo.toml has no core dependency; src/lib.rs no_std/forbid unsafe; G builds host no_std and microcontroller target. This supports portability, not an exhaustive platform proof. |
| D5.1 | no | F3: header has 83 distinct rm_qmc callable names, not 86; comparison finds every spec function represented. |
| D5.2 | yes | Header constants 0..5; capi/tests/replay.rs checks packed codes, fields, expected/got and null-detail retries. |
| D5.3 | yes | G capi/tests/replay.rs compares binding outputs to core; core independently passes fixture replays in G. |
| D5.4 | yes | wasm catalog contains every spec function; wrapper types and status/field replay are in G. |
| D5.5 | yes | G Node replay compares both precisions against native wire records and requires every catalog ID. |
| D5.6 | yes | go/sobol_table_test.go TestEveryRustFunctionHasAGoFunction plus pure Go module replays in G. |
| D5.7 | SKIPPED | F1: eight extended cgo functions absent; early-binding exclusion applies; service/open-row status unavailable and not queried. Six-code call grid not established. |
| D5.8 | yes | Binding follow-up below: 100 fresh native inputs per present cgo function/type; all 37 present functions replayed. |
| D5.9 | yes | Python stub/export checks cover present functions. Binding follow-up explicitly classifies absent Hammersley/batch Halton exports; CALLS is the wire catalog, not a claim of public availability. |
| D5.10 | yes | Binding follow-up below: gate invokes Python replay for all 43 present functions, including 100 fresh inputs per function/type; two unavailable exports explicitly excluded. |
| D5.11 | yes | Present: C, wasm/JS, pure Go, cgo, Python ctypes, also Perl. Separate pyo3 and SIMD surfaces absent; not findings. |
| D5.12 | yes | Binding follow-up below: ten fresh invalid calls per precision through wasm, cgo, Python and Perl; ten direct C invalid calls/type preserve output sentinels and full detail. |
| D6.1 | no | F2: L checks sections, not citations/precision on every item; weighted_centered_discrepancy_squared doc delegates to another item and lacks its own explicit f32 rule/citation. |
| D6.2 | no | F2: src/discrepancy_periodic.rs wrapper docs do not explicitly state caller-type arithmetic for f32; module/implementation use T. |
| D6.3 | yes | G Rust doctests compile examples, including each of the 46 documented public functions/constructor. |
| D6.4 | yes | src/sobol.rs and Sobol-family docs identify own directions and untuned high-dimensional quality. |
| D6.5 | yes | R given_spec_citations_when_compared_with_provenance_then_read_fields_match: every citation of the 33 specs has `read: none`, a locator that is `missing` or ends "source not read", and each cited published work is a PROVENANCE.md row; see "D6.5 evidence". The historical statement that no text was read rests on these records. |
| D6.6 | no | F2: PLAN.md Later still includes CBC, embedded lattices, interlacing and star discrepancy; implemented specs and public modules expose them. |
| D6.7 | yes | Scan found only relative tests/data references and the search pattern quoted in dod.md; these are not machine paths. No actual machine/branch identifiers found in reviewed source/docs/specs. |
| D7.1 | yes | G check_fixtures reports 11 MANIFEST files match; tests/data headers identify oracle generators, not handwritten reference values. |
| D7.2 | yes | R given_route_o_entries_when_test_files_read_then_expected_values_come_from_oracle_tables: each of the 21 route O test files reads an oracle table; binding replays use core outputs on purpose (ABI equivalence); see "D7.2 evidence". |
| D7.3 | no | F4: R given_spec_bounds_and_test_tolerances_when_compared_then_each_wider_tolerance_is_a_finding compares 18 literal tolerances with the spec bounds; 6 are wider (route P property tests); see "D7.3 evidence". |
| D7.4 | yes | Literal ignore scan found none in src/tests; new tests contain assertions. No ignored numerical finding tests exist. |
| D7.5 | yes | R: every spec validation entry (route-to-test map: 99 entries) names an existing test file that names every function of its spec; see "D7.5 evidence". |
| D7.6 | yes | R given_mutants_reports_when_counted_then_each_campaign_score_is_recorded: score per campaign in "D7.6 evidence"; PLAN.md states no mutation bar; the one live mutant (CBC boundary, 1-discrepancy-lattice.md) is listed with its reason. |
| D7.7 | yes | G retry with standard system command paths exits 0; final line GATE GREEN. |

## Findings

F1 — **B**, all SKIPPED entries above: unavailable oracle/upstream packages and incomplete exhaustive audits.
`python3 -c 'import mpmath'` returned `ModuleNotFoundError: No module named 'mpmath'`.
A target/sverif-venv environment was created with system packages; offline pip installation of mpmath 1.3.0 and scipy 1.16.3 returned
`ERROR: No matching distribution found for mpmath==1.3.0`. No cached local package was found. Network access is prohibited for this run, so no download was attempted.
At that audit stage no fresh TSV was fabricated and fresh route O/X comparisons remained SKIPPED. The follow-up evidence below supersedes that availability statement.
The existing script covers radical_inverse, van_der_corput, halton_point, lattice_point, L2-star and centered discrepancy only;
its --upstream-src option reports a scipy version but writes no upstream values. That was its coverage before this follow-up.
`cargo public-api` is unavailable; src/lib.rs public exports and spec/module declarations supplied the API inventory instead.
`cargo llvm-cov --offline --locked -j 2 --summary-only --test sverif` could not run: llvm-tools-preview is missing;
its attempted component installation failed on read-only toolchain storage. No coverage percentage is claimed.
The cgo surface lacks permuted_radical_inverse, permuted_halton_point, interlaced_sobol_point(_u64),
digital_shift_sobol_point, lms_sobol_point(_u64), and embedded_lattice_point_u64. These eight extension functions
are not graded as missing while open-row ownership is unverified, under the owner's early-binding rule; the base cgo replay does not cover them.
C fraction mutation tests 1 and 3 through 9 exercise exact fraction limbs/details, not the entire API;
capi/tests/replay.rs supplies broader function/error coverage. wasm replay checks every numeric catalog ID;
Python CALLS names every spec function. Pure Go has a catalog parity test and module replays.
No test can naturally force an actual caught panic or a future unknown core variant through safe public calls;
C kind-name decoding is checked separately. The binding follow-up below closes fresh agreement and ten-invalid-call coverage for present exports; manufactured panic and future-error paths remain excluded.

F2 — **B**, D6.1, D6.2, D6.6: documentation is incomplete or stale. Proof: L reports required sections present,
but read the precision/citation omissions and the PLAN.md Later list named in the table. No source implementation is changed.

F3 — **B**, D1.8, D2.14, D3.7, D4.15, D5.1: verification statements conflict with repository definitions or counts.
Examples: natural-order Sobol uses n, while a scipy Gray-order comparison needs index conversion; a nonzero radical fraction has
u128 denominator below base*2^64 < 2^96 and numerator at least one, so this domain cannot produce subnormal results.
For unit-weight two-dimensional L2-star, the product-weighted formula contains the one-dimensional subset contributions as well as
the two-dimensional discrepancy; equality to the latter alone is not the spec contract. Header-name counting found 83, with no spec function missing.
These are audit-definition discrepancies, not demonstrated C/D/F numerical defects. Reconcile them with the owner before changing the frozen definitions.

F3 resolution (tests/sverif.rs, run by R). Each discrepancy has a regression or an explicit exclusion:
- D2.14: `given_natural_sobol_order_when_index_used_then_it_is_not_gray_order`. Natural index n differs from the Gray index n ^ (n >> 1); a Gray-order reference must convert.
- D3.7: `given_u64_index_and_u32_base_when_radical_nonzero_then_it_is_above_two_pow_minus_96`. Excluded as an unattainable premise: no subnormal result is reachable.
- D4.15: `given_unit_weights_when_two_dimensional_then_weighted_l2_star_includes_subset_terms`. Unit weights recover the unweighted value only for the centered function, within roundoff.
- D5.1: `given_c_header_when_names_counted_then_there_are_83_callables`. The current count is 83.
- D1.8: excluded. PLAN.md names Latin hypercube as out of scope and does not name PoissonDisk; the definition stays frozen until the owner agrees a change.
F2 is not changed here. Edits to src/ doc comments, PLAN.md and the dod.md definitions are outside this packet's allowed paths and need owner agreement.

There are no grade C, D or F findings and therefore no ignored failing tests to enable.
R passes; I reports `running 0 tests` and exits 0. This is the empty ignored set, not a claim that failing tests passed.
The report-completeness test was first run before this report existed: one failure (missing report), one pass; the completed report makes it pass.

## Gate evidence

Command: `mkdir -p target/sverif-tmp target/sverif-cache` followed by
`TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`.
First attempt exited 2 at Perl syntax checking: the worker find shim inserted truncation-marker text into NUL-delimited filenames. Repository filenames were valid.
Retry the same command with `PATH="$(command -p getconf PATH):$PATH"` so the system find precedes inherited worker shims; no gate or implementation file was edited.
Retry result: exit 0; last line `GATE GREEN`. Native C replay passed 105 tests; Rust doctests passed 48; wasm replay matched 115786 rows; Perl passed 502 tests across six files. Go race tests and cross builds, host no_std and both microcontroller builds also passed.
At the original audit, the gate did not run Python package replay. The binding follow-up below adds it. R passes five tests in 0.40 seconds (0.21 seconds without default features); I runs zero ignored tests.
All temporary environments and caches are under target and are not submitted.


## Fresh oracle and boundary follow-up

`tests/sverif.rs` now replays `tests/sverif/generated/fresh_points.tsv`: 180 calls,
two fresh inputs for each of 45 spec functions for each float label (integer APIs repeat under both labels).
All coordinates, exact numerator/denominator limbs, integer vectors and CBC criterion outputs are checked.
O uses Python integers and exact `Fraction` values of already represented inputs, loaded from the unchanged
repository definitions. The loader executes only repository definition ASTs and their integer setup, omitting
package imports; it does not read package source, call Rust or read generated direction tables.
The generated header records generator version 2, date, Python and each optional package version or UNAVAILABLE.
NumPy is available and is used for permutation shuffles (checked during generation), hash/coordinate seeds,
Owen scrambling, interlacing, LMS matrix products, CBC selection/criterion, lattice criterion, all four original
L2 kernels, symmetric/unanchored mirrors, weighted projections and one/two-dimensional star grids.
Scalar float recursion also checks radical inverse, van der Corput, Halton, leaped Halton, Hammersley and batches; independent sieving checks primes and successive products check Korobov. Point X uses the shared two-epsilon bound.
Every fresh call has a populated X column with the available NumPy installation, enforced by generator and replay. Full affine digit tables, digit-shuffle arrays, Sobol XOR matrices, embedded bit arrays and exact shifted residues supply the remaining checks.
The X column is replayed wherever populated; permutation's NumPy calculation also asserts exact agreement
inside the existing definition before the row is emitted.

Package routes (follow-up F1, D2.1 to D2.22): the table was regenerated with `python3 -I`, which has mpmath 1.3.0
and scipy 1.16.3; the header (generator version 3) names both versions and no route is UNAVAILABLE. Two columns
were added. `mp` is mpmath at 50 digits, rounded to the nearest float: unit_from_u64, van der Corput, radical
inverse, Halton, leaped Halton, Hammersley, Halton batches, rank-1, shifted and embedded lattice points, the
lattice criterion and the four kernel discrepancies. `sp` is the public scipy.stats.qmc API: unscrambled
Halton (Halton, leaped Halton, Hammersley coordinates, batches), one-dimensional Sobol at the Gray position of the
natural index (van der Corput) and `qmc.discrepancy` (L2-star squared, CD, WD, MD). A `-` cell means that the
package has no route for that function (integer, hash, scrambled, permuted, Sobol XOR, CBC, weighted,
symmetric/unanchored and star functions); scipy's multi-dimensional Sobol uses other direction numbers and is not
compared. If a package is missing, the generator writes UNAVAILABLE with the import error as its reason.
`given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold` replays every populated `mp` and `sp`
value for f32 and f64 with the shared bounds (two epsilon for points, `k * epsilon(type) * scale` otherwise) and
requires both columns on exactly the listed functions; `given_regenerated_table_when_header_read_then_package_versions_present_and_no_route_unavailable`
checks the header. No package was downloaded.

`given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold` checks exact bits for points and
integers, and `k * epsilon(type) * scale` for discrepancies, and two epsilon for point route X, with the same rule as the shared replay helpers. Factors are the existing per-function/type table maxima; no implementation-derived tolerance is used.
`given_fresh_table_when_read_then_provenance_and_all_specs_are_present` requires every spec function/type
and provenance label. `given_prior_tables_when_inputs_rounded_then_fresh_keys_do_not_overlap` independently
reads both protected data directories: integer input indices must be unused (prime indices are checked for
that function); discrepancy points and CBC/criterion weights must remain absent after rounding to each type.
These are conservative exclusion witnesses for actual inputs, not comparisons of output values or decimal text.

The two new boundary tests check valid and invalid dimension ends, base sets, all interlacing orders, table
capacity, batch length/count/index overflow, extreme lattice moduli and embedding exponents, CBC/criterion
range ends, competing validation errors, NaN/infinities, signed zero, subnormals, weights and shifts near one
and the fixed-point cutoff. Errors identify the first field; point dimension failures preserve outputs.
The 180-call campaign establishes sampled coverage for every function; the older audit's larger sample-count,
exhaustive property and cross-binding requests remain SKIPPED where not established. Its grade remains B.
Focused test evidence: 10 tests pass, zero ignored, 2.80 seconds with default features and 3.55 seconds without default features for the whole binary; both float types run.


Follow-up gate evidence: the command and writable cache/TMPDIR setup listed above exited 0,
with final line `GATE GREEN`. This includes workspace and no_std tests, C replay, documentation,
microcontroller builds, Go lint/race/cross builds, WebAssembly replay and 502 Perl tests.
Final focused checks also passed after adding each type's immediate predecessor of one and the smallest
f64 subnormal; default-feature replay reports 10 passing tests in 1.62 seconds. Formatting, strict Clippy,
Python lint and `git diff --check` passed. Regenerating the final table reproduces identical bytes.

Post-check repair: the fresh generator now has 12 functions, consolidating route dispatch and
single-use emission wrappers. Explicit NumPy guards and the typed AST namespace resolve the reported
optional-access and callable errors. The unused truncation wrapper is removed; mpmath uses a scoped
50-digit context for both evaluation and comparison. Ruff, Pyright, Vulture and Refurb report no findings.
Regeneration preserves the 180-row table byte for byte. Simulating all three optional packages as
unavailable also preserves all 180 exact rows, with optional routes omitted as declared.
Focused replay passes all 10 tests with default features (final run: 2.19 seconds) and without them (2.16 seconds).
The full post-check gate exited 0 and ended with `GATE GREEN`, including 502 passing Perl tests.

## Binding follow-up: fresh replay and error paths

The tests add runtime native reference records, not oracle fixtures. The independent local LCG
uses neither the crate hash nor fixture sample inputs. `tests/sverif.rs` computes 100 fresh calls
for each of 45 functions in f32/f64, plus ten distinct invalid calls per precision (9020 records).
References come from direct core calls; no expected numerical values are typed or saved as fixtures.
Small dimensions (1 through 4), full-width indices and seeds, varying shifts, weights and point sets
keep the campaign bounded. This proves binding agreement for these samples, not an independent numerical oracle.

`capi/tests/replay.rs` adds 100 fresh inputs for ten point/scalar functions in both precisions.
Its ten invalid calls per precision use the existing checker for complete C details, packed kind/argument,
bitwise unchanged NaN output sentinels, and null-detail retries. Python ctypes also exercises the C
exports against the fresh native records for every present Python function. Together Python and cgo
cover all 45 C numerical function groups with fresh records. Existing C fixture checks remain.
`wasm/tests/replay.mjs` checks all 45 functions/types and empty results plus kind/argument/field on errors.
`go/cgo/qmccgo_test.go::TestFreshNativeAgreement` checks all 37 present functions/types against native bits;
the same ten invalid calls/type verify Go error variants and names, plus unchanged caller output slices.
`python/tests/test_replay.py::test_fresh_native_agreement` checks all 43 present public functions/types.
The gate runs the existing Python replay and its comparison mutation checks as well as fresh replay,
without adding a pytest dependency. The existing Perl replay receives existing plus fresh records,
including the ten invalid calls/type; its existing error suites retain complete detail and caller-output checks.

Explicit omissions: cgo has no `embedded_lattice_point_u64`, `permuted_radical_inverse`,
`permuted_halton_point`, `digital_shift_sobol_point`, `lms_sobol_point_u64`, `lms_sobol_point`,
`interlaced_sobol_point_u64` or `interlaced_sobol_point` wrappers. Python has no public
`hammersley_point` or `halton_points` (including f32). These are absent binding extension surfaces,
excluded from replay requirements; no production export is added. C, wasm and Perl have no numerical
catalog omissions. The earlier D5.9 claim of every Python catalog export was too broad.

Safe-boundary exclusions: the new campaign uses no manufactured panic, unknown future error,
dangling or invalid non-null pointer. C null-pointer checks and kind-name decoding remain in the existing suites.
Wasm clears its result on error; Python allocates return storage internally, so caller-owned output
preservation is not observable there. cgo exposes Go error names rather than the raw C detail struct.
Fresh error cases cover invalid bases 0/1, prime index 1000, output dimensions 0/1001, zero leap,
invalid scrambled base, zero lattice size, generator-length mismatch, and NaN discrepancy points.

Validation: focused C fresh/error tests pass; fresh native generation and cgo agreement pass.
The standalone Python runner passed 115494 existing rows plus 8620 fresh present-surface rows.
The wasm runner passed 115786 existing rows plus all 9020 fresh rows.
All six Perl test files passed against the corrected fresh records (502 assertions).
A gate attempt found only a test-input defect: reducing Hammersley indices modulo 127 gave
91 distinct tuples. The campaign now uses a 63-bit index range; all 90 function/type pairs
have 100 distinct tuples, and corrected wasm, cgo, Python and Perl replays pass.
The full gate retry with `CARGO_PROFILE_DEV_OPT_LEVEL=2` is still in progress. The preceding
run passed core, C, no_std, documentation, microcontroller and Go checks before the
Hammersley distinctness assertion. This follow-up has not yet recorded `GATE GREEN`. At the hard session stop, the optimized
retry had passed Rust workspace tests (including 107 C replay tests), host no_std, docs,
microcontroller builds and Go lint checks, and was running Go race tests. All requested
test code is written; the unfinished full gate requires validation after this machine lease.

## Recheck 1 (after the fix rows)

Command: `cargo test --offline --test sverif`. Result: 15 passed, 0 failed, 0 ignored (2.23 seconds).
No ignored test exists, so no `#[ignore]` was removed and no finding gained a failing test.
Tool check: `python3 -I -c 'import mpmath'` fails; the shared environment (`python -I`) has mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1.
The fresh table header still records mpmath and scipy as UNAVAILABLE from the earlier run. The generator was not run again in this row,
so the 50-digit and upstream routes are not yet replayed. That is the first follow-up row. No code defect was found; none was fixed here.

Finding status:
- F1 — **B**, open. The SKIPPED statements of the table stay SKIPPED: the 180-call fresh campaign and the binding replay give sampled evidence, not the
  prescribed per-statement campaigns (sample sizes, 1000 points, thresholds, complete grids). Reason now: not run, not a missing tool.
- F2 — **B**, open. D6.1, D6.2, D6.6: public doc comments and PLAN.md prose were not rechecked item by item with a test; no closing evidence.
- F3 — closed for D1.5 to D5.1 as listed in "F3 resolution" (regressions pass in the run above). D1.8 stays an owner definition, not a defect.

Grade: the lowest grade of the open findings is B.

## Fresh campaign sizes (QMC-SVERIF-FIX-R2-2)

Evidence key F: `python3 tools/sverif/fresh_points.py` (version 3; Python 3.14.4, mpmath 1.3.0, numpy 2.3.5,
scipy 1.16.3) writes 50 fresh samples per type, 2500 oracle-checked rows per type. R replays all of them, and
`given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them` checks the D2.x minimum counts
(100 for D2.11/D2.12, 50 for D2.1, 20 for D2.3/D2.4/D2.7/D2.13/D2.16, 10 otherwise), the six D2.1 bases near
2^32, 2^53 and 2^64-1, and the D2.16 set shapes (n 1..60, all dims 1..8). New R property tests cover D4.1
(1000 fresh points per point function and type), D4.5 (99-percent seed threshold) and D4.8 (100 fresh values),
plus the extreme indices of D3.5. Each D2.x, D3.x or D4.x statement that stays SKIPPED is marked
"Excluded (QMC-SVERIF-FIX-R2-2)" with its reason. No test is ignored. F1 stays open for these exclusions.

## Doc and process audit (D6.1, D6.2, D7.2, D7.3, D7.5)

Scope of this row: tests/sverif.rs and this report only. No doc comment in src/ is changed here, so a missing statement is listed as a gap.

### D6 doc scan

Test: `given_public_items_when_doc_comments_scanned_then_rules_are_stated_or_gaps_reported` reads every `pub fn`, `pub struct`, `pub enum`,
`pub trait` and `pub const` of the public modules and of the re-exported private modules in src/. It reads the `///` prose above each item,
without the fenced examples. An item generic over `Float` must name `f32` (or "both float types") in that prose: this is its f32 rule.
Every item must name a source (a year in parentheses) or a range contract (`[0, 1` or the word "range").
The test fails when this list differs from the scan in either direction. `given_doc_scan_rules_when_applied_to_samples_then_they_detect_omissions` checks the two rules.
The scan is a text check: an item that states the rule in other words is listed here, and the list is the input of a doc row, not a numerical defect.
Command: `cargo test --offline --test sverif given_public_items -- --nocapture`. Output: 35 gaps, listed below; the test passes.

- doc gap: `Error`: source or range contract.
- doc gap: `Float`: source or range contract.
- doc gap: `MAX_DIMENSION`: source or range contract.
- doc gap: `SobolTable`: source or range contract.
- doc gap: `VERSION`: source or range contract.
- doc gap: `cbc_generator`: source or range contract.
- doc gap: `centered_discrepancy_squared`: f32 rule.
- doc gap: `digital_shift_sobol_point`: f32 rule.
- doc gap: `embedded_lattice_point`: f32 rule.
- doc gap: `embedded_lattice_point_u64`: source or range contract.
- doc gap: `halton_points`: f32 rule.
- doc gap: `hammersley_point`: f32 rule.
- doc gap: `interlaced_sobol_point`: f32 rule.
- doc gap: `interlaced_sobol_point_u64`: source or range contract.
- doc gap: `korobov_generator`: source or range contract.
- doc gap: `l2_star_discrepancy_squared`: f32 rule.
- doc gap: `lattice_criterion`: f32 rule and source or range contract.
- doc gap: `lattice_point`: f32 rule.
- doc gap: `lms_sobol_point`: f32 rule.
- doc gap: `lms_sobol_point_u64`: source or range contract.
- doc gap: `mix64`: source or range contract.
- doc gap: `mixture_discrepancy_squared`: f32 rule.
- doc gap: `new`: source or range contract.
- doc gap: `nth_prime`: source or range contract.
- doc gap: `owen_scramble_u64`: source or range contract.
- doc gap: `shifted_lattice_point`: f32 rule.
- doc gap: `sobol_point_u64`: source or range contract.
- doc gap: `sobol_point_u64_with`: source or range contract.
- doc gap: `star_discrepancy_1d`: f32 rule.
- doc gap: `star_discrepancy_2d`: f32 rule.
- doc gap: `symmetric_discrepancy_squared`: f32 rule.
- doc gap: `unanchored_discrepancy_squared`: f32 rule.
- doc gap: `weighted_centered_discrepancy_squared`: f32 rule and source or range contract.
- doc gap: `weighted_l2_star_discrepancy_squared`: f32 rule and source or range contract.
- doc gap: `wrap_around_discrepancy_squared`: f32 rule.

D6.1 and D6.2 stay **no**: the gaps above include `weighted_centered_discrepancy_squared` and both periodic discrepancy functions.

### D7.5 evidence

Command: `cargo test --offline --test sverif given_spec_validation -- --nocapture`.
Output: route-to-test map: 99 entries (33 specs, routes O, X and P each); every test file exists and names every function of its spec; the test passes.
Entries per test file: batch 6, cbc_generator 3, discrepancy 6, discrepancy_periodic 6, embedded_lattice 3, halton 6, hash 6,
interlaced_sobol 3, lattice 9, lattice_criterion 3, lms_sobol 3, owen 6, owen_sobol 3, permuted 6, permuted_halton 3, radical 9,
sobol 6, sobol_table 3, star_discrepancy 3, symmetric_unanchored 3, weighted_discrepancy 3.
The map shows that a test file names each function. It does not show that each route has its own assertion.

### D7.3 evidence

The spec bounds are of three kinds: route O points bit for bit, route X points `|y - x| <= 2 eps`, and discrepancies `k * eps * scale` with the k of the fixture row.
Rule of the comparison (QMC-SVERIF-FIX-R3-5): the spec bound of a function is the largest `k` and the largest `k * eps * scale` (f64) of its rows in
tests/fixtures/discrepancy.tsv and tests/data (cbc, lattice_criterion, star, symmetric_unanchored, weighted_discrepancy). A literal `N * EPSILON` is wider when
N is above that `k`; an absolute literal is wider when it is above that `k * eps * scale`. A tolerance built from the `k` of a row is the spec form and is not listed.
When an item names more than one spec function, the strictest bound applies. A literal in an item that names no spec function has no spec bound.
Command: `cargo test --offline --test sverif given_spec_bounds -- --nocapture`.
Output: tolerance scan: 18 literals, 6 wider; the list is below; the test passes and fails when the list or the D7.3 verdict changes.

- tolerance: `tests/cbc_generator.rs` `fn direct_coordinates_and_zero_weights`: `64.0 * EPSILON` against `cbc_generator`: wider
- tolerance: `tests/cbc_generator.rs` `fn direct_coordinates_and_zero_weights`: `64.0 * EPSILON` against `cbc_generator`: wider
- tolerance: `tests/common/mod.rs` `pub`: `1e-6` against `no spec function`: within
- tolerance: `tests/discrepancy.rs` `fn centered_square_is_unchanged_by_reflecting_coordinate_0`: `1e-13` against `centered_discrepancy_squared`: wider
- tolerance: `tests/discrepancy.rs` `fn l2_star_square_of_the_eight_midpoints_is_one_over_768`: `1e-15` against `l2_star_discrepancy_squared`: within
- tolerance: `tests/discrepancy_periodic.rs` `fn wrap_around_is_invariant_under_a_quarter_shift`: `1e-12` against `wrap_around_discrepancy_squared`: within
- tolerance: `tests/discrepancy_periodic.rs` `fn mixture_is_invariant_under_reflection_of_coordinate_2`: `1e-12` against `mixture_discrepancy_squared`: within
- tolerance: `tests/discrepancy_periodic.rs` `fn wrap_around_of_one_point_in_dimension_1_is_one_sixth`: `1e-15` against `wrap_around_discrepancy_squared`: within
- tolerance: `tests/lattice_criterion.rs` `fn cbc_agreement_properties_and_errors`: `2.0 * EPSILON` against `cbc_generator`: within
- tolerance: `tests/lattice_criterion.rs` `fn cbc_agreement_properties_and_errors`: `8.0 * EPSILON` against `cbc_generator`: within
- tolerance: `tests/lattice_criterion.rs` `fn cbc_agreement_properties_and_errors`: `64.0 * EPSILON` against `cbc_generator`: wider
- tolerance: `tests/mutants_1_discrepancy_lattice.rs` `fn star_2d_open_count_is_divided_by_n`: `1e-12` against `star_discrepancy_2d`: wider
- tolerance: `tests/star_discrepancy.rs` `fn replay<T: Float>`: `EPSILON` against `star_discrepancy_1d`: within
- tolerance: `tests/star_discrepancy.rs` `fn midpoints_and_single_point`: `1e-15` against `star_discrepancy_1d`: within
- tolerance: `tests/star_discrepancy.rs` `fn midpoints_and_single_point`: `EPSILON` against `star_discrepancy_1d`: within
- tolerance: `tests/sverif.rs` `fn given_unit_weights_when_two_dimensional_then_weighted_l2_star_includes_subset_terms`: `16.0 * EPSILON` against `l2_star_discrepancy_squared`: within
- tolerance: `tests/symmetric_unanchored.rs` `fn single_point<T: Float>`: `16.0 * EPSILON` against `unanchored_discrepancy_squared`: within
- tolerance: `tests/weighted_discrepancy.rs` `fn replay<T: Float>`: `256.0 * EPSILON` against `l2_star_discrepancy_squared`: wider

F4 — **B**, open: the 6 wider literals are in route P property tests of tests/cbc_generator.rs, tests/discrepancy.rs, tests/lattice_criterion.rs,
tests/mutants_1_discrepancy_lattice.rs and tests/weighted_discrepancy.rs. They are not numerical defects: the route O and X replays use the spec form.
The fix narrows those literals; the files are outside this row. The own literal of tests/sverif.rs (`1e-12`) is now `16.0 * f64::EPSILON`.

### D7.2 evidence

Command: `cargo test --offline --test sverif given_route_o_entries -- --nocapture`.
Output: route O independence: 21 test files read an oracle table (by `replay_`, `include_str!` or `tests/data`); the test passes.
This is a text check: a route O test reads its expected values from a table that tools/oracle writes, not from the crate function it checks.
Binding replays use core outputs on purpose (ABI equivalence) and are not route O.

### D6.5 evidence

Command: `cargo test --offline --test sverif given_spec_citations -- --nocapture`.
Output: citation check: 33 specs, 65 citations, 16 published works; every citation is `read: none`, no locator names text, each published work is in PROVENANCE.md.

### D7.6 evidence

Command: `cargo test --offline --test sverif given_mutants_reports -- --nocapture`.
Output: mutants campaigns: 14, live mutants 1. Score = killed / (not caught before - equivalent):

- mutants: `1-discrepancy-lattice.md`: not caught before 23, killed 7, equivalent 15, live 1, score 7/8
- mutants: `2-owen.md`: not caught before 1, killed 0, equivalent 1, live 0, score 0/0
- mutants: `3-discrepancy-lattice.md`: not caught before 20, killed 7, equivalent 13, live 0, score 7/7
- mutants: `4-sobol.md`: not caught before 1, killed 0, equivalent 1, live 0, score 0/0
- mutants: `5-float-exact.md`: not caught before 12, killed 4, equivalent 8, live 0, score 4/4
- mutants: `capi-1-fraction-value.md`: not caught before 5, killed 3, equivalent 2, live 0, score 3/3
- mutants: `capi-2-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-3-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-4-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-5-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-6-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-7-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-8-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-9-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0

PLAN.md states no mutation bar. The live mutant is `cbc_generator` `<` to `<=` at the tolerance boundary; 1-discrepancy-lattice.md gives its reason.

Test `given_d7_statements_when_report_read_then_each_has_command_and_output_or_skip_reason` checks that D6.5, D7.2, D7.3, D7.5 and D7.6 each have
a command and its output, or are SKIPPED with a reason.
F2 stays open (**B**): the scan now names each documentation gap, but the doc comments and PLAN.md (D6.6) are outside this row's paths.

SVERIF: B 2026-12-06 37a5d80966fcd4d01d036aba73c0f8eb5ca4430f

## Recheck 2 (after QMC-SVERIF-FIX-R2-1, R2-2 and R2-3)

Command: `cargo test --offline --test sverif`. Result: 25 passed, 0 failed, 0 ignored (3.93 seconds).
No test in tests/sverif.rs has `#[ignore]`, so none was removed; no open finding has a failing test, because no finding is a numerical defect.
Tool check: `python3 -I -c 'import mpmath, scipy'` now succeeds (mpmath 1.3.0, scipy 1.16.3); the shared environment has mpmath 1.4.1 and scipy 1.18.1.
The fresh table header (generator version 3) names both versions and no route is UNAVAILABLE; R
`given_regenerated_table_when_header_read_then_package_versions_present_and_no_route_unavailable` passes. The R2-1 and R2-2 parts of F1 are closed.
D1.7 retried: `python3 -I -c 'import scipy.stats.qmc as q, scipy.stats._qmc as p; ...'` prints the public names Halton, LatinHypercube,
MultinomialQMC, MultivariateNormalQMC, PoissonDisk, QMCEngine, Sobol, discrepancy, geometric_discrepancy, scale, update_discrepancy,
`hasattr(p, "van_der_corput")` True, and the discrepancy methods 'CD', 'WD', 'MD', 'L2-star'. D1.7 is now yes.
No code defect was found; none was fixed here.

Finding status:
- F1 — **B**, open. Closed parts: missing mpmath and scipy (tools now present, routes replayed), the D2.x sample sizes and D1.7.
  Still open: the statements marked SKIPPED as "Excluded (QMC-SVERIF-FIX-R2-2)" (D2.3, D2.10, D2.13, D2.22, D3.x grids, D4.x property grids),
  D1.5 (compile-fail probe not run), D5.7 (cgo extension calls), D6.5 and D7.2, D7.3, D7.6. Reason: the campaign or audit was not run; no tool is missing.
- F2 — **B**, open. The doc scan names 35 gaps (see "D6 doc scan"); D6.1, D6.2 and D6.6 stay no. The fix edits src/ doc comments and PLAN.md, outside this row.
- F3 — closed, as in Recheck 1.

Grade: the lowest grade of the open findings is B. The follow-up rows are in docs/sverif/followups.md (SVERIF-FIX-R3-1 to R3-5).

SVERIF: B 2026-12-07 301356d5e6d8f8ff698a4db8b446fd10dad90769
