# @ricemath/qmc

This package calculates quasi-Monte Carlo (QMC) point sets and point-set discrepancies: Halton, Sobol, lattice and Owen-scrambled points, radical inverses and discrepancy measures.
Every number comes from the packaged `.wasm` file (`qmc.wasm`).
The JavaScript wrapper (`qmc.js`) computes nothing.

## Install

```sh
npm install @ricemath/qmc
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load } from "@ricemath/qmc";

const qmc = await load();
console.log(qmc.f64.vanDerCorput(5n));
// 0.625
console.log(qmc.f64.haltonPoint(4n, 3).join(" "));
// 0.125 0.4444444444444444 0.7999999999999999
try {
  qmc.f64.radicalInverse(1n, 1);
} catch (error) {
  console.log(error.name, error.status, error.code, error.input, error.reason);
  // QmcError 513 invalid_input base must be at least 2
}
```

## Example (browser)

Call `load()` with no argument.
In a browser, `load()` fetches `qmc.wasm` from the URL of `qmc.js`.
Keep the two files in the same folder.

A bundler can move the `.wasm` file.
Then fetch the file yourself and pass the bytes or a `WebAssembly.Module` to `load()`.

```js
import { load } from "@ricemath/qmc";

const response = await fetch("/assets/qmc.wasm");
const qmc = await load(await response.arrayBuffer());
// Or: await load(await WebAssembly.compileStreaming(fetch("/assets/qmc.wasm")));
```

## Functions

`load()` resolves to an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Use `qmc.f64` or `qmc.f32`.
Each has `call(name, args)` and one camelCase member for each function.

| Function or group | Description |
|---|---|
| `call(name, args)` | Call a function by its snake-case name. An unknown name throws `QmcError` with status 100. |
| `radicalInverse`, `vanDerCorput`, `radicalInverseExact`, `permutedRadicalInverse`, `scrambledRadicalInverse` | Radical inverse values in a base. |
| `haltonPoint`, `haltonPoints`, `scrambledHaltonPoint`, `leapedHaltonPoint`, `permutedHaltonPoint` | Halton points. |
| `sobolPoint`, `sobolPointU64`, `sobolPointWith`, `sobolPointU64With`, `sobolPointsWith` | Sobol points. |
| `owenVanDerCorput`, `owenSobolPoint`, `owenScrambleU64`, `digitalShiftSobolPoint`, `lmsSobolPoint`, `lmsSobolPointU64`, `interlacedSobolPoint`, `interlacedSobolPointU64` | Scrambled and interlaced sequences. |
| `hammersleyPoint` | Hammersley point. |
| `korobovGenerator`, `latticePoint`, `shiftedLatticePoint`, `embeddedLatticePoint`, `embeddedLatticePointU64`, `cbcGenerator`, `latticeCriterion` | Lattice rules. |
| `l2StarDiscrepancySquared`, `centeredDiscrepancySquared`, `wrapAroundDiscrepancySquared`, `mixtureDiscrepancySquared`, `symmetricDiscrepancySquared`, `unanchoredDiscrepancySquared`, `weightedL2StarDiscrepancySquared`, `weightedCenteredDiscrepancySquared`, `starDiscrepancy1d`, `starDiscrepancy2d` | Squared discrepancy of a point set. |
| `nthPrime`, `mix64`, `dimensionSeed`, `unitFromU64` | Helper functions: primes, hash and seed mixing, conversion of a u64 to the unit interval. |
| `STATUS`, `QmcError` | Status codes and the error class. |

## Errors

A failed call throws `QmcError`.
It extends `Error`.
It has the members `status` (full status code), `code` (name of the status kind), `input` (name of the failed input) and `reason` (reason text).

`STATUS` holds these codes: `OK` 0, `INVALID_INPUT` 1, `LENGTH_MISMATCH` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
A malformed call or a list that is too long throws `QmcError` with status 100.
A panic in the module traps as a `WebAssembly.RuntimeError`.
It is not a `QmcError`.

## Numbers and accuracy

- A u64 argument is a `BigInt` or an integer number. Use `BigInt` to keep all 64 bits.
- A u64 result is a `BigInt`.
- A point is a list of numbers. A list result is a frozen array.
- `f64` calls use 64-bit floats. `f32` calls round float inputs to f32 and return f32 results as JavaScript numbers.
- Point coordinates truncate exact fractions in the chosen precision, so they stay below 1.
- A list and the argument buffer hold at most 16,777,216 values.
- Use one module instance for each thread or worker. Calls on one instance must be sequential.
- The fixture checks of the repository cover only the tested inputs. They are not an accuracy bound for other inputs.

## Documentation

The full documentation is at https://github.com/ricemath/ricemath-qmc/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
