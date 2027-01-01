# SVERIF release audit

Date: 2027-01-01. Rechecked task base: `085e06d83829f4901bb16c88e5b4f87c5e98d783`.
The earlier audit and rechecks below are historical; the final recheck and current finding table give the present disposition.
Grade: **B**, the lowest grade of the open findings (F3, D1.8).
No numerical defect was established. B describes incomplete verification and documentation, not proof of correctness at untested inputs.
The original audited base contained the generator but neither tests/sverif.rs nor its generated TSV. The new tests preserve existing passing suites.
No implementation, spec, binding, protected fixture, oracle or shared helper was changed.

Evidence keys: G = project gate command below; S = `python3 -I tools/check_specs.py` (34 specs, 50 functions, all implemented);
L = `python3 -I tools/lint/check_fn_docs.py` (51 public functions, required sections present);
R = `cargo test --offline --locked -j 2 --test sverif`; I = same command followed by `-- --ignored`.
An existing fixture replay supports its sampled inputs only. It does not satisfy a requirement for additional fresh samples.

| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs exports all original scope functions; module replay tests compile and run in G. |
| D1.2 | yes | S checks all 50 spec functions; G compiles f32/f64 fixture consumers and signatures. |
| D1.3 | yes | src/halton.rs, hash.rs, radical.rs and lib.rs expose these helpers and MAX_DIMENSION=1000. |
| D1.4 | yes | src/error.rs has both variants, non_exhaustive, Display and core::error::Error; R reaches both. |
| D1.5 | yes | F1 (QMC-SVERIF-FIX-R3-4): rustc compile-fail probe of a foreign `Float` impl fails with E0277 on `private::Sealed`; a control probe using `Float` for f32/f64 compiles. See "D1.5 sealed-trait probe". |
| D1.6 | yes | S and public module declarations expose the additional lattice, discrepancy, permutation and Sobol APIs. |
| D1.7 | yes | Recheck 2: `python3 -I` with scipy 1.16.3 lists Halton, Sobol and discrepancy (methods CD, WD, MD, L2-star) in scipy.stats.qmc, and van_der_corput in scipy.stats._qmc; each has a crate function (D1.1). |
| D1.8 | no | F3 open, independently rechecked: PLAN.md excludes Latin hypercube but does not name PoissonDisk. R given_plan_exclusions_when_d1_8_rechecked_then_missing_poisson_disk_stays_open confirms the missing exclusion; the earlier repair claim was incorrect. |
| D1.9 | yes | PLAN.md places MultivariateNormalQMC, MultinomialQMC, QMCEngine, scale, update_discrepancy and geometric_discrepancy in neither list. Upstream namespace confirmation is D1.7. |
| D1.10 | yes | PLAN.md adjustment 2 and Q8; PROVENANCE.md; src/generated/sobol.rs identifies generated own directions. |
| D1.11 | yes | Literal scan of src for todo!, unimplemented!, unreachable!, panic! and not implemented found no hits; S finds all specs implemented. |
| D1.12 | yes | src/lib.rs declares every function module public. Extensions remain reachable through module paths. |
| D2.1 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 100 radical_inverse rows/type, 50 at bases 2, 3, 7, 7919, 65521, 4294967291 just below 2^32, 2^53, 2^64-1; route O bit equality, X float digit recursion. |
| D2.2 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 van_der_corput rows/type with n < 2^12, route O bit equality and route X scipy 1.16.3 Sobol d=1 within 2 eps. |
| D2.3 | yes | QMC-SVERIF-FIX-R3-2: tests/sverif/generated/fresh_points.tsv v4 has a D2.3 grid of 20 fresh n per type, halton_point coordinates 0..999, route O k=0 (bit-exact); R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold replays it for f32 and f64; R given_dod_grids_when_fresh_table_counted_then_each_grid_has_its_rows checks the count. |
| D2.4 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 scrambled_halton_point rows/type, route O and the full permutation table route. |
| D2.5 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 leaped_halton_point rows/type (leap 3) against halton_point(3n), O and X. |
| D2.6 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 hammersley_point rows/type, O and X. |
| D2.7 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 halton_points rows/type, each row equal to halton_point of the oracle, O and X. |
| D2.8 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 lattice_point rows/type with N in 97, 2^32+15, 2^64-59 and g in [2^63, 2^64), O bit equality and numpy X. |
| D2.9 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 korobov_generator rows/type against the integer pow-mod route. |
| D2.10 | yes | QMC-SVERIF-FIX-R3-2: tests/sverif/generated/fresh_points.tsv v4 has a D2.10 grid of 12 rows per type with shifts 1 - epsilon, below 2^-64 and 0, moduli 97, 2^32 + 15, 2^64 - 59, route O k=0; R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold replays it for f32 and f64; R given_dod_grids_when_fresh_table_counted_then_each_grid_has_its_rows checks the shifts. |
| D2.11 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 100 mix64 and 100 dimension_seed rows/type against the numpy integer formula. |
| D2.12 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 100 owen_scramble_u64 and 100 owen_van_der_corput rows/type against the numpy uint64 route. |
| D2.13 | yes | QMC-SVERIF-FIX-R3-2: tests/sverif/generated/fresh_points.tsv v4 has a D2.13 grid of 20 fresh n per type, sobol_point_u64 coordinates 0..999 against the generator's exact direction-number route (k=0) and the NumPy matrix route X; R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold replays it; R given_dod_grids_when_fresh_table_counted_then_each_grid_has_its_rows checks the count. |
| D2.14 | no | Closed interpretation finding: R given_natural_sobol_order_when_index_used_then_it_is_not_gray_order confirms natural indexing. The original Gray-order sentence is false; fresh scipy comparison with index conversion passes in R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold. Packages are available. |
| D2.15 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 owen_sobol_point rows/type against the numpy route S. |
| D2.16 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 sets/type per discrepancy, n 1..60 and dim 1..8 (all eight dims), mpmath 1.3.0 at 50 digits asserted by the generator; replay within 1024 eps 4^dim. |
| D2.17 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): scipy 1.16.3 installed at generation; the generator asserts each of the 50 sets/type within 1024 2^-52 4^dim of the exact value (tighter than 1e-9 of the scale). The gate does not rerun scipy. |
| D2.18 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 rows/type each of cbc_generator, lattice_criterion, embedded_lattice_point and _u64. |
| D2.19 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 rows/type each of interlaced_sobol_point(_u64), digital_shift_sobol_point and lms_sobol_point(_u64). |
| D2.20 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 sets/type each of star_discrepancy_1d/2d, symmetric, unanchored, weighted L2-star and weighted centered. |
| D2.21 | yes | F (tests/sverif/generated/fresh_points.tsv v3, 2500 rows/type, R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold; sizes checked by R given_dod_sample_sizes_when_fresh_table_counted_then_each_function_meets_them): 50 rows/type each of permuted_radical_inverse and permuted_halton_point against gen_permuted_halton. |
| D2.22 | yes | Repair: R given_1000_fresh_points_when_exact_fractions_compared_then_both_float_neighbors_bound. See the final recheck repair table for scope, reasons and corrected premises. |
| D3.1 | yes | Repair: R given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match; given_point_ranges_and_competing_errors_when_called_then_first_fields_hold. See the final recheck repair table for scope, reasons and corrected premises. |
| D3.2 | yes | Repair: R given_point_ranges_and_competing_errors_when_called_then_first_fields_hold; given_special_values_and_regime_ends_when_called_then_validation_precedence_holds. See the final recheck repair table for scope, reasons and corrected premises. |
| D3.3 | yes | Repair: R given_point_ranges_and_competing_errors_when_called_then_first_fields_hold; given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match (spec-specific limits, not a universal 1000 ceiling). See the final recheck repair table for scope, reasons and corrected premises. |
| D3.4 | yes | R verifies valid radical bases and invalid 0/1; tests/permuted.rs and spec/scrambled_halton.yaml check rejection outside the first 1000 primes. |
| D3.5 | yes | QMC-SVERIF-FIX-R3-2: tests/sverif/generated/fresh_points.tsv v4 has route O rows (k=0, bit-exact) at n = 0, 1, 2^32, 2^53, 2^64 - 1 for unit_from_u64, van_der_corput, radical_inverse and the nine u64 point functions and lattice_point; R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold replays them for f32 and f64; R given_dod_grids_when_fresh_table_counted_then_each_grid_has_its_rows checks each index and function. scipy has no route above 2^31 (sp cell '-'). |
| D3.6 | yes | R given_range_ends_when_called_then_values_and_error_fields_hold checks f32 predecessor-of-one bits. |
| D3.7 | no | Closed interpretation finding (R given_u64_index_and_u32_base_when_radical_nonzero_then_it_is_above_two_pow_minus_96): impossible input premise: u64 index and u32 base give nonzero radical fractions above 2^-96, above both types' subnormal ranges. |
| D3.8 | yes | QMC-SVERIF-FIX-R3-2: tests/sverif/generated/fresh_points.tsv v4 has a D3.8 grid of 6 lattice_point rows per type: N = 1, 2^64 - 1, 2^64 - 59, and n >= N = 97 reduced modulo N, route O k=0; R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold replays it; R given_dod_grids_when_fresh_table_counted_then_each_grid_has_its_rows checks the moduli. |
| D3.9 | yes | Repair: R given_special_values_and_regime_ends_when_called_then_validation_precedence_holds; given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match. See the final recheck repair table for scope, reasons and corrected premises. |
| D3.10 | yes | Repair: R given_special_values_and_regime_ends_when_called_then_validation_precedence_holds; given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match. See the final recheck repair table for scope, reasons and corrected premises. |
| D3.11 | yes | QMC-SVERIF-FIX-R3-2: tests/sverif/generated/fresh_points.tsv v4 has a D3.11 grid of 9 sets per type (unit-cube corners 0 and 1, single points, equal sets) for the four kernel discrepancies against the exact-rational closed form; R given_all_functions_when_fresh_oracles_replayed_then_shared_bounds_hold replays it; R given_dod_grids_when_fresh_table_counted_then_each_grid_has_its_rows checks the corner sets. |
| D3.12 | yes | Repair: R given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match; given_special_values_and_regime_ends_when_called_then_validation_precedence_holds. See the final recheck repair table for scope, reasons and corrected premises. |
| D3.13 | yes | Repair: R given_finite_f32_sets_when_kernel_overflows_then_points_error_replaces_nonfinite; given_overflowing_lanes_when_batched_then_scalar_errors_are_preserved (scalar and SIMD nonfinite-result rejection). See the final recheck repair table for scope, reasons and corrected premises. |
| D3.14 | yes | Repair: R given_sobol_table_when_polynomials_counted_then_999_degrees_end_at_13; given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match. See the final recheck repair table for scope, reasons and corrected premises. |
| D3.15 | yes | tests/cbc_generator.rs validation_is_atomic_and_boundaries_work; bounds and work-length errors. |
| D3.16 | yes | tests/embedded_lattice.rs replays errors, checks names/lengths and unchanged outputs for both representations/types. |
| D3.17 | yes | tests/batch.rs checks ordered validation, index bounds and overflow, preserving outputs. |
| D3.18 | yes | tests/halton.rs prime replay and prime/sieve properties cover first/last/out-of-range entries. |
| D3.19 | yes | R reaches both variants through public calls and checks Display includes the input name. |
| D3.20 | yes | tests/sobol_table.rs validates table capacity/dimension and full-u64 indices through fixture replay. |
| D4.1 | yes | R given_1000_fresh_points_when_every_point_function_runs_then_coordinates_are_in_unit_interval: 1000 fresh n per type for 26 point functions. |
| D4.2 | yes | R given_d4_2_grid_when_radical_inverse_stratified_then_each_interval_hit_once: exact route for b in {2, 3, 5, 7}, m 0..=6, every interval of width b^-m hit once; float route also checked for b = 2 (other bases truncate per Q2). |
| D4.3 | yes | R given_d4_3_grid_when_sobol_variants_checked_then_each_is_a_t_m_s_net: s 1..=4, m 0..=8, t = sum(degree - 1) read from the generated table, every elementary interval; sobol_point_u64 and owen_sobol_point, lms_sobol_point_u64, digital_shift_sobol_point at four seeds. |
| D4.4 | yes | R given_random_inputs_when_scrambled_then_sample_is_injective checks 65536 mixed inputs; tests/owen.rs scrambled_sequence_is_stratified checks first-power-of-two bins. |
| D4.5 | yes | R given_1000_fresh_inputs_when_seed_changes_then_at_least_99_percent_of_outputs_change: same seed same output; a seed change alters at least 990 of 1000 outputs for five scrambled functions. |
| D4.6 | yes | R given_fresh_indices_when_sequences_compared_then_first_coordinates_agree checks 1000 indices in natural order. |
| D4.7 | yes | R given_d4_7_coprime_grid_when_lattice_run_then_periodic_and_distinct: N 2..=64, every g coprime to N, period N at k = 1, 7 and the largest u64 k; one period distinct in 1 and 2 dimensions; under 5 s. |
| D4.8 | yes | R given_100_fresh_values_when_lattice_shifted_then_zero_shift_and_modulo_addition_hold: shift 0 equals lattice_point; shift k/2^16 equals index n+k modulo 2^16. |
| D4.9 | yes | tests/permuted.rs product/identity properties include leap one, both types. |
| D4.10 | yes | R given_d4_10_fifty_sets_when_permuted_reflected_shifted_then_discrepancies_invariant: 50 seeded sets, dim 1..=4; permutation for all four, reflection for centered, wrap-around and mixture, shift modulo 1 for wrap-around, relative 1e-12; under 5 s. |
| D4.11 | yes | R given_d4_11_fixed_seed_when_qmc_compared_with_iid_then_smaller_and_falling: one comparison, n = 256, dim 2, Sobol and Halton below iid for four discrepancies, and falling over n = 16, 64, 256, 1024. The iid set uses a fixed test seed (the oracle has no iid fixture); a sample, not a universal guarantee. |
| D4.12 | yes | R given_d4_12_random_sets_when_discrepancies_computed_then_no_negative_beyond_bound: 400 sets (random, repeated, corner), dim 1..=6; L2-star, centered and wrap-around not below -64 eps (3/2)^s. Finite property campaign as dod prescribes; not a proof for every set. |
| D4.13 | yes | tests/discrepancy.rs l2_star_square_of_the_eight_midpoints_is_one_over_768 checks the rational closed form. |
| D4.14 | yes | tests/star_discrepancy.rs midpoints_and_single_point plus marginal/geometric replay properties. |
| D4.15 | no | Closed interpretation finding (R given_unit_weights_when_two_dimensional_then_weighted_l2_star_includes_subset_terms): only unit centered weights recover the unweighted function. Product-weighted L2-star includes subset terms; spec/weighted_discrepancy.yaml defines it explicitly. |
| D4.16 | yes | R given_d4_16_grid_when_criterion_and_cbc_run_then_bounds_and_coprimality_hold: N 2..=128; criterion equals w/N^2 for dim 1, g = 1; cbc output coprime, criterion nonnegative and equal to lattice_criterion, not above Korobov a = 1; every Korobov criterion nonnegative; under 5 s. |
| D4.17 | yes | tests/embedded_lattice.rs properties compares sorted prefixes to lattice rules and fixed-point numerators. |
| D4.18 | yes | tests/radical.rs and sobol.rs conversion/coordinate-zero properties, exact fixture replay. |
| D4.19 | yes | tests/batch.rs concatenation and tests/sobol_table.rs random_indices_match_legacy_and_batch. |
| D4.20 | yes | Cargo.toml has no core dependency; src/lib.rs no_std/forbid unsafe; G builds host no_std and microcontroller target. This supports portability, not an exhaustive platform proof. |
<<<<<<< HEAD
| D5.1 | no | F3: header has 101 distinct rm_qmc callable names (83 existing and 18 ratio/integer forms); comparison finds every spec function represented. |
=======
| D5.1 | no | Closed count finding: R given_c_header_when_names_counted_then_there_are_83_callables passes (83, not 86); R given_present_cgo_functions_when_error_replay_read_then_six_codes_reached_or_absent_named checks the present binding surface and names omissions. |
>>>>>>> 23a71b44456c5c45b3bc335fd0ea9e96b9baace4
| D5.2 | yes | Header constants 0..5; capi/tests/replay.rs checks packed codes, fields, expected/got and null-detail retries. |
| D5.3 | yes | G capi/tests/replay.rs compares binding outputs to core; core independently passes fixture replays in G. |
| D5.4 | yes | wasm catalog contains every spec function; wrapper types and status/field replay are in G. |
| D5.5 | yes | G Node replay compares both precisions against native wire records and requires every catalog ID. |
| D5.6 | yes | go/sobol_table_test.go TestEveryRustFunctionHasAGoFunction plus pure Go module replays in G. |
| D5.7 | yes | F1 (QMC-SVERIF-FIX-R3-4): six-code grid in "D5.7 cgo six-code grid": codes 0, 1, 2 reached by the cgo tests; codes 3, 4, 5 not reached through cgo, with reasons; the 33 header functions that cgo does not wrap are named and checked by a test. |
| D5.8 | yes | Binding follow-up below: 100 fresh native inputs per present cgo function/type; all 37 present functions replayed. |
| D5.9 | yes | Python stub/export checks cover present functions. Binding follow-up explicitly classifies absent Hammersley/batch Halton exports; CALLS is the wire catalog, not a claim of public availability. |
| D5.10 | yes | Binding follow-up below: gate invokes Python replay for all 43 present functions, including 100 fresh inputs per function/type; two unavailable exports explicitly excluded. |
| D5.11 | yes | Present: C, wasm/JS, pure Go, cgo, Python ctypes, also Perl. Separate pyo3 and SIMD surfaces absent; not findings. |
| D5.12 | yes | Binding follow-up below: ten fresh invalid calls per precision through wasm, cgo, Python and Perl; ten direct C invalid calls/type preserve output sentinels and full detail. |
| D6.1 | yes | Closed (QMC-SVERIF-FIX-R3-1, recheck 3): the doc scan reports 0 gaps and its test passes. Earlier finding: L checks sections, not citations/precision on every item; weighted_centered_discrepancy_squared doc delegates to another item and lacks its own explicit f32 rule/citation. |
| D6.2 | yes | Closed (QMC-SVERIF-FIX-R3-1, recheck 3): the doc scan reports 0 gaps and its test passes. Earlier finding: src/discrepancy_periodic.rs wrapper docs do not explicitly state caller-type arithmetic for f32; module/implementation use T. |
| D6.3 | yes | G Rust doctests compile examples, including each of the 46 documented public functions/constructor. |
| D6.4 | yes | src/sobol.rs and Sobol-family docs identify own directions and untuned high-dimensional quality. |
| D6.5 | yes | R given_spec_citations_when_compared_with_provenance_then_read_fields_match: every citation of the 33 specs has `read: none`, a locator that is `missing` or ends "source not read", and each cited published work is a PROVENANCE.md row; see "D6.5 evidence". The historical statement that no text was read rests on these records. |
| D6.6 | yes | Closed (QMC-SVERIF-FIX-R3-1, recheck 3): given_plan_later_list_when_read_then_it_names_no_specified_function passes. Earlier finding: PLAN.md Later still includes CBC, embedded lattices, interlacing and star discrepancy; implemented specs and public modules expose them. |
| D6.7 | yes | Scan found only relative tests/data references and the search pattern quoted in dod.md; these are not machine paths. No actual machine/branch identifiers found in reviewed source/docs/specs. |
| D7.1 | yes | G check_fixtures reports 11 MANIFEST files match; tests/data headers identify oracle generators, not handwritten reference values. |
| D7.2 | yes | R given_route_o_entries_when_test_files_read_then_expected_values_come_from_oracle_tables: each of the 21 route O test files reads an oracle table; binding replays use core outputs on purpose (ABI equivalence); see "D7.2 evidence". |
| D7.3 | yes | R given_spec_bounds_and_test_tolerances_when_compared_then_each_wider_tolerance_is_a_finding compares 23 literal tolerances with the spec bounds; none is wider after QMC-SVERIF-FIX-R3-5 narrowed 6 route P literals to the spec bounds, and no narrowed test failed; see "D7.3 evidence". |
| D7.4 | yes | Literal ignore scan found none in src/tests; new tests contain assertions. No ignored numerical finding tests exist. |
| D7.5 | yes | R: every spec validation entry (route-to-test map: 102 entries) names an existing test file that names every function of its spec; see "D7.5 evidence". |
| D7.6 | yes | R given_mutants_reports_when_counted_then_each_campaign_score_is_recorded: score per campaign in "D7.6 evidence"; PLAN.md states no mutation bar; the one live mutant (CBC boundary, 1-discrepancy-lattice.md) is listed with its reason. |
| D7.7 | SKIPPED | The current session explicitly forbids the full gate (41–44 minutes exceeds its budget). Historical GATE GREEN evidence below applies to earlier heads only. The factory must run tools/gate.sh on the submitted head; no current-head gate success is claimed. |

## Findings (original audit)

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
the two-dimensional discrepancy; equality to the latter alone is not the spec contract. Header-name counting now finds 101 (83 existing and 18 ratio/integer forms), with no spec function missing.
These are audit-definition discrepancies, not demonstrated C/D/F numerical defects. Reconcile them with the owner before changing the frozen definitions.

F3 resolution (tests/sverif.rs, run by R). Each discrepancy has a regression or an explicit exclusion:
- D2.14: `given_natural_sobol_order_when_index_used_then_it_is_not_gray_order`. Natural index n differs from the Gray index n ^ (n >> 1); a Gray-order reference must convert.
- D3.7: `given_u64_index_and_u32_base_when_radical_nonzero_then_it_is_above_two_pow_minus_96`. Excluded as an unattainable premise: no subnormal result is reachable.
- D4.15: `given_unit_weights_when_two_dimensional_then_weighted_l2_star_includes_subset_terms`. Unit weights recover the unweighted value only for the centered function, within roundoff.
- D5.1: `given_c_header_when_names_counted_then_there_are_101_callables`. The current count is 101.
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
Command: `cargo test --offline --test sverif given_public_items -- --nocapture`. Output: 0 gaps; the test passes.

Row QMC-SVERIF-FIX-R3-1 (finding F2) added the f32 rule and a range contract, as `///` prose only, to the 35 items
that the earlier scan listed. The test now also requires an empty gap list, so this report lists no doc gap.

D6.1 and D6.2: **yes** by the scan: every public item states its f32 rule and a source or range contract.

The Later list of PLAN.md names no function or spec of spec/:
`given_plan_later_list_when_read_then_it_names_no_specified_function` checks it. The implemented items (digit
permutation, component-by-component construction, embedded lattice sequences, interlacing, star discrepancy)
were moved out of that list.

### D7.5 evidence

Command: `cargo test --offline --test sverif given_spec_validation -- --nocapture`.
Output: route-to-test map: 102 entries (34 specs, routes O, X and P each); every test file exists and names every function of its spec; the test passes.
Entries per test file: batch 9, cbc_generator 3, discrepancy 6, discrepancy_periodic 6, embedded_lattice 3, halton 6, hash 6,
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
Output: tolerance scan: 24 literals, 0 wider; the list is below; the test passes and fails when the list or the D7.3 verdict changes.

- tolerance: `tests/cbc_generator.rs` `fn direct_coordinates_and_zero_weights`: `25.0 * EPSILON` against `cbc_generator`: within
- tolerance: `tests/cbc_generator.rs` `fn direct_coordinates_and_zero_weights`: `25.0 * EPSILON` against `cbc_generator`: within
- tolerance: `tests/common/mod.rs` `pub`: `1e-6` against `no spec function`: within
- tolerance: `tests/discrepancy.rs` `fn centered_square_is_unchanged_by_reflecting_coordinate_0`: `7.7e-14` against `centered_discrepancy_squared`: within
- tolerance: `tests/discrepancy.rs` `fn l2_star_square_of_the_eight_midpoints_is_one_over_768`: `1e-15` against `l2_star_discrepancy_squared`: within
- tolerance: `tests/discrepancy_periodic.rs` `fn wrap_around_is_invariant_under_a_quarter_shift`: `1e-12` against `wrap_around_discrepancy_squared`: within
- tolerance: `tests/discrepancy_periodic.rs` `fn mixture_is_invariant_under_reflection_of_coordinate_2`: `1e-12` against `mixture_discrepancy_squared`: within
- tolerance: `tests/discrepancy_periodic.rs` `fn wrap_around_of_one_point_in_dimension_1_is_one_sixth`: `1e-15` against `wrap_around_discrepancy_squared`: within
- tolerance: `tests/lattice_criterion.rs` `fn cbc_agreement_properties_and_errors`: `2.0 * EPSILON` against `cbc_generator`: within
- tolerance: `tests/lattice_criterion.rs` `fn cbc_agreement_properties_and_errors`: `8.0 * EPSILON` against `cbc_generator`: within
- tolerance: `tests/lattice_criterion.rs` `fn cbc_agreement_properties_and_errors`: `25.0 * EPSILON` against `cbc_generator`: within
- tolerance: `tests/mutants_1_discrepancy_lattice.rs` `fn star_2d_open_count_is_divided_by_n`: `3.5e-15` against `star_discrepancy_2d`: within
- tolerance: `tests/mutants_9_discrepancy_float.rs` `fn wrap_around_single_point_sign`: `4.0 * EPSILON` against `wrap_around_discrepancy_squared`: within
- tolerance: `tests/properties.rs` `fn cbc_criterion_is_the_criterion_of_its_vector`: `1e-12` against `cbc_generator`: within
- tolerance: `tests/star_discrepancy.rs` `fn replay<T: Float>`: `EPSILON` against `star_discrepancy_1d`: within
- tolerance: `tests/star_discrepancy.rs` `fn midpoints_and_single_point`: `1e-15` against `star_discrepancy_1d`: within
- tolerance: `tests/star_discrepancy.rs` `fn midpoints_and_single_point`: `EPSILON` against `star_discrepancy_1d`: within
- tolerance: `tests/sverif.rs` `fn given_unit_weights_when_two_dimensional_then_weighted_l2_star_includes_subset_terms`: `16.0 * EPSILON` against `l2_star_discrepancy_squared`: within
- tolerance: `tests/sverif.rs` `fn d4_close`: `1e-12` against `no spec function`: within
- tolerance: `tests/sverif.rs` `fn given_d4_12_random_sets_when_discrepancies_computed_then_no_negative_beyond_bound`: `64.0 * EPSILON` against `l2_star_discrepancy_squared`: within
- tolerance: `tests/sverif.rs` `fn given_d4_16_grid_when_criterion_and_cbc_run_then_bounds_and_coprimality_hold`: `1e-15` against `cbc_generator`: within
- tolerance: `tests/sverif.rs` `fn given_d4_16_grid_when_criterion_and_cbc_run_then_bounds_and_coprimality_hold`: `1e-12` against `cbc_generator`: within
- tolerance: `tests/symmetric_unanchored.rs` `fn single_point<T: Float>`: `16.0 * EPSILON` against `unanchored_discrepancy_squared`: within
- tolerance: `tests/weighted_discrepancy.rs` `fn replay<T: Float>`: `128.0 * EPSILON` against `l2_star_discrepancy_squared`: within

F4 — **B**, closed (QMC-SVERIF-FIX-R3-5): the 6 wider literals were in route P property tests of tests/cbc_generator.rs, tests/discrepancy.rs, tests/lattice_criterion.rs,
tests/mutants_1_discrepancy_lattice.rs and tests/weighted_discrepancy.rs. They are not numerical defects: the route O and X replays use the spec form.
They are now the spec bounds (25.0 * EPSILON, 7.7e-14, 3.5e-15, 128.0 * EPSILON). No narrowed test failed, so no literal is recorded as a failing finding. No spec bound was weakened. The own literal of tests/sverif.rs (`1e-12`) is now `16.0 * f64::EPSILON`.

### D7.2 evidence

Command: `cargo test --offline --test sverif given_route_o_entries -- --nocapture`.
Output: route O independence: 21 test files read an oracle table (by `replay_`, `include_str!` or `tests/data`); the test passes.
This is a text check: a route O test reads its expected values from a table that tools/oracle writes, not from the crate function it checks.
Binding replays use core outputs on purpose (ABI equivalence) and are not route O.

### D6.5 evidence

Command: `cargo test --offline --test sverif given_spec_citations -- --nocapture`.
Output: citation check: 34 specs, 66 citations, 16 published works; every citation is `read: none`, no locator names text, each published work is in PROVENANCE.md.

### D7.6 evidence

Command: `cargo test --offline --test sverif given_mutants_reports -- --nocapture`.
Output: mutants campaigns: 24, live mutants 1. Score = killed / (not caught before - equivalent):

- mutants: `1-discrepancy-lattice.md`: not caught before 23, killed 7, equivalent 15, live 1, score 7/8
- mutants: `10-owen-sobol.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `11-float-exact.md`: not caught before 5, killed 0, equivalent 5, live 0, score 0/0
- mutants: `2-owen.md`: not caught before 1, killed 0, equivalent 1, live 0, score 0/0
- mutants: `3-discrepancy-lattice.md`: not caught before 20, killed 7, equivalent 13, live 0, score 7/7
- mutants: `4-sobol.md`: not caught before 1, killed 0, equivalent 1, live 0, score 0/0
- mutants: `5-float-exact.md`: not caught before 12, killed 4, equivalent 8, live 0, score 4/4
- mutants: `6-discrepancy-float.md`: not caught before 27, killed 3, equivalent 24, live 0, score 3/3
- mutants: `7-owen-sobol.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `8-discrepancy-float.md`: not caught before 23, killed 1, equivalent 22, live 0, score 1/1
- mutants: `9-discrepancy-float.md`: not caught before 24, killed 0, equivalent 24, live 0, score 0/0
- mutants: `capi-1-fraction-value.md`: not caught before 5, killed 3, equivalent 2, live 0, score 3/3
- mutants: `capi-10-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-11-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-12-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
- mutants: `capi-13-fraction-value.md`: not caught before 2, killed 0, equivalent 2, live 0, score 0/0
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

### D1.5 sealed-trait probe

QMC-SVERIF-FIX-R3-4. Test `given_foreign_float_impl_when_rustc_compiles_it_then_sealed_trait_error` writes two library
sources under `target/sverif-probe/` and compiles each with rustc against the `ricemath_qmc` rlib of the test build.
The control (`fn take<T: ricemath_qmc::Float>`, called with f64 and f32) must compile, so a failure of the probe cannot
come from a bad `--extern` path. The probe (`#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)] struct Foreign(f64)`
with `impl ricemath_qmc::Float for Foreign {}`) must fail with E0277 on `Foreign: ricemath_qmc::float::private::Sealed`.
Command: `cargo test --offline --test sverif -- given_foreign given_present_cgo`.
Output: `test result: ok. 2 passed; 0 failed; 0 ignored`.

### D5.7 cgo six-code grid

Test `given_present_cgo_functions_when_error_replay_read_then_six_codes_reached_or_absent_named` reads the C header,
`go/cgo/qmccgo.go` (the `status` mapping), `go/cgo/qmccgo_test.go` (the ten-invalid-call error replay) and this grid.
A code is "reached" only when `status` has its branch and the Go test checks the matching result; otherwise the row
must say "not reached" with a reason. The Go side runs in the gate (`go test` of go/cgo), not in this Rust test.

| Code | Name | cgo | Evidence or reason |
| --- | --- | --- | --- |
| 0 | `RM_QMC_OK` | reached | `status` returns nil for code 0; qmccgo_test.go checks `err != nil` at 12 call sites, so a success path that returned an error would fail. |
| 1 | `RM_QMC_INVALID_INPUT` | reached | `case C.RM_QMC_INVALID_INPUT` gives `*qmc.InvalidInputError`; the invalid-call replay checks that type and its name. |
| 2 | `RM_QMC_LENGTH_MISMATCH` | reached | `case C.RM_QMC_LENGTH_MISMATCH` gives `*qmc.LengthMismatchError`; the replay checks that type and its fields. |
| 3 | `RM_QMC_NULL_POINTER` | not reached | cgo `ptr` gives non-null storage for every slice and every call passes a detail struct, so C never sees a null pointer from cgo; C null checks stay in capi tests. |
| 4 | `RM_QMC_PANIC` | not reached | No safe public input makes the core panic; a manufactured panic is a safe-boundary exclusion. `status` maps it to the generic error branch. |
| 5 | `RM_QMC_UNKNOWN_ERROR` | not reached | Only a future core error variant or an unknown cg_call shape gives it; no safe call does. `status` maps it to the generic error branch. |

Absent cgo functions (in the header, not called by go/cgo/qmccgo.go), so outside the grid:
`rm_qmc_error_kind`, `rm_qmc_version`, `rm_qmc_permuted_radical_inverse`, `rm_qmc_permuted_radical_inverse_f32`,
`rm_qmc_permuted_halton_point`, `rm_qmc_permuted_halton_point_f32`, `rm_qmc_digital_shift_sobol_point`,
`rm_qmc_digital_shift_sobol_point_f32`, `rm_qmc_lms_sobol_point_u64`, `rm_qmc_lms_sobol_point`, `rm_qmc_lms_sobol_point_f32`,
`rm_qmc_embedded_lattice_point_u64`, `rm_qmc_interlaced_sobol_point_u64`, `rm_qmc_interlaced_sobol_point`,
`rm_qmc_interlaced_sobol_point_f32`. The first two are helpers (cgo decodes with `rm_qmc_error_kind_name`); the others
are the eight extension functions in their f64/f32/u64 forms. The test fails if a new unwrapped header function is not named here.

The following number forms are also absent from cgo; the forms of this language come with its own task:

- `rm_qmc_centered_discrepancy_squared_i64`
- `rm_qmc_centered_discrepancy_squared_ratio`
- `rm_qmc_l2_star_discrepancy_squared_i64`
- `rm_qmc_l2_star_discrepancy_squared_ratio`
- `rm_qmc_lattice_criterion_i64`
- `rm_qmc_lattice_criterion_ratio`
- `rm_qmc_mixture_discrepancy_squared_i64`
- `rm_qmc_mixture_discrepancy_squared_ratio`
- `rm_qmc_symmetric_discrepancy_squared_i64`
- `rm_qmc_symmetric_discrepancy_squared_ratio`
- `rm_qmc_unanchored_discrepancy_squared_i64`
- `rm_qmc_unanchored_discrepancy_squared_ratio`
- `rm_qmc_weighted_centered_discrepancy_squared_i64`
- `rm_qmc_weighted_centered_discrepancy_squared_ratio`
- `rm_qmc_weighted_l2_star_discrepancy_squared_i64`
- `rm_qmc_weighted_l2_star_discrepancy_squared_ratio`
- `rm_qmc_wrap_around_discrepancy_squared_i64`
- `rm_qmc_wrap_around_discrepancy_squared_ratio`

Finding status:
- F1 — **B**, open. Closed parts: missing mpmath and scipy (tools now present, routes replayed), the D2.x sample sizes and D1.7,
  and (QMC-SVERIF-FIX-R3-4) D1.5 and D5.7, proved by the two sections above.
  (QMC-SVERIF-FIX-R3-2) D2.3, D2.10, D2.13, D3.5, D3.8 and D3.11 are generated grids of the fresh table and pass for both types;
  D2.22, D3.1 to D3.3, D3.9, D3.10 and D3.12 to D3.14 are named as not generated, with reasons, in the table.
  Still open: the statements marked SKIPPED as "Excluded (QMC-SVERIF-FIX-R2-2)" (other D3.x grids, D4.x property grids),
  Reason: the campaign was not run; no tool is missing.
  (QMC-SVERIF-FIX-R3-5) The D6.5, D7.2, D7.3 and D7.6 audits were run: D6.5, D7.2 and D7.6 are yes, with evidence above; D7.3 is yes (F4 closed).
- F4 — **B**, closed. The 6 test tolerances were narrowed to the spec bounds; no narrowed test failed (see "D7.3 evidence").
- F2 — **B**, open. The doc scan names 35 gaps (see "D6 doc scan"); D6.1, D6.2 and D6.6 stay no. The fix edits src/ doc comments and PLAN.md, outside this row.
- F3 — closed, as in Recheck 1.

Grade: the lowest grade of the open findings is B. The follow-up rows are in docs/sverif/followups.md (SVERIF-FIX-R3-1 to R3-5).

## Recheck 3 (after QMC-SVERIF-FIX-R3-1 to R3-5)

Command: `cargo test --offline --test sverif`. Output: `test result: ok. 45 passed; 0 failed; 0 ignored`.
No test in tests/sverif.rs has `#[ignore]`, so none was removed. No finding is a numerical defect; no code was changed.
The SKIPPED statements were tried again with the oracle modules and mpmath: the nine below stay SKIPPED because each is a matrix of
rejected calls or a 1000-point campaign with no oracle value per row, not because a tool is missing.

Finding status:
- F2 — **B**, closed. D6.1, D6.2 and D6.6 are yes: the doc scan reports 0 gaps and the PLAN.md Later list names no specified function (both tests pass).
- F1 — **B**, open. D2.22, D3.1, D3.2, D3.3, D3.9, D3.10, D3.12, D3.13 and D3.14 stay SKIPPED with the reasons in the table. They have no ignored test, because no point failed.
- F3 and F4 — closed, as before.

Grade: the lowest grade of the open findings is B. The follow-up rows are in docs/sverif/followups.md (SVERIF-FIX-R4-1 and R4-2).

## Open-finding repair evidence

The nine previously skipped statements now have executable checks, named in the statement table and
the final independent recheck repair table below. Earlier recheck status paragraphs record their historical state.
The high-dimensional f32 regression failed before the repair: finite input could return
Ok(infinity) or Ok(NaN). Scalar kernels and both SIMD kernels now return InvalidInput(points)
for a nonfinite calculated result, preserving all finite results and operation order.
The 22-function, 1000-call-per-type exact-bound campaign uses streamed arguments and Python
integers/Fraction from repository oracle definitions; no checked-in reference table was enlarged.
No ignored SVERIF tests remain. This section records repairs and does not assign a grade.

Focused validation of the repair:

- `mw-test --full tests/sverif.rs`: 52 passed, 0 failed, 0 ignored; the suite also passed with `--features simd`.
- `mw-test --full tests/sverif.rs given_1000_fresh_points_when_exact`: the final standard-library checker passed in 18.42 seconds.
- Focused batch, table, discrepancy, periodic, symmetric/unanchored and weighted replays passed; the five discrepancy/lattice mutation-regression files passed with SIMD enabled.
- `cargo test --offline --locked -j 2 --workspace --lib`: core 26, C 29, WebAssembly 9 tests passed.
- `cargo test --offline --locked -j 2 --no-default-features --lib`: 25 passed.
- `cargo test --offline --locked -j 2 -p ricemath-qmc-capi --test replay`: 107 passed in 8.75 seconds.
- `cargo clippy --offline --locked -j 2 --workspace --all-targets --features simd -- -D warnings`: passed.
- Spec, function-documentation, bibliography, number-form, lint-baseline, fixture-manifest and formatting checks passed. No lint exception or tolerance was added.
- The full `tools/gate.sh` is reserved for the factory by the session instructions and was not run here.


SVERIF: B 2026-12-09 3b779e1bfd5bafb2d02dc5b91247fb484a4066f4

## Final independent recheck (2027-01-01)

Audited checkout: `046f4de6e9f1ddf5b8ca387a9998a7931255bf23`; task base: `085e06d83829f4901bb16c88e5b4f87c5e98d783`.
Command: `nice -n 10 mw-test --full tests/sverif.rs`. Before report edits: 52 passed, 0 failed, 0 ignored (13.38 seconds in the test binary). This reruns all nine previously skipped coverage statements, the interpretation regressions, documentation checks and tolerance scan; the word repaired alone was not accepted as evidence.

### Independently rechecked repairs

| Statement | Status | Proof |
|---|---|---|
| D2.22 | closed | `given_1000_fresh_points_when_exact_fractions_compared_then_both_float_neighbors_bound`: 22 point functions, both types, 1000 fresh calls each; standard-library Python exact integers/Fraction check result <= fraction < next float, without enlarging the TSV. |
| D3.1 | closed | `given_point_ranges_and_competing_errors_when_called_then_first_fields_hold`, `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds`, `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match`; batch shape contracts additionally run in tests/batch.rs and table contracts in tests/sobol_table.rs. Total functions have no rejected inputs. |
| D3.2 | closed | `given_point_ranges_and_competing_errors_when_called_then_first_fields_hold`, `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds`: competing bad inputs exercise the ordered validators. A two-bad-input case is inapplicable to total functions and single-input validators such as nth_prime. |
| D3.3 | closed | `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match` and `given_point_ranges_and_competing_errors_when_called_then_first_fields_hold`: zero and first invalid sizes; valid endpoints follow each spec. Permuted Halton stops at 54, interlacing at floor(1000/alpha), table prefixes at table capacity; lattice has no upper dimension limit and accepts 1001. Thus a universal 1001 rejection would contradict the specs. |
| D3.9 | closed | `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds` and `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match`: zero, predecessor of one, below 2^-64, negative, NaN, both infinities, one and above-one shifts for both types. |
| D3.10 | closed | `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds` and `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match`: finite subnormals and endpoints accepted, nonfinite/outside-unit coordinates rejected as InvalidInput(points); malformed lengths and zero dimension tested. |
| D3.12 | closed | `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match` and `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds`: weighted discrepancies, CBC and criterion distinguish LengthMismatch from InvalidInput; zero weights accepted, negative and nonfinite weights rejected. |
| D3.13 | closed | `given_finite_f32_sets_when_kernel_overflows_then_points_error_replaces_nonfinite` fails before the scalar repair; high-dimensional valid inputs finite in f64 now return InvalidInput(points) in f32. Weighted overflow retains InvalidInput(weights). `given_overflowing_lanes_when_batched_then_scalar_errors_are_preserved` checks scalar/SIMD parity. Arithmetic remains in T as Q9 requires. |
| D3.14 | closed | `given_sobol_table_when_polynomials_counted_then_999_degrees_end_at_13`, `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match`, and `given_point_ranges_and_competing_errors_when_called_then_first_fields_hold`: polynomial count/maximum degree, alpha 0/5, accepted 1..4 and each dimension cutoff. |

D3.1/D3.2 use the spec-specific valid ranges and ordered errors. D3.3 uses each API limit, including caller-supplied lattice dimensions, table capacity and interlacing order; it does not impose a universal dimension ceiling. D3.13 now rejects a calculated nonfinite f32 discrepancy with InvalidInput(points); it does not claim f64 accumulation.

### Previously false statements and skipped package routes

- D1.8 remains no: direct reading of the PLAN.md exclusion paragraph finds Latin hypercube and no PoissonDisk. The old follow-up asserted both were named; its cited Later-list test only checked that implemented functions were absent and could not establish that claim. The new D1.8 test checks the actual exclusion text and preserves the open finding.
- D2.14 remains no as originally written: the Sobol API takes the natural index. Its regression and converted-index scipy comparisons pass, closing the interpretation finding without changing the numerical contract.
- D3.7 remains no as originally written: denominator < base * 2^64 < 2^96, so a positive numerator cannot give a subnormal radical fraction in either type. The dedicated regression passes; the premise is unattainable.
- D4.15 remains no as originally written: the unit-weight centered identity holds, while weighted L2-star contains subset terms. The dedicated two-dimensional regression passes.
- D5.1 remains no as originally written: the header-count regression passes with 83 callables, rather than the definition's 86. The cgo surface check also passes and records omissions explicitly.
- The historical package SKIPPED notes in dod.md and earlier report sections were retried: `python3 -I -c 'import mpmath'` succeeds. Installed versions are mpmath 1.3.0, NumPy 2.3.5 and scipy 1.16.3. Namespace queries confirm Halton, Sobol, LatinHypercube, PoissonDisk, MultivariateNormalQMC, MultinomialQMC, QMCEngine, scale, update_discrepancy, geometric_discrepancy and discrepancy; van_der_corput is present in scipy.stats._qmc. Calls to all four discrepancy methods succeed. No package source, upstream Sobol table or excluded source was read. The fresh-table provenance/package-route and complete replay tests pass.
- D7.7 is the only current SKIPPED table row: the factory runs the full gate. This is pending validation, not evidence of a failing gate and not a numerical finding.

### Final focused validation

- `nice -n 10 mw-test --full tests/sverif.rs -- given_current_findings given_closed_findings given_plan_exclusions`: 3 passed, 0 failed, 0 ignored; verifies the last-line grade, closed repair evidence and the remaining exclusion finding after the report edits.
- `nice -n 10 mw-test --full tests/sverif.rs tests/batch.rs tests/sobol_table.rs --no-default-features`: exit 0; SVERIF 54 passed, 0 failed, 0 ignored (16.88 seconds in the test binary); batch and Sobol-table binaries also pass.
- `nice -n 10 mw-test --full tests/sverif.rs --features simd`: 54 passed, 0 failed, 0 ignored (11.12 seconds in the test binary).
- `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif --features simd -- -D warnings`: exit 0.
- `cargo fmt --all --check`, `git diff --check`, and `python3 -I tools/parts.py --check`: exit 0.
- `python3 -I tools/check_pages.py`, `python3 -I tools/check_specs.py`, `python3 -I tools/bibliography.py --check`, `python3 -I tools/lint/check_fn_docs.py`, `python3 -I tools/check_fixtures.py`, `python3 -I tools/lint/check_lints.py`, `python3 -I tools/check_basics.py`, and `python3 -I tools/check_plain_words.py`: exit 0. Current counts: 34 specs, 50 functions, 51 documented public functions, 11 manifest files, 50 function pages.
- `ruff check --config tools/lint/ruff-baseline.toml tools/sverif/exact_bounds.py` and `vulture tools/sverif/exact_bounds.py`: exit 0, no finding.

## Current finding status

| Finding | Status | Grade | Evidence and disposition |
|---|---|---|---|
| F1 | closed | B | All nine coverage repairs pass in the complete SVERIF test run; see the independently rechecked repair table. Package routes are available and replayed. |
| F2 | closed | B | R given_public_items_when_doc_comments_scanned_then_rules_are_stated_or_gaps_reported and given_plan_later_list_when_read_then_it_names_no_specified_function pass; doc scan has zero gaps. |
| F3 | open | B | D1.8 is still unsupported: PLAN.md does not name PoissonDisk as excluded. The other four interpretation/count discrepancies have passing dedicated regressions described above. No library change is authorized in this recheck. |
| F4 | closed | B | R given_spec_bounds_and_test_tolerances_when_compared_then_each_wider_tolerance_is_a_finding passes: no wider tolerance. No check or bound was weakened. |

The lowest open grade is B. There is no finding blocked by a prohibited source; the remaining work is an explicit scope decision and its documentation. No library code, frozen definition, oracle or generated reference value was changed.

SVERIF: B 2027-01-01 085e06d83829f4901bb16c88e5b4f87c5e98d783
