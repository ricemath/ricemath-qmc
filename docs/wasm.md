# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module ABI and 21 discrepancy, hash, lattice and Owen calls | done |
| 2 | Radical, Halton, permuted and Sobol numbered calls | done |
| 3 | JavaScript wrapper | done |
| 4 | Types and fixture replay in the gate | done |
| 5 | Wrapper documentation and example | done |

## Install from npm

Use Node 22 or later. Install the package from the npm registry:

```sh
npm install @ricemath/qmc
```

The npm page is https://www.npmjs.com/package/@ricemath/qmc.
The package is an ES module. `load()` with no argument reads the `qmc.wasm` file of the package.
The source repository is https://github.com/ricemath/ricemath-qmc.

## Build from source


The owner installs the Rust target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build offline:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-qmc-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_qmc_wasm.wasm`.
No package installation or binding generator is needed.

## Use from Node

Use Node 22 and import the local ES module. `load` accepts bytes, not a path or URL;
read the built module before calling it. From the repository root:

```js
import { readFileSync } from "node:fs";
import { load } from "./wasm/js/qmc.js";

const m = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_qmc_wasm.wasm"));
console.log(m.f64.vanDerCorput(5n));
```

Choose `m.f64` or `m.f32`, then call a camelCase member listed below.
Use `BigInt` for u64 arguments to preserve all 64 bits; u64 results are `BigInt`.
The [example](#example) shows point arrays and handling `QmcError`.

## Rules

- Use one module instance per thread (or JavaScript worker). Each instance owns mutable argument,
  result and error buffers; calls on an instance must be sequential.
- The WebAssembly import list is empty: instantiate with `{}`. The wrapper has no imports or network
  access; the Node example imports only `node:fs` and the local wrapper.
- The `f32` calls round float inputs to f32 and return f32 results widened to JavaScript numbers.
  Point coordinates truncate exact fractions in the chosen precision, so they stay below 1.
- The argument buffer and each list length are limited to 16,777,216 values. Scalar controls and
  inserted length prefixes also occupy argument slots. Core dimension and shape limits still apply.
  Malformed calls and excessive lengths throw `QmcError` with status 100 (`bad_call`).
- A panic traps as a `WebAssembly.RuntimeError`; it is not a `QmcError` status.
- The package `@ricemath/qmc` is on npm (see Install from npm). To use the source tree, use the local wrapper and a built module.

## Module ABI

The module has no imports and uses a plain C ABI, without wasm-bindgen.
All addresses and counts are u32; addresses are byte offsets into exported `memory`.

| Export | Arguments | Result |
|---|---|---|
| `rm_qmc_wasm_args` | count | Argument buffer address; zero for excessive count |
| `rm_qmc_wasm_call`, `rm_qmc_wasm_call_f32` | function number | i32 status |
| `rm_qmc_wasm_result_ptr`, `rm_qmc_wasm_result_len` | none | Result address, slot count |
| `rm_qmc_wasm_error_ptr` | none | Error record address |
| `rm_qmc_wasm_function_count` | none | 45 |
| `rm_qmc_wasm_function_name` | function number | Static C string address; zero for unknown |
| `rm_qmc_wasm_status_name` | status | Static C string address |
| `rm_qmc_wasm_version` | none | Static C string address |

Call `args(count)`, obtain a fresh memory view, write count little-endian f64 slots,
then call one precision export. Read results only on status zero, using a fresh view:
allocation can grow memory. Arguments, results and error storage belong to the module;
copy them before the next allocation or call. Strings are static and null terminated.
The f32 call rounds every float input to f32 and widens float results to f64.
Every u64 input/output uses its bit pattern in an f64 slot, even for small integers;
use a DataView or BigUint64Array, not numeric conversion. The wrapper exposes BigInt.
Other integers are exact nonnegative numeric values; lengths are at most 16777216.
The table gives the wire order: scalar controls precede slices, `…` means the remainder,
and a length prefix separates adjacent slices. Scratch and output buffers are allocated
internally; only meaningful outputs are returned. CBC returns its generator then criterion.

Status is 0 on success, the [C error code](c-api.md) on core failure,
or 100 (`bad_call`) for malformed counts, unknown/unavailable calls or oversized lists.
Failures empty the result list. Successful calls clear the error record.
The error record is the C `rm_qmc_error_detail`: 208 bytes, alignment 8;
code i32 at 0, set u32 at 4, expected/found/index u64 at 8/16/24,
expected_value/found_value f64 at 32/40, field UTF-8 bytes[32] at 48,
and reason UTF-8 bytes[128] at 80. Numeric flags and encoding match the C library.

Function numbers 0 through 42 preserve the original API; interlaced Sobol calls
are appended at 43 and 44. Names omit `rm_qmc_`.
Table calls construct a fresh `SobolTable<64>` with the supplied dimension (1 to 64);
point output lengths may select a nonempty prefix, and batches require count times dim.
Exact fractions return four u64 bit slots: num_lo, num_hi, den_lo, den_hi.

| Number | Function | Argument slots | Result slots |
|---|---|---|---|
| 0 | `radical_inverse` | n, base | value |
| 1 | `van_der_corput` | n | value |
| 2 | `unit_from_u64` | x | value |
| 3 | `owen_van_der_corput` | n, seed | value |
| 4 | `nth_prime` | j | prime (numeric u32) |
| 5 | `mix64` | x | u64 |
| 6 | `dimension_seed` | seed, j | u64 |
| 7 | `owen_scramble_u64` | x, seed | u64 |
| 8 | `halton_point` | n, out_len | point[] |
| 9 | `scrambled_radical_inverse` | n, base, seed | value |
| 10 | `scrambled_halton_point` | n, seed, out_len | point[] |
| 11 | `leaped_halton_point` | n, leap, out_len | point[] |
| 12 | `owen_sobol_point` | n, seed, out_len | point[] |
| 13 | `hammersley_point` | i, n_points, out_len | point[] |
| 14 | `halton_points` | start, dim, out_len | points[] |
| 15 | `korobov_generator` | a, n_points, out_len | u64[] |
| 16 | `lattice_point` | n, n_points, out_len, generator… | point[] |
| 17 | `shifted_lattice_point` | n, n_points, out_len, generator_len, generator…, shift… | point[] |
| 18 | `sobol_point` | n, out_len | point[] |
| 19 | `sobol_point_u64` | n, out_len | u64[] |
| 20 | `sobol_point_u64_with` | dim, n, out_len | u64[] |
| 21 | `sobol_point_with` | dim, n, out_len | point[] |
| 22 | `sobol_points_with` | dim, start, count, out_len | point[] |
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
| 36 | `radical_inverse_exact` | n, base | num_lo, num_hi, den_lo, den_hi (u64) |
| 37 | `embedded_lattice_point_u64` | i, m_max, out_len, generator… | u64[] |
| 38 | `permuted_radical_inverse` | n, base, seed | value |
| 39 | `permuted_halton_point` | n, seed, out_len | point[] |
| 40 | `digital_shift_sobol_point` | n, seed, out_len | point[] |
| 41 | `lms_sobol_point_u64` | n, seed, out_len | u64[] |
| 42 | `lms_sobol_point` | n, seed, out_len | point[] |
| 43 | `interlaced_sobol_point_u64` | n, alpha, out_len | u64[] |
| 44 | `interlaced_sobol_point` | n, alpha, out_len | point[] |

## JavaScript wrapper

`wasm/js/qmc.js` is an ES module for Node 22 and browsers. It imports only the generated table `wasm/js/qmc.forms.js` next to it, and has no `require` and no network
access, and it computes nothing: every number comes from the module. `wasm/js/qmc.d.ts` holds the
declarations (`wasm/js/qmc.forms.d.ts` has the types of the f32 and ratio forms) and `wasm/js/package.json` names the package `@ricemath/qmc`.

Exports:

- `STATUS`: frozen object with the C kinds (`OK` 0, `INVALID_INPUT` 1, `LENGTH_MISMATCH` 2,
  `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5) and `BAD_CALL` 100.
- `QmcError`: extends `Error`; members `status` (full code), `code` (kind name), `input` (the field of the
  error record) and `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It resolves to a
  frozen object with exactly `version`, `exports`, `functionNames`, `f64` and `f32`. A function number is
  the index of its name in `functionNames`.

Each precision object (`f64`, `f32`) has `call(name, args)` and one camelCase member per function.
`args` is the list of the member arguments in order. An unknown name throws `QmcError` with status 100 and
makes no call. The members come from one table. A u64 argument is a `BigInt` or an integer number; a u64
result is a `BigInt`. A list result is a frozen array.

| Result | Value |
|---|---|
| `radicalInverseExact` | frozen `{ num_lo, num_hi, den_lo, den_hi }` of `BigInt` |
| `cbcGenerator` | frozen `{ generator, criterion }` |

Members (function name in snake case, as in the table above): `radicalInverse`, `vanDerCorput`,
`unitFromU64`, `owenVanDerCorput`, `nthPrime`, `mix64`, `dimensionSeed`, `owenScrambleU64`, `haltonPoint`,
`scrambledRadicalInverse`, `scrambledHaltonPoint`, `leapedHaltonPoint`, `owenSobolPoint`,
`hammersleyPoint`, `haltonPoints`, `korobovGenerator`, `latticePoint`, `shiftedLatticePoint`, `sobolPoint`, `sobolPointU64`,
`sobolPointU64With`, `sobolPointWith`, `sobolPointsWith`, the six `...DiscrepancySquared` functions,
`weightedL2StarDiscrepancySquared`, `weightedCenteredDiscrepancySquared`, `starDiscrepancy1d`,
`starDiscrepancy2d`, `cbcGenerator`, `latticeCriterion`, `embeddedLatticePoint`, `radicalInverseExact`,
`embeddedLatticePointU64`, `permutedRadicalInverse`, `permutedHaltonPoint`, `digitalShiftSobolPoint`,
`lmsSobolPointU64`, `lmsSobolPoint`, `interlacedSobolPointU64` and `interlacedSobolPoint`.

## Example

[wasm/js/example.mjs](../wasm/js/example.mjs) calls five members from different modules,
including an f32 point, then prints the status, code, input and reason of a domain error.
Every result comes from the WebAssembly module. Run from the repository root after building:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_qmc_wasm.wasm
```

The gate runs this example and compares its output with the captured block below.
With Node or the Rust target absent, the WebAssembly steps print `SKIPPED:`.

<!-- expected output of wasm/js/example.mjs -->
```text
vanDerCorput: 0.625
haltonPoint (f32): 0.625 0.7777777314186096 0.03999999910593033
latticePoint: 0.033707865168539325 0.8539325842696629
centeredDiscrepancySquared: 0.02083333333333326
mix64: 16294208416658607535
error: status=513 code=invalid_input input=base reason=must be at least 2
```

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. With Node and `wasm32-unknown-unknown`, it builds and copies the module
into `target/wasm/`; otherwise the step prints `SKIPPED:`. The type check compares value exports and
`Functions` members in both directions, and checks that the package is private with no dependencies.

The native example includes all 25 TSV files under `tests/fixtures/` and `tests/data/`, with an `R` line
per row. Cases and sets also supply lattice and discrepancy calls; extra lines cover tables and integers.
Tab-separated fields are `R`, precision, function number, source row, arguments, results, status and field.
Slots are comma-separated 16-digit hex values (`-` means empty); f32 results widen to f64. `END <count>`
terminates the stream. Both scripts reuse successful identical calls per file to keep tests under a minute.
Node compares every line's bits (including NaN payloads), status and field, requires all function numbers
and the exact count, rejects module imports, and prints at most 20 differences. It also compares three
named members against wrapper `call`. The native command uses an optimized development build.
