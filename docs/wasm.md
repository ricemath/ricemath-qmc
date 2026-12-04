# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module ABI and 21 discrepancy, hash, lattice and Owen calls | Implemented |
| 2 | Remaining numbered calls | Pending |
| 3 | JavaScript wrapper | Pending |
| 4 | Types and fixture replay in the gate | Pending |
| 5 | Wrapper documentation and example | Pending |

## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-qmc-wasm`.
The module has no imports and uses a plain C ABI, without wasm-bindgen.
All addresses and counts are u32; addresses are byte offsets into exported `memory`.

| Export | Arguments | Result |
|---|---|---|
| `rm_qmc_wasm_args` | count | Argument buffer address; zero for excessive count |
| `rm_qmc_wasm_call`, `rm_qmc_wasm_call_f32` | function number | i32 status |
| `rm_qmc_wasm_result_ptr`, `rm_qmc_wasm_result_len` | none | Result address, slot count |
| `rm_qmc_wasm_error_ptr` | none | Error record address |
| `rm_qmc_wasm_function_count` | none | 43 |
| `rm_qmc_wasm_function_name` | function number | Static C string address; zero for unknown |
| `rm_qmc_wasm_status_name` | status | Static C string address |
| `rm_qmc_wasm_version` | none | Static C string address |

Call `args(count)`, obtain a fresh memory view, write count little-endian f64 slots,
then call one precision export. Read results only on status zero, using a fresh view:
allocation can grow memory. Arguments, results and error storage belong to the module;
copy them before the next allocation or call. Strings are static and null terminated.
The f32 call rounds every float input to f32 and widens float results to f64.
Every u64 input/output uses its bit pattern in an f64 slot, even for small integers;
use a DataView or BigUint64Array, not numeric conversion. A future wrapper exposes BigInt.
Other integers are exact nonnegative numeric values; lengths are at most 16777216.
The table gives the wire order: scalar controls precede slices, `…` means the remainder,
and a length prefix separates adjacent slices. Scratch and output buffers are allocated
internally; only meaningful outputs are returned. CBC returns its generator then criterion.

Status is 0 on success, the [C error code](c-api.md#error-codes) on core failure,
or 100 (`bad_call`) for malformed counts, unknown/unavailable calls or oversized lists.
Failures empty the result list. Successful calls clear the error record.
The error record is the C `rm_qmc_error_detail`: 208 bytes, alignment 8;
code i32 at 0, set u32 at 4, expected/found/index u64 at 8/16/24,
expected_value/found_value f64 at 32/40, field UTF-8 bytes[32] at 48,
and reason UTF-8 bytes[128] at 80. Numeric flags and encoding match the C library.

Function numbers follow first C source exports, ignoring f32 duplicates, code helpers
and table initialization (part 2 will construct tables for its calls). The last five
names reserve part 2 exports; interlaced Sobol additions after the pinned API are excluded.
Names omit `rm_qmc_`. Pending calls return 100.

| Number | Function | Argument slots | Result slots |
|---|---|---|---|
| 0 | `radical_inverse` | Pending part 2 | Pending |
| 1 | `van_der_corput` | Pending part 2 | Pending |
| 2 | `unit_from_u64` | Pending part 2 | Pending |
| 3 | `owen_van_der_corput` | n, seed | value |
| 4 | `nth_prime` | Pending part 2 | Pending |
| 5 | `mix64` | x | u64 |
| 6 | `dimension_seed` | seed, j | u64 |
| 7 | `owen_scramble_u64` | x, seed | u64 |
| 8 | `halton_point` | Pending part 2 | Pending |
| 9 | `scrambled_radical_inverse` | Pending part 2 | Pending |
| 10 | `scrambled_halton_point` | Pending part 2 | Pending |
| 11 | `leaped_halton_point` | Pending part 2 | Pending |
| 12 | `owen_sobol_point` | Pending part 2 | Pending |
| 13 | `hammersley_point` | Pending part 2 | Pending |
| 14 | `halton_points` | Pending part 2 | Pending |
| 15 | `korobov_generator` | a, n_points, out_len | u64[] |
| 16 | `lattice_point` | n, n_points, out_len, generator… | point[] |
| 17 | `shifted_lattice_point` | n, n_points, out_len, generator_len, generator…, shift… | point[] |
| 18 | `sobol_point` | Pending part 2 | Pending |
| 19 | `sobol_point_u64` | Pending part 2 | Pending |
| 20 | `sobol_point_u64_with` | Pending part 2 | Pending |
| 21 | `sobol_point_with` | Pending part 2 | Pending |
| 22 | `sobol_points_with` | Pending part 2 | Pending |
| 23 | `l2_star_discrepancy_squared` | dim, points… | value |
| 24 | `centered_discrepancy_squared` | dim, points… | value |
| 25 | `wrap_around_discrepancy_squared` | dim, points… | value |
| 26 | `mixture_discrepancy_squared` | dim, points… | value |
| 27 | `symmetric_discrepancy_squared` | dim, points… | value |
| 28 | `unanchored_discrepancy_squared` | dim, points… | value |
| 29 | `weighted_l2_star_discrepancy_squared` | dim, points_len, points…, weights… | value |
| 30 | `weighted_centered_discrepancy_squared` | dim, points_len, points…, weights… | value |
| 31 | `star_discrepancy_1d` | work_len, points… | value |
| 32 | `star_discrepancy_2d` | work_len, points… | value |
| 33 | `cbc_generator` | n_points, out_len, work_len, weights… | generator u64[], criterion |
| 34 | `lattice_criterion` | n_points, generator_len, generator…, weights… | value |
| 35 | `embedded_lattice_point` | i, m_max, out_len, generator… | point[] |
| 36 | `radical_inverse_exact` | Pending part 2 | Pending |
| 37 | `embedded_lattice_point_u64` | i, m_max, out_len, generator… | u64[] |
| 38 | `permuted_radical_inverse` | Pending part 2 | Pending |
| 39 | `permuted_halton_point` | Pending part 2 | Pending |
| 40 | `digital_shift_sobol_point` | Pending part 2 | Pending |
| 41 | `lms_sobol_point_u64` | Pending part 2 | Pending |
| 42 | `lms_sobol_point` | Pending part 2 | Pending |
