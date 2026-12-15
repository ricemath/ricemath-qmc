# Excel add-in (Office.js)

## Status

The add-in is not published: it is not on AppSource and not on npm. The manifest URLs are placeholders.
The add-in runs on Excel for the web, on Mac and on Windows. A native XLL for Windows follows;
see [docs/excel-xll.md](excel-xll.md). Both use the namespace `QMC`: load only one of them.

## Functions

Every function is a custom function in the namespace `QMC`. A formula is `=QMC.<ID>(...)`.
All results are dimensionless. The add-in uses double precision only; there is no single-precision function.
Each function calls the Rust function of the same name in snake case (`ricemath_qmc::<name>`)
through the WebAssembly module. A range argument is read in row order. A point-list result spills.

Argument legend: `u64` is a whole number from 0 to 2^64 - 1; give a number up to 2^53, or digit text
above 2^53. `int` is a whole number. `range` is a range of numbers. All arguments are unitless;
a count is a whole number.

| Excel name | Arguments and ranges | Rust function |
|---|---|---|
| `QMC.WEIGHTED_L2_STAR_DISCREPANCY_SQUARED` | points (range, one point per row, in [0, 1]), dim (int, at least 1), weights (range, finite, not negative) | `weighted_l2_star_discrepancy_squared` |
| `QMC.WEIGHTED_CENTERED_DISCREPANCY_SQUARED` | points (range, in [0, 1]), dim (int, at least 1), weights (range, finite, not negative) | `weighted_centered_discrepancy_squared` |
| `QMC.SYMMETRIC_DISCREPANCY_SQUARED` | points (range, in [0, 1]), dim (int, at least 1) | `symmetric_discrepancy_squared` |
| `QMC.UNANCHORED_DISCREPANCY_SQUARED` | points (range, in [0, 1]), dim (int, at least 1) | `unanchored_discrepancy_squared` |
| `QMC.L2_STAR_DISCREPANCY_SQUARED` | points (range, in [0, 1]), dim (int, at least 1) | `l2_star_discrepancy_squared` |
| `QMC.CENTERED_DISCREPANCY_SQUARED` | points (range, in [0, 1]), dim (int, at least 1) | `centered_discrepancy_squared` |
| `QMC.STAR_DISCREPANCY_1D` | points (range, in [0, 1]), work (int, length of the work area) | `star_discrepancy_1d` |
| `QMC.STAR_DISCREPANCY_2D` | points (range, one pair per row, in [0, 1]), work (int, length of the work area) | `star_discrepancy_2d` |
| `QMC.WRAP_AROUND_DISCREPANCY_SQUARED` | points (range, in [0, 1]), dim (int, at least 1) | `wrap_around_discrepancy_squared` |
| `QMC.MIXTURE_DISCREPANCY_SQUARED` | points (range, in [0, 1]), dim (int, at least 1) | `mixture_discrepancy_squared` |
| `QMC.MIX64` | x (u64) | `mix64` |
| `QMC.DIMENSION_SEED` | seed (u64), j (int) | `dimension_seed` |
| `QMC.LATTICE_POINT` | n (int), n_points (int, at least 1), generator (range of whole numbers), out (int, dimension) | `lattice_point` |
| `QMC.KOROBOV_GENERATOR` | a (int), n_points (int, at least 1), out (int, length) | `korobov_generator` |
| `QMC.SHIFTED_LATTICE_POINT` | n (int), n_points (int, at least 1), generator (range of whole numbers), shift (range, in [0, 1)), out (int, dimension) | `shifted_lattice_point` |
| `QMC.CBC_GENERATOR` | n_points (int, at least 1), weights (range, finite, not negative), out (int, length), work (int, length) | `cbc_generator` |
| `QMC.LATTICE_CRITERION` | n_points (int, at least 1), generator (range of whole numbers), weights (range, finite, not negative) | `lattice_criterion` |
| `QMC.EMBEDDED_LATTICE_POINT` | i (int), m_max (int, largest level), generator (range of whole numbers), out (int, dimension) | `embedded_lattice_point` |
| `QMC.EMBEDDED_LATTICE_POINT_U64` | i (int), m_max (int, largest level), generator (range of whole numbers), out (int, dimension) | `embedded_lattice_point_u64` |
| `QMC.OWEN_SCRAMBLE_U64` | x (u64), seed (u64) | `owen_scramble_u64` |
| `QMC.OWEN_VAN_DER_CORPUT` | n (int), seed (u64) | `owen_van_der_corput` |
| `QMC.RADICAL_INVERSE_EXACT` | n (int), base (int, at least 2) | `radical_inverse_exact` |
| `QMC.RADICAL_INVERSE` | n (int), base (int, at least 2) | `radical_inverse` |
| `QMC.VAN_DER_CORPUT` | n (int) | `van_der_corput` |
| `QMC.UNIT_FROM_U64` | x (u64, fixed-point numerator in 2^-64 units) | `unit_from_u64` |
| `QMC.NTH_PRIME` | j (int, 0 to 999) | `nth_prime` |
| `QMC.HALTON_POINT` | n (u64), out (int, 1 to 1000) | `halton_point` |
| `QMC.SOBOL_POINT` | n (u64), out (int, 1 to 1000) | `sobol_point` |
| `QMC.SOBOL_POINT_U64` | n (u64), out (int, 1 to 1000) | `sobol_point_u64` |
| `QMC.SCRAMBLED_RADICAL_INVERSE` | n (u64), base (one of the first 1000 primes, 2 to 7919), seed (u64) | `scrambled_radical_inverse` |
| `QMC.PERMUTED_RADICAL_INVERSE` | n (u64), base (one of the first 54 primes, 2 to 251), seed (u64) | `permuted_radical_inverse` |
| `QMC.SCRAMBLED_HALTON_POINT` | n (u64), seed (u64), out (int, 1 to 1000) | `scrambled_halton_point` |
| `QMC.PERMUTED_HALTON_POINT` | n (u64), seed (u64), out (int, 1 to 54) | `permuted_halton_point` |
| `QMC.LEAPED_HALTON_POINT` | n (u64), leap (u64, at least 1), out (int, 1 to 1000) | `leaped_halton_point` |
| `QMC.OWEN_SOBOL_POINT` | n (u64), seed (u64), out (int, 1 to 1000) | `owen_sobol_point` |
| `QMC.DIGITAL_SHIFT_SOBOL_POINT` | n (u64), seed (u64), out (int, 1 to 1000) | `digital_shift_sobol_point` |
| `QMC.LMS_SOBOL_POINT_U64` | n (u64), seed (u64), out (int, 1 to 1000) | `lms_sobol_point_u64` |
| `QMC.LMS_SOBOL_POINT` | n (u64), seed (u64), out (int, 1 to 1000) | `lms_sobol_point` |
| `QMC.INTERLACED_SOBOL_POINT_U64` | n (u64), alpha (int, 1 to 4), out (int, 1 to 1000) | `interlaced_sobol_point_u64` |
| `QMC.INTERLACED_SOBOL_POINT` | n (u64), alpha (int, 1 to 4), out (int, 1 to 1000) | `interlaced_sobol_point` |
| `QMC.SOBOL_POINT_U64_WITH` | table (int, 1 to 64), n (u64), out (int, 1 to table) | `sobol_point_u64_with` |
| `QMC.SOBOL_POINT_WITH` | table (int, 1 to 64), n (u64), out (int, 1 to table) | `sobol_point_with` |
| `QMC.SOBOL_POINTS_WITH` | table (int, 1 to 64), start (u64), count (int, 0 to 16777216), out (int, count times table, at most 16777216) | `sobol_points_with` |
| `QMC.HAMMERSLEY_POINT` | i (u64), n_points (u64, at least 1), out (int, 1 to 1000) | `hammersley_point` |
| `QMC.HALTON_POINTS` | start (u64), dim (int, 1 to 1000), out (int, 0 to 16777216, divisible by dim) | `halton_points` |

A `u64` result above 2^53 is digit text, so that Excel keeps every digit.

## Errors

| Cause | Excel error | Hover message |
|---|---|---|
| The core rejects an input (status `invalid_input` or `length_mismatch`), or an argument is not a valid whole number | `#NUM!` | `invalid input: <argument name>` |
| Any other status, for example `bad_call` for a list longer than 16777216 values | `#VALUE!` | `<status name>: <reason>` |

The message names the argument. In Excel, the add-in passes the error code and the message to
`CustomFunctions.Error`; Excel shows the message when the user points at the cell.
A call before the module is loaded throws a plain error with the text `the QMC engine is not loaded`.

## How it works

- One shared runtime page (`excel/src/functions.html`) loads the WebAssembly module of the
  [JavaScript wrapper](wasm.md) once, then registers every function with `CustomFunctions.associate`.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts`
  (`@customfunction`, `@param`, `@returns`). Do not edit it by hand; the gate checks it.
- The numbers come from the Rust library through the module: the add-in only checks the arguments,
  calls the wrapper and maps errors. It has no numeric code of its own.

## Build and sideload

These steps are owner steps. The gate does not run them. The URLs are placeholders.

1. From the repository root, build the add-in files: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000` (a local certificate that Excel trusts).
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest from the build.
4. The online `office-addin-manifest validate` is an owner check; the gate does not run it.

## Lint and tests

Run `tools/gate.sh`. The Excel steps are: the `functions.json` check, `tsc --strict`, eslint with
typescript-eslint and `prettier --check`, the manifest check, `node --test` over every
`excel/tests/*.test.ts` (no Excel needed) and the add-in build. A missing tool fails the step.
Install the host tools once:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

An eslint exception needs the rule and a reason on the same line:
`// eslint-disable-next-line <rule> -- <reason>`. The gate rejects any other `eslint-disable`.

## Example

[excel/examples/example.ts](../excel/examples/example.ts) loads the module, calls five functions of
different modules and two that fail. Values have 12 significant digits. After a build, from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_qmc_wasm.wasm
```

`excel/tests/docs.test.ts` runs the example and compares the output with the block below.

<!-- expected output of excel/examples/example.ts -->
```text
=QMC.VAN_DER_CORPUT(5) | 0.625
=QMC.RADICAL_INVERSE(5, 3) | 0.777777777778
=QMC.MIX64(0) | 16294208416658607535
=QMC.CENTERED_DISCREPANCY_SQUARED(A1:A2, 1) | 0.0208333333333
=QMC.LATTICE_POINT(3, 89, B1:B2, 2) | 0.0337078651685 0.85393258427
=QMC.RADICAL_INVERSE(5, 1) | #NUM! invalid input: base
=QMC.LATTICE_POINT(0, 7, <16777217 cells>, 1) | #VALUE! bad_call: list too long
```

The source of the example:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/qmc.js";
import { setEngine } from "../src/engine.ts";
import {
  CENTERED_DISCREPANCY_SQUARED,
  LATTICE_POINT,
  MIX64,
  RADICAL_INVERSE,
  VAN_DER_CORPUT,
} from "../src/functions.ts";

/** A cell value with 12 significant digits, as an Excel user sees it. */
function show(value: unknown): string {
  if (typeof value === "number") {
    return String(Number(value.toPrecision(12)));
  }
  if (typeof value === "string") {
    return value;
  }
  throw new Error("unexpected cell value");
}

/** A result as one line: a spill row or column is shown cell by cell. */
function cells(result: unknown): string {
  if (Array.isArray(result)) {
    return result.map((row: unknown) => cells(row)).join(" ");
  }
  return show(result);
}

/** Print one formula and its value, or the error cell and its hover message. */
function row(formula: string, run: () => unknown): void {
  try {
    console.log(`${formula} | ${cells(run())}`);
  } catch (error) {
    if (!(error instanceof Error) || typeof error.cause !== "string") {
      throw error;
    }
    console.log(`${formula} | ${error.cause} ${error.message.slice(error.cause.length + 1)}`);
  }
}

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: example.ts <path of the wasm module>");
}
setEngine(await load(readFileSync(path)));

row("=QMC.VAN_DER_CORPUT(5)", () => VAN_DER_CORPUT(5));
row("=QMC.RADICAL_INVERSE(5, 3)", () => RADICAL_INVERSE(5, 3));
row("=QMC.MIX64(0)", () => MIX64(0));
row("=QMC.CENTERED_DISCREPANCY_SQUARED(A1:A2, 1)", () =>
  CENTERED_DISCREPANCY_SQUARED([[0.25], [0.75]], 1),
);
row("=QMC.LATTICE_POINT(3, 89, B1:B2, 2)", () => LATTICE_POINT(3, 89, [[1], [55]], 2));
row("=QMC.RADICAL_INVERSE(5, 1)", () => RADICAL_INVERSE(5, 1));
row("=QMC.LATTICE_POINT(0, 7, <16777217 cells>, 1)", () =>
  LATTICE_POINT(0, 7, [new Array<number>(16777217).fill(1)], 1),
);
```
