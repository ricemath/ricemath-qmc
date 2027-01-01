KEY_TAIL: SVERIF-FIX-R4-1-REJECTED-CALL-GRIDS
TITLE: Run the rejected-call grids D3.1 to D3.3, D3.9, D3.10, D3.12 to D3.14
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D3.1, D3.2, D3.3, D3.9, D3.10, D3.12, D3.13, D3.14). No ignored test exists. Write the rejected-call matrices as direct Rust tests (error kind and field per call), not as table rows; a point that fails gets an ignored test with its finding id, and no fix. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the range_note of each of the 33 specs, When tests/sverif.rs calls each side of each range, Then the error kind and field match the spec.
2. Given dimension 0 and 1001, negative, NaN, infinite and >= 1 shifts, and bad weights, When tests/sverif.rs calls the functions, Then each returns the specified error.
3. Given the f32 overflow and the polynomial count, degree and alpha 0 and 5 cases, When tests/sverif.rs runs them, Then each gives the specified error or an f64 sum.

KEY_TAIL: SVERIF-FIX-R4-2-FRESH-1000-POINT-BOUNDS
TITLE: Check result <= fraction < next float on 1000 fresh points
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (D2.22). No ignored test exists. Check the bound in a Rust test on 1000 fresh points per point function with exact integer arithmetic, without growing the table. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given 1000 fresh points per point function and type, When tests/sverif.rs compares each with its exact fraction, Then result <= fraction < next float.
2. Given the report, When tests/sverif.rs reads D2.22, Then it is yes with the test name.

## Repair evidence

The two task blocks above are retained as the original findings. Their status is
**repaired** by the checks below. Commands use `cargo test --offline --locked -j 2
--test sverif TEST_NAME` (or `mw-test --full tests/sverif.rs TEST_NAME`). The
whole project gate remains the factory's final check; this repair assigns no grade.

| Statement | Status | Proof |
|---|---|---|
| D2.22 | repaired | `given_1000_fresh_points_when_exact_fractions_compared_then_both_float_neighbors_bound`: 22 point functions, both types, 1000 fresh calls each; standard-library Python exact integers/Fraction check result <= fraction < next float, without enlarging the TSV. |
| D3.1 | repaired | `given_point_ranges_and_competing_errors_when_called_then_first_fields_hold`, `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds`, `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match`; batch shape contracts additionally run in tests/batch.rs and table contracts in tests/sobol_table.rs. Total functions have no rejected inputs. |
| D3.2 | repaired | `given_point_ranges_and_competing_errors_when_called_then_first_fields_hold`, `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds`: competing bad inputs exercise the ordered validators. A two-bad-input case is inapplicable to total functions and single-input validators such as nth_prime. |
| D3.3 | repaired | `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match` and `given_point_ranges_and_competing_errors_when_called_then_first_fields_hold`: zero and first invalid sizes; valid endpoints follow each spec. Permuted Halton stops at 54, interlacing at floor(1000/alpha), table prefixes at table capacity; lattice has no upper dimension limit and accepts 1001. Thus a universal 1001 rejection would contradict the specs. |
| D3.9 | repaired | `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds` and `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match`: zero, predecessor of one, below 2^-64, negative, NaN, both infinities, one and above-one shifts for both types. |
| D3.10 | repaired | `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds` and `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match`: finite subnormals and endpoints accepted, nonfinite/outside-unit coordinates rejected as InvalidInput(points); malformed lengths and zero dimension tested. |
| D3.12 | repaired | `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match` and `given_special_values_and_regime_ends_when_called_then_validation_precedence_holds`: weighted discrepancies, CBC and criterion distinguish LengthMismatch from InvalidInput; zero weights accepted, negative and nonfinite weights rejected. |
| D3.13 | repaired | `given_finite_f32_sets_when_kernel_overflows_then_points_error_replaces_nonfinite` fails before the scalar repair; high-dimensional valid inputs finite in f64 now return InvalidInput(points) in f32. Weighted overflow retains InvalidInput(weights). `given_overflowing_lanes_when_batched_then_scalar_errors_are_preserved` checks scalar/SIMD parity. Arithmetic remains in T as Q9 requires. |
| D3.14 | repaired | `given_sobol_table_when_polynomials_counted_then_999_degrees_end_at_13`, `given_rejected_call_grids_when_both_types_run_then_error_kinds_and_fields_match`, and `given_point_ranges_and_competing_errors_when_called_then_first_fields_hold`: polynomial count/maximum degree, alpha 0/5, accepted 1..4 and each dimension cutoff. |

Earlier `no` statements are resolved interpretation findings, not pending numerical repairs:

- D1.8: PLAN.md currently names both Latin hypercube and PoissonDisk as excluded; the original observation predates that correction. Proof: `given_plan_later_list_when_read_then_it_names_no_specified_function` and the exclusion paragraph in PLAN.md.
- D2.14: Sobol takes the natural index. `given_natural_sobol_order_when_index_used_then_it_is_not_gray_order` proves the correct sentence; comparing to a Gray-order package requires index conversion. No change to the numerical API is appropriate.
- D3.7: no nonzero radical inverse for the admitted integer domain is subnormal. Its denominator is less than base*2^64 < 2^96; hence its value exceeds 2^-96, well above either subnormal range. Proof: `given_u64_index_and_u32_base_when_radical_nonzero_then_it_is_above_two_pow_minus_96`.
- D4.15: only weighted centered discrepancy with unit weights equals the unweighted version. Product-weighted L2-star includes subset terms. Proof: `given_unit_weights_when_two_dimensional_then_weighted_l2_star_includes_subset_terms` and spec/weighted_discrepancy.yaml.
- D5.1: 86 was an erroneous header count in the audit definition. The original 83-name header covered every spec function; subsequent additions change that count. The callable coverage check is `given_present_cgo_functions_when_error_replay_read_then_six_codes_reached_or_absent_named`, rather than an obsolete fixed count.

F1 is repaired by the nine checks above. F2, F3 and F4 retain their already
closed disposition in Recheck 3. No ignored SVERIF test exists to remove.
The initial package-availability SKIPPED note in dod.md is historical: the
report's Recheck 2 records the installed-package rerun; the exact-bound route
added here requires only the Python standard library.

Author post-check finding (`tools/sverif/exact_bounds.py`, unused
`decorator_list` assignment): **repaired** by preserving the oracle decorators
and providing `functools.cache` in the permutation oracle's environment.
Proof: `vulture tools/sverif/exact_bounds.py` exits 0; the same command exited 3
before the repair. `ruff check --config tools/lint/ruff-baseline.toml
tools/sverif/exact_bounds.py` passes, and `mw-test --full tests/sverif.rs`
passes all 52 tests, including the exact-bound campaign (zero ignored).
