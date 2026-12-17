# @ricemath/qmc

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> d52e36ee00c0f0ba36cfdec48bbeb2f7622c17ec

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly than random points. These points are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. For example, a builder wants to test a roof design. The builder picks 1000 combinations of span, slope and load. The points cover the range of combinations without big gaps. A person who writes software uses the library, for example an engineer, a scientist or a data analyst. The library gives the same points on every computer. It needs no other library.

This package is the JavaScript and TypeScript form of the library. Every number comes from the packaged `.wasm` file (`qmc.wasm`). The JavaScript wrapper (`qmc.js`) computes nothing. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/qmc
```

- Version: 0.1.1 is on npm (released 2026-12-11).
- Node 22 or later. A browser that supports WebAssembly also works.
- The package is an ES module only.
- Import line: `import { load, QmcError, STATUS } from "@ricemath/qmc";`

## Quick start

Run this program in Node. It gets two results:

```js
import { load } from "@ricemath/qmc";

const qmc = await load();
console.log(qmc.f64.vanDerCorput(5n));
console.log(qmc.f64.haltonPoint(4n, 3).join(" "));
```

```text
0.625
0.125 0.4444444444444444 0.7999999999999999
```

This program shows an error. A base below 2 is not valid, so the call throws `QmcError`:

```js
import { load } from "@ricemath/qmc";

const qmc = await load();
try {
  qmc.f64.radicalInverse(1n, 1);
} catch (error) {
  console.log(error.name, error.status, error.code, error.input, error.reason);
}
```

```text
QmcError 513 invalid_input base must be at least 2
```

In a browser, call `load()` with no argument. It fetches `qmc.wasm` from the URL of `qmc.js`. Keep the two files in the same folder.
A bundler can move the `.wasm` file. Then fetch the file yourself and pass the bytes or a `WebAssembly.Module` to `load()`:

```js
import { load } from "@ricemath/qmc";

const response = await fetch("/assets/qmc.wasm");
const qmc = await load(await response.arrayBuffer());
// Or: await load(await WebAssembly.compileStreaming(fetch("/assets/qmc.wasm")));
```

## Functions

`load()` resolves to an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Use `qmc.f64` for 64-bit floats or `qmc.f32` for 32-bit floats. Each has `call(name, args)` and one camelCase member for each function below.
`call(name, args)` calls a function by its snake-case name. A name that is not known throws `QmcError` with status 100.
Each example below uses `qmc` from `const qmc = await load();`.

- [`radicalInverse`](#radicalinverse)
- [`radicalInverseExact`](#radicalinverseexact)
- [`vanDerCorput`](#vandercorput)
- [`unitFromU64`](#unitfromu64)
- [`nthPrime`](#nthprime)
- [`haltonPoint`](#haltonpoint)
- [`haltonPoints`](#haltonpoints)
- [`hammersleyPoint`](#hammersleypoint)
- [`leapedHaltonPoint`](#leapedhaltonpoint)
- [`sobolPointU64`](#sobolpointu64)
- [`sobolPoint`](#sobolpoint)
- [`sobolPointU64With`](#sobolpointu64with)
- [`sobolPointWith`](#sobolpointwith)
- [`sobolPointsWith`](#sobolpointswith)
- [`interlacedSobolPointU64`](#interlacedsobolpointu64)
- [`interlacedSobolPoint`](#interlacedsobolpoint)
- [`latticePoint`](#latticepoint)
- [`korobovGenerator`](#korobovgenerator)
- [`shiftedLatticePoint`](#shiftedlatticepoint)
- [`embeddedLatticePoint`](#embeddedlatticepoint)
- [`embeddedLatticePointU64`](#embeddedlatticepointu64)
- [`cbcGenerator`](#cbcgenerator)
- [`latticeCriterion`](#latticecriterion)
- [`mix64`](#mix64)
- [`dimensionSeed`](#dimensionseed)
- [`scrambledRadicalInverse`](#scrambledradicalinverse)
- [`scrambledHaltonPoint`](#scrambledhaltonpoint)
- [`permutedRadicalInverse`](#permutedradicalinverse)
- [`permutedHaltonPoint`](#permutedhaltonpoint)
- [`owenScrambleU64`](#owenscrambleu64)
- [`owenVanDerCorput`](#owenvandercorput)
- [`owenSobolPoint`](#owensobolpoint)
- [`digitalShiftSobolPoint`](#digitalshiftsobolpoint)
- [`lmsSobolPointU64`](#lmssobolpointu64)
- [`lmsSobolPoint`](#lmssobolpoint)
- [`l2StarDiscrepancySquared`](#l2stardiscrepancysquared)
- [`centeredDiscrepancySquared`](#centereddiscrepancysquared)
- [`wrapAroundDiscrepancySquared`](#wraparounddiscrepancysquared)
- [`mixtureDiscrepancySquared`](#mixturediscrepancysquared)
- [`symmetricDiscrepancySquared`](#symmetricdiscrepancysquared)
- [`unanchoredDiscrepancySquared`](#unanchoreddiscrepancysquared)
- [`weightedL2StarDiscrepancySquared`](#weightedl2stardiscrepancysquared)
- [`weightedCenteredDiscrepancySquared`](#weightedcentereddiscrepancysquared)
- [`starDiscrepancy1d`](#stardiscrepancy1d)
- [`starDiscrepancy2d`](#stardiscrepancy2d)

Not in this language: SobolTable::new. The `sobolPointWith` family takes the dimension in place of a table, and the module keeps the table for you.

### `radicalInverse`

- **In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

- **Call:** `qmc.f64.radicalInverse(n, base)` returns `number`. For single precision, call `qmc.f32.radicalInverse(n, base)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index | a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1) |
  | `base` | `number` | none | the base of the digits | a whole number from 2 to 4294967295 |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 gives 0. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `base` is below 2. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.radicalInverse(5n, 3));
  console.log(qmc.f32.radicalInverse(5n, 3));
  ```

  ```text
  0.7777777777777777
  0.7777777314186096
  ```

- **Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### `radicalInverseExact`

- **In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

- **Call:** `qmc.f64.radicalInverseExact(n, base)` returns `Fraction`. For single precision, call `qmc.f32.radicalInverseExact(n, base)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index | a whole number from 0 to 18446744073709551615 |
  | `base` | `number` | none | the base of the digits | a whole number from 2 to 4294967295 |

- **Result:** A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms. JavaScript type: `Fraction`. Fields: `num_lo` and `num_hi` (low and high 64 bits of the numerator) and `den_lo` and `den_hi` (the same for the denominator), all `bigint`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `base` is below 2. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  const f = qmc.f64.radicalInverseExact(5n, 3);
  console.log(f.num_lo, f.den_lo);
  ```

  ```text
  7n 9n
  ```

- **Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### `vanDerCorput`

- **In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

- **Call:** `qmc.f64.vanDerCorput(n)` returns `number`. For single precision, call `qmc.f32.vanDerCorput(n)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index | a whole number from 0 to 18446744073709551615 |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: It never fails. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.vanDerCorput(5n));
  console.log(qmc.f32.vanDerCorput(5n));
  ```

  ```text
  0.625
  0.625
  ```

- **Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### `unitFromU64`

- **In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

- **Call:** `qmc.f64.unitFromU64(x)` returns `number`. For single precision, call `qmc.f32.unitFromU64(x)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `U64` (`bigint` or integer `number`) | none | a fixed-point number | a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64 |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: It never fails. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.unitFromU64(9223372036854775808n));
  console.log(qmc.f32.unitFromU64(9223372036854775808n));
  ```

  ```text
  0.5
  0.5
  ```

- **Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

### `nthPrime`

- **In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

- **Call:** `qmc.f64.nthPrime(j)` returns `number`. For single precision, call `qmc.f32.nthPrime(j)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `j` | `number` | none (place) | place in the list | counted from 0, a whole number from 0 to 999 |

- **Result:** A prime number. Place 0 gives 2 and place 999 gives 7919. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `j` is 1000 or more. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.nthPrime(5));
  console.log(qmc.f32.nthPrime(5));
  ```

  ```text
  13
  13
  ```

- **Method:** It reads the number from a fixed table of the first 1000 primes.

### `haltonPoint`

- **In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

- **Call:** `qmc.f64.haltonPoint(n, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.haltonPoint(n, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | a whole number from 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of `out` is 0 or above 1000. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.haltonPoint(5n, 3).join(" "));
  console.log(qmc.f32.haltonPoint(5n, 3).join(" "));
  ```

  ```text
  0.625 0.7777777777777777 0.039999999999999994
  0.625 0.7777777314186096 0.03999999910593033
  ```

- **Method:** It takes the radical inverse of the index in the prime base of each place.

### `haltonPoints`

- **In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

- **Call:** `qmc.f64.haltonPoints(start, dim, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.haltonPoints(start, dim, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `start` | `U64` (`bigint` or integer `number`) | none (index) | index of the first point | a whole number. The index of the last point must not pass 18446744073709551615 |
  | `dim` | `number` | none (count) | the count of numbers in one point | from 1 to 1000 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.haltonPoints(0n, 2, 6).join(" "));
  console.log(qmc.f32.haltonPoints(0n, 2, 6).join(" "));
  ```

  ```text
  0 0 0.5 0.3333333333333333 0.25 0.6666666666666666
  0 0 0.5 0.3333333134651184 0.25 0.6666666269302368
  ```

- **Method:** It calls the single-point rule for each row.

### `hammersleyPoint`

- **In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

- **Call:** `qmc.f64.hammersleyPoint(i, nPoints, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.hammersleyPoint(i, nPoints, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | a whole number below `n_points` |
  | `nPoints` | `U64` (`bigint` or integer `number`) | none (count) | the total count of points in the set | a whole number from 1 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of `out` is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.hammersleyPoint(2n, 8n, 2).join(" "));
  console.log(qmc.f32.hammersleyPoint(2n, 8n, 2).join(" "));
  ```

  ```text
  0.25 0.25
  0.25 0.25
  ```

- **Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### `leapedHaltonPoint`

- **In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

- **Call:** `qmc.f64.leapedHaltonPoint(n, leap, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.leapedHaltonPoint(n, leap, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | a whole number. The product of `n` and `leap` must not pass 18446744073709551615 |
  | `leap` | `U64` (`bigint` or integer `number`) | none | the step | a whole number from 1 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.leapedHaltonPoint(1n, 3n, 3).join(" "));
  console.log(qmc.f32.leapedHaltonPoint(1n, 3n, 3).join(" "));
  ```

  ```text
  0.75 0.1111111111111111 0.6
  0.75 0.1111111044883728 0.5999999642372131
  ```

- **Method:** It multiplies the index by the step and takes the Halton point at that index.

### `sobolPointU64`

- **In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

- **Call:** `qmc.f64.sobolPointU64(n, outLen)` returns `readonly bigint[]`. For single precision, call `qmc.f32.sobolPointU64(n, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | a whole number from 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros. JavaScript type: `readonly bigint[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of `out` is 0 or above 1000. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.sobolPointU64(3n, 2).join(" "));
  ```

  ```text
  13835058055282163712 4611686018427387904
  ```

- **Method:** It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.

### `sobolPoint`

- **In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

- **Call:** `qmc.f64.sobolPoint(n, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.sobolPoint(n, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | a whole number from 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of `out` is 0 or above 1000. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.sobolPoint(3n, 2).join(" "));
  console.log(qmc.f32.sobolPoint(3n, 2).join(" "));
  ```

  ```text
  0.75 0.25
  0.75 0.25
  ```

- **Method:** It makes the fixed-point point and cuts it to the float type.

### `sobolPointU64With`

- **In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

- **Call:** `qmc.f64.sobolPointU64With(dim, n, outLen)` returns `readonly bigint[]`. For single precision, call `qmc.f32.sobolPointU64With(dim, n, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | count of numbers in one point | 1 or more |
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | a whole number from 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64. JavaScript type: `readonly bigint[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `out` is empty or longer than the active dimension of the table. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.sobolPointU64With(3, 5n, 3).join(" "));
  ```

  ```text
  11529215046068469760 2305843009213693952 6917529027641081856
  ```

- **Method:** It combines the stored direction numbers with the exclusive-or operation.

### `sobolPointWith`

- **In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

- **Call:** `qmc.f64.sobolPointWith(dim, n, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.sobolPointWith(dim, n, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | count of numbers in one point | 1 or more |
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | a whole number from 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** One float (`f32` or `f64`) for each place of `out`, each from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `out` is empty or longer than the active dimension of the table. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.sobolPointWith(3, 5n, 3).join(" "));
  console.log(qmc.f32.sobolPointWith(3, 5n, 3).join(" "));
  ```

  ```text
  0.625 0.125 0.375
  0.625 0.125 0.375
  ```

- **Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### `sobolPointsWith`

- **In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

- **Call:** `qmc.f64.sobolPointsWith(dim, start, count, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.sobolPointsWith(dim, start, count, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | count of numbers in one point | 1 or more |
  | `start` | `U64` (`bigint` or integer `number`) | none (index) | index of the first point | a whole number. The index of the last point must not pass 18446744073709551615 |
  | `count` | `number` | none (count) | how many points to make | a whole number |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.sobolPointsWith(3, 0n, 2, 6).join(" "));
  console.log(qmc.f32.sobolPointsWith(3, 0n, 2, 6).join(" "));
  ```

  ```text
  0 0 0 0.5 0.5 0.5
  0 0 0 0.5 0.5 0.5
  ```

- **Method:** It makes each point from the stored numbers and cuts it to the float type.

### `interlacedSobolPointU64`

- **In plain words:** Fills one higher-order Sobol point as whole numbers. Use it for smooth functions, where a higher order gives a faster fall of the error.

- **Call:** `qmc.f64.interlacedSobolPointU64(n, alpha, outLen)` returns `readonly bigint[]`. For single precision, call `qmc.f32.interlacedSobolPointU64(n, alpha, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | 0 to 18446744073709551615 |
  | `alpha` | `number` | none | order of the interlacing | 1 to 4 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The list holds one whole number for each dimension. The number `x` stands for `x` divided by 2 to the power 64. JavaScript type: `readonly bigint[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `alpha` is not from 1 to 4, or the length of the output is 0 or above 1000 divided by `alpha`. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.interlacedSobolPointU64(5n, 2, 3).join(" "));
  ```

  ```text
  10088063165309911040 4323455642275676160 14699749183737298944
  ```

- **Method:** It takes `alpha` Sobol coordinates and interlaces their digits into one coordinate.

### `interlacedSobolPoint`

- **In plain words:** Fills one higher-order Sobol point. Use it for smooth functions, where a higher order gives a faster fall of the error.

- **Call:** `qmc.f64.interlacedSobolPoint(n, alpha, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.interlacedSobolPoint(n, alpha, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | 0 to 18446744073709551615 |
  | `alpha` | `number` | none | order of the interlacing | 1 to 4 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `alpha` is not from 1 to 4, or the length of the output is 0 or above 1000 divided by `alpha`. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.interlacedSobolPoint(5n, 2, 3).join(" "));
  console.log(qmc.f32.interlacedSobolPoint(5n, 2, 3).join(" "));
  ```

  ```text
  0.546875 0.234375 0.796875
  0.546875 0.234375 0.796875
  ```

- **Method:** It makes the whole-number point of `interlaced_sobol_point_u64` and converts it to floats by truncation.

### `latticePoint`

- **In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

- **Call:** `qmc.f64.latticePoint(n, nPoints, outLen, generator)` returns `readonly number[]`. For single precision, call `qmc.f32.latticePoint(n, nPoints, outLen, generator)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points |
  | `nPoints` | `U64` (`bigint` or integer `number`) | none (count) | the count of points in the rule | a whole number from 1 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |
  | `generator` | `readonly U64[]` | none | the generating vector | a list of whole numbers. Its length must equal the length of `out` |

- **Result:** One number for each dimension, each from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `n_points` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.latticePoint(3n, 89n, 2, [1n, 55n]).join(" "));
  console.log(qmc.f32.latticePoint(3n, 89n, 2, [1n, 55n]).join(" "));
  ```

  ```text
  0.033707865168539325 0.8539325842696629
  0.033707864582538605 0.8539325594902039
  ```

- **Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### `korobovGenerator`

- **In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

- **Call:** `qmc.f64.korobovGenerator(a, nPoints, outLen)` returns `readonly bigint[]`. For single precision, call `qmc.f32.korobovGenerator(a, nPoints, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `U64` (`bigint` or integer `number`) | none | the base number | a whole number from 0 to 18446744073709551615 |
  | `nPoints` | `U64` (`bigint` or integer `number`) | none (count) | the count of points in the rule | a whole number from 1 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`. JavaScript type: `readonly bigint[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `n_points` is 0. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.korobovGenerator(76n, 89n, 3).join(" "));
  ```

  ```text
  1 76 80
  ```

- **Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### `shiftedLatticePoint`

- **In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

- **Call:** `qmc.f64.shiftedLatticePoint(n, nPoints, outLen, generator, shift)` returns `readonly number[]`. For single precision, call `qmc.f32.shiftedLatticePoint(n, nPoints, outLen, generator, shift)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | any whole number from 0 to 18446744073709551615 |
  | `nPoints` | `U64` (`bigint` or integer `number`) | none (count) | the count of points in the rule | a whole number from 1 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |
  | `generator` | `readonly U64[]` | none | the generating vector | a list of whole numbers. Its length must equal the length of `out` |
  | `shift` | `readonly number[]` | none (0 to 1) | the shifts | a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out` |

- **Result:** One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `n_points` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.shiftedLatticePoint(3n, 89n, 2, [1n, 55n], [0.25, 0.5]).join(" "));
  console.log(qmc.f32.shiftedLatticePoint(3n, 89n, 2, [1n, 55n], [0.25, 0.5]).join(" "));
  ```

  ```text
  0.2837078651685393 0.3539325842696629
  0.283707857131958 0.35393255949020386
  ```

- **Method:** It takes the lattice point, adds the shift and drops the whole part.

### `embeddedLatticePoint`

- **In plain words:** Fills one point of a lattice rule that you can extend: the first 2 to the power `m` points are a lattice for each `m` up to `m_max`. Use it when you do not know the count of points before you start.

- **Call:** `qmc.f64.embeddedLatticePoint(i, mMax, outLen, generator)` returns `readonly number[]`. For single precision, call `qmc.f32.embeddedLatticePoint(i, mMax, outLen, generator)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | 0 to 18446744073709551615 |
  | `mMax` | `number` | none | base-2 logarithm of the largest count of points | the function gives an error if it is too large |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |
  | `generator` | `readonly U64[]` | none | the generating vector: one whole number for each dimension | each 0 to 18446744073709551615 |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The generating vector is empty or not valid, or `m_max` is too large. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.embeddedLatticePoint(3n, 4, 2, [1n, 5n]).join(" "));
  console.log(qmc.f32.embeddedLatticePoint(3n, 4, 2, [1n, 5n]).join(" "));
  ```

  ```text
  0.75 0.75
  0.75 0.75
  ```

- **Method:** It reverses the bits of the index to get the place in the lattice and multiplies by the generating vector.

### `embeddedLatticePointU64`

- **In plain words:** Gives the same point as `embedded_lattice_point`, but as whole numerators. Use it when a rounding error is not allowed.

- **Call:** `qmc.f64.embeddedLatticePointU64(i, mMax, outLen, generator)` returns `readonly bigint[]`. For single precision, call `qmc.f32.embeddedLatticePointU64(i, mMax, outLen, generator)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | 0 to 18446744073709551615 |
  | `mMax` | `number` | none | base-2 logarithm of the largest count of points | the function gives an error if it is too large |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |
  | `generator` | `readonly U64[]` | none | the generating vector: one whole number for each dimension | each 0 to 18446744073709551615 |

- **Result:** The list holds one numerator for each dimension. The denominator is 2 to the power `m_max`. JavaScript type: `readonly bigint[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The same as for `embedded_lattice_point`. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.embeddedLatticePointU64(3n, 4, 2, [1n, 5n]).join(" "));
  ```

  ```text
  12 12
  ```

- **Method:** It does the same whole-number steps as `embedded_lattice_point` and stops before the division.

### `cbcGenerator`

- **In plain words:** Builds a generating vector for a lattice rule, one number at a time, so that the error criterion stays small. Use it when you want a lattice rule that fits your weights.

- **Call:** `qmc.f64.cbcGenerator(nPoints, outLen, workLen, weights)` returns `CbcResult`. For single precision, call `qmc.f32.cbcGenerator(nPoints, outLen, workLen, weights)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nPoints` | `U64` (`bigint` or integer `number`) | none (count) | count of points of the set | 2 or more for the lattice functions |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |
  | `workLen` | `number` | none (count) | size of the scratch list | the length of `points` (star discrepancy) or `n_points` (CBC), exactly |
  | `weights` | `readonly number[]` | none | one weight for each dimension | each 0 or more |

- **Result:** The generating vector, one whole number for each dimension, and the criterion of the finished lattice. JavaScript type: `CbcResult`. Fields: `generator` (the vector) and `criterion` (a number).
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `n_points` is below 2, a weight is not valid, or the length of the scratch list is not `n_points`. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  const r = qmc.f64.cbcGenerator(89n, 2, 89, [1, 1]);
  console.log(r.generator.join(" "), r.criterion);
  ```

  ```text
  1 34 0.0016571132675990974
  ```

- **Method:** It runs the component-by-component (CBC) search: for each dimension it picks the number with the smallest criterion.

### `latticeCriterion`

- **In plain words:** Tells you how good a lattice rule is for a set of weights. A smaller number is better. Use it to compare generating vectors.

- **Call:** `qmc.f64.latticeCriterion(nPoints, generator, weights)` returns `number`. For single precision, call `qmc.f32.latticeCriterion(nPoints, generator, weights)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nPoints` | `U64` (`bigint` or integer `number`) | none (count) | count of points of the set | 2 or more for the lattice functions |
  | `generator` | `readonly U64[]` | none | the generating vector: one whole number for each dimension | each 0 to 18446744073709551615 |
  | `weights` | `readonly number[]` | none | one weight for each dimension | each 0 or more |

- **Result:** A float that is 0 or more. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `n_points` is below 2, a weight is not valid, or the generating vector is not valid. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.latticeCriterion(89n, [1n, 55n], [1, 1]));
  console.log(qmc.f32.latticeCriterion(89n, [1n, 55n], [1, 1]));
  ```

  ```text
  0.0016571132675990974
  0.001657247543334961
  ```

- **Method:** It sums a closed-form weighted error over all points of the lattice.

### `mix64`

- **In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

- **Call:** `qmc.f64.mix64(x)` returns `bigint`. It has no `f32` form: a whole-number function gives the same result for both.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `U64` (`bigint` or integer `number`) | none | any whole number from 0 to 18446744073709551615 | 0 to 18446744073709551615 |

- **Result:** A whole number from 0 to 18446744073709551615. The same input always gives the same result. JavaScript type: `bigint`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: It never fails. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.mix64(1n).toString());
  ```

  ```text
  10451216379200822465
  ```

- **Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### `dimensionSeed`

- **In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

- **Call:** `qmc.f64.dimensionSeed(seed, j)` returns `bigint`. For single precision, call `qmc.f32.dimensionSeed(seed, j)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | the main key | any whole number from 0 to 18446744073709551615 |
  | `j` | `number` | none (place) | the place of the dimension | counted from 0. Any whole number that fits the type `usize` |

- **Result:** A whole number from 0 to 18446744073709551615. JavaScript type: `bigint`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: It never fails. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.dimensionSeed(42n, 3).toString());
  ```

  ```text
  10247000711120590919
  ```

- **Method:** It mixes the main key with the mixed place number.

### `scrambledRadicalInverse`

- **In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

- **Call:** `qmc.f64.scrambledRadicalInverse(n, base, seed)` returns `number`. For single precision, call `qmc.f32.scrambledRadicalInverse(n, base, seed)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index | a whole number from 0 to 18446744073709551615 |
  | `base` | `number` | none | a prime number from 2 to 7919. It must be one of the first 1000 primes | 2 to 4294967295 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | the key | any whole number from 0 to 18446744073709551615 |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 does not always give 0. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `base` is not one of the first 1000 primes. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.scrambledRadicalInverse(5n, 3, 42n));
  console.log(qmc.f32.scrambledRadicalInverse(5n, 3, 42n));
  ```

  ```text
  0.8261569444167128
  0.8261569142341614
  ```

- **Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### `scrambledHaltonPoint`

- **In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

- **Call:** `qmc.f64.scrambledHaltonPoint(n, seed, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.scrambledHaltonPoint(n, seed, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | a whole number from 0 to 18446744073709551615 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | the key | any whole number from 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of `out` is 0 or above 1000. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.scrambledHaltonPoint(5n, 42n, 3).join(" "));
  console.log(qmc.f32.scrambledHaltonPoint(5n, 42n, 3).join(" "));
  ```

  ```text
  0.6725459585211794 0.8466541897583731 0.5533560245475613
  0.6725459098815918 0.8466541767120361 0.5533559918403625
  ```

- **Method:** It scrambles each number with its own key from `dimension_seed`.

### `permutedRadicalInverse`

- **In plain words:** Gives the mirrored-digit number of an index, with the digits permuted by a seed. Use it to get a different but equally even sequence for each seed.

- **Call:** `qmc.f64.permutedRadicalInverse(n, base, seed)` returns `number`. For single precision, call `qmc.f32.permutedRadicalInverse(n, base, seed)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | 0 to 18446744073709551615 |
  | `base` | `number` | none | base of the digits | 2 to 4294967295 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | key of the scramble | 0 to 18446744073709551615 |

- **Result:** A float from 0 up to, but not including, 1. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `base` is below 2, or is not one of the first 54 primes. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.permutedRadicalInverse(5n, 3, 42n));
  console.log(qmc.f32.permutedRadicalInverse(5n, 3, 42n));
  ```

  ```text
  0.4203549168667342
  0.4203549027442932
  ```

- **Method:** It permutes the digits with a table made from the seed, and then makes the radical inverse.

### `permutedHaltonPoint`

- **In plain words:** Fills one Halton point with permuted digits. Use it when plain Halton points show a pattern in many dimensions.

- **Call:** `qmc.f64.permutedHaltonPoint(n, seed, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.permutedHaltonPoint(n, seed, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | 0 to 18446744073709551615 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | key of the scramble | 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of the output is 0 or above 54. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.permutedHaltonPoint(5n, 42n, 3).join(" "));
  console.log(qmc.f32.permutedHaltonPoint(5n, 42n, 3).join(" "));
  ```

  ```text
  0.9405376324566481 0.14313704987179057 0.8471782143155918
  0.9405376315116882 0.14313703775405884 0.8471781611442566
  ```

- **Method:** It takes the permuted radical inverse in the prime base of each place.

### `owenScrambleU64`

- **In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

- **Call:** `qmc.f64.owenScrambleU64(x, seed)` returns `bigint`. It has no `f32` form: a whole-number function gives the same result for both.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `U64` (`bigint` or integer `number`) | none | a fixed-point number | any whole number from 0 to 18446744073709551615 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | the key | any whole number from 0 to 18446744073709551615 |

- **Result:** A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed. JavaScript type: `bigint`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: It never fails. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.owenScrambleU64(5n, 42n).toString());
  ```

  ```text
  4291600078519012591
  ```

- **Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### `owenVanDerCorput`

- **In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

- **Call:** `qmc.f64.owenVanDerCorput(n, seed)` returns `number`. For single precision, call `qmc.f32.owenVanDerCorput(n, seed)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index | a whole number from 0 to 18446744073709551615 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | the key | any whole number from 0 to 18446744073709551615 |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: It never fails. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.owenVanDerCorput(5n, 42n));
  console.log(qmc.f32.owenVanDerCorput(5n, 42n));
  ```

  ```text
  0.647769116199957
  0.6477690935134888
  ```

- **Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### `owenSobolPoint`

- **In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

- **Call:** `qmc.f64.owenSobolPoint(n, seed, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.owenSobolPoint(n, seed, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | a whole number from 0 to 18446744073709551615 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | the key | any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of `out` is 0 or above 1000. The list stays as it was. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.owenSobolPoint(5n, 42n, 3).join(" "));
  console.log(qmc.f32.owenSobolPoint(5n, 42n, 3).join(" "));
  ```

  ```text
  0.2611369196839805 0.4799621676976476 0.935005526001998
  0.261136919260025 0.47996214032173157 0.9350054860115051
  ```

- **Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

### `digitalShiftSobolPoint`

- **In plain words:** Fills one Sobol point and then shifts its bits with a key made from the seed. Use it to get many different but even Sobol sets.

- **Call:** `qmc.f64.digitalShiftSobolPoint(n, seed, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.digitalShiftSobolPoint(n, seed, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | 0 to 18446744073709551615 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | key of the scramble | 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of the output is 0 or above 1000. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.digitalShiftSobolPoint(5n, 42n, 3).join(" "));
  console.log(qmc.f32.digitalShiftSobolPoint(5n, 42n, 3).join(" "));
  ```

  ```text
  0.5295641188100598 0.9484871179702334 0.6956197887973423
  0.5295640826225281 0.9484871029853821 0.6956197619438171
  ```

- **Method:** It combines each Sobol coordinate with a 64-bit word made from the seed, with exclusive or.

### `lmsSobolPointU64`

- **In plain words:** Fills one scrambled Sobol point as whole numbers. Use it when you want your own conversion to floats.

- **Call:** `qmc.f64.lmsSobolPointU64(n, seed, outLen)` returns `readonly bigint[]`. For single precision, call `qmc.f32.lmsSobolPointU64(n, seed, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | 0 to 18446744073709551615 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | key of the scramble | 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The list holds one whole number for each dimension. The number `x` stands for `x` divided by 2 to the power 64. JavaScript type: `readonly bigint[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of the output is 0 or above 1000. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.lmsSobolPointU64(5n, 42n, 3).join(" "));
  ```

  ```text
  13384033559307240174 16235933655682346099 10214552960507066015
  ```

- **Method:** It mixes the bits of each Sobol coordinate with a lower-triangular matrix made from the seed, then adds a digital shift.

### `lmsSobolPoint`

- **In plain words:** Fills one scrambled Sobol point with the linear matrix scramble. Use it to get many even Sobol sets from seeds.

- **Call:** `qmc.f64.lmsSobolPoint(n, seed, outLen)` returns `readonly number[]`. For single precision, call `qmc.f32.lmsSobolPoint(n, seed, outLen)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `U64` (`bigint` or integer `number`) | none (index) | index of the point | 0 to 18446744073709551615 |
  | `seed` | `U64` (`bigint` or integer `number`) | none (key) | key of the scramble | 0 to 18446744073709551615 |
  | `outLen` | `number` | none (count) | count of numbers to write: the dimension | 1 to 1000, less for some functions (see Errors) |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. JavaScript type: `readonly number[]`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of the output is 0 or above 1000. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.lmsSobolPoint(5n, 42n, 3).join(" "));
  console.log(qmc.f32.lmsSobolPoint(5n, 42n, 3).join(" "));
  ```

  ```text
  0.7255499130809904 0.8801517270910658 0.5537320255375
  0.7255498766899109 0.8801516890525818 0.5537319779396057
  ```

- **Method:** It makes the whole-number point of `lms_sobol_point_u64` and converts it to floats by truncation.

### `l2StarDiscrepancySquared`

- **In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

- **Call:** `qmc.f64.l2StarDiscrepancySquared(dim, points)` returns `number`. For single precision, call `qmc.f32.l2StarDiscrepancySquared(dim, points)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | the count of numbers in one point | a whole number of 1 or more |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.l2StarDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  console.log(qmc.f32.l2StarDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  ```

  ```text
  0.031032986111111105
  0.031032994389533997
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `centeredDiscrepancySquared`

- **In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

- **Call:** `qmc.f64.centeredDiscrepancySquared(dim, points)` returns `number`. For single precision, call `qmc.f32.centeredDiscrepancySquared(dim, points)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | the count of numbers in one point | a whole number of 1 or more |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.centeredDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  console.log(qmc.f32.centeredDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  ```

  ```text
  0.06228298611111094
  0.06228303909301758
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `wrapAroundDiscrepancySquared`

- **In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

- **Call:** `qmc.f64.wrapAroundDiscrepancySquared(dim, points)` returns `number`. For single precision, call `qmc.f32.wrapAroundDiscrepancySquared(dim, points)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | the count of numbers in one point | a whole number of 1 or more |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.wrapAroundDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  console.log(qmc.f32.wrapAroundDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  ```

  ```text
  0.12847222222222232
  0.12847208976745605
  ```

- **Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### `mixtureDiscrepancySquared`

- **In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

- **Call:** `qmc.f64.mixtureDiscrepancySquared(dim, points)` returns `number`. For single precision, call `qmc.f32.mixtureDiscrepancySquared(dim, points)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | the count of numbers in one point | a whole number of 1 or more |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.mixtureDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  console.log(qmc.f32.mixtureDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  ```

  ```text
  0.11626519097222188
  0.11626577377319336
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `symmetricDiscrepancySquared`

- **In plain words:** Tells you how uneven a set of points is, with the symmetric measure. Use it when a point and its mirror image in the cube must count the same.

- **Call:** `qmc.f64.symmetricDiscrepancySquared(dim, points)` returns `number`. For single precision, call `qmc.f32.symmetricDiscrepancySquared(dim, points)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | count of numbers in one point | 1 or more |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is outside 0 to 1. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.symmetricDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  console.log(qmc.f32.symmetricDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  ```

  ```text
  0.4965277777777777
  0.49652791023254395
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `unanchoredDiscrepancySquared`

- **In plain words:** Tells you how uneven a set of points is, with the unanchored measure. Use it when boxes that touch no corner must count too.

- **Call:** `qmc.f64.unanchoredDiscrepancySquared(dim, points)` returns `number`. For single precision, call `qmc.f32.unanchoredDiscrepancySquared(dim, points)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | count of numbers in one point | 1 or more |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is outside 0 to 1. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.unanchoredDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  console.log(qmc.f32.unanchoredDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75]));
  ```

  ```text
  0.008897569444444444
  0.008897569961845875
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `weightedL2StarDiscrepancySquared`

- **In plain words:** Tells you how uneven a set of points is, with the L2 star measure and one weight for each dimension. Use it when some dimensions matter more.

- **Call:** `qmc.f64.weightedL2StarDiscrepancySquared(dim, points, weights)` returns `number`. For single precision, call `qmc.f32.weightedL2StarDiscrepancySquared(dim, points, weights)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | count of numbers in one point | 1 or more |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `weights` | `readonly number[]` | none | one weight for each dimension | each 0 or more |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is outside 0 to 1. Or the length of `weights` is not `dim`, or a weight is not valid. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.weightedL2StarDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75], [1, 1]));
  console.log(qmc.f32.weightedL2StarDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75], [1, 1]));
  ```

  ```text
  0.07269965277777768
  0.07269978523254395
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points, with the weights.

### `weightedCenteredDiscrepancySquared`

- **In plain words:** Tells you how uneven a set of points is, with the centered measure and one weight for each dimension. Use it when some dimensions matter more.

- **Call:** `qmc.f64.weightedCenteredDiscrepancySquared(dim, points, weights)` returns `number`. For single precision, call `qmc.f32.weightedCenteredDiscrepancySquared(dim, points, weights)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `number` | none (count) | count of numbers in one point | 1 or more |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `weights` | `readonly number[]` | none | one weight for each dimension | each 0 or more |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is outside 0 to 1. Or the length of `weights` is not `dim`, or a weight is not valid. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.weightedCenteredDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75], [1, 1]));
  console.log(qmc.f32.weightedCenteredDiscrepancySquared(2, [0.25, 0.25, 0.75, 0.75], [1, 1]));
  ```

  ```text
  0.06228298611111094
  0.06228303909301758
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points, with the weights.

### `starDiscrepancy1d`

- **In plain words:** Tells you the star discrepancy of points on a line. It is not squared. Use it when you need the largest gap between the count of points and the ideal count.

- **Call:** `qmc.f64.starDiscrepancy1d(workLen, points)` returns `number`. For single precision, call `qmc.f32.starDiscrepancy1d(workLen, points)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `workLen` | `number` | none (count) | size of the scratch list | the length of `points` (star discrepancy) or `n_points` (CBC), exactly |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |

- **Result:** A float from 0 to 1. It is the discrepancy itself, not the square. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of the scratch list is not the length of `points`, the list of points is empty, or a number is outside 0 to 1. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.starDiscrepancy1d(4, [0.125, 0.375, 0.625, 0.875]));
  console.log(qmc.f32.starDiscrepancy1d(4, [0.125, 0.375, 0.625, 0.875]));
  ```

  ```text
  0.125
  0.125
  ```

- **Method:** It sorts the points in the scratch list and takes the largest gap to the ideal steps.

### `starDiscrepancy2d`

- **In plain words:** Tells you the star discrepancy of points on a plane. It is not squared. Use it when you need the largest gap between the count of points and the ideal count.

- **Call:** `qmc.f64.starDiscrepancy2d(workLen, points)` returns `number`. For single precision, call `qmc.f32.starDiscrepancy2d(workLen, points)`: it rounds float inputs to `f32` and gives an `f32` result as a JavaScript number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `workLen` | `number` | none (count) | size of the scratch list | the length of `points` (star discrepancy) or `n_points` (CBC), exactly |
  | `points` | `readonly number[]` | none (0 to 1) | the points, one after another | each number from 0 to 1; the length is a positive multiple of `dim` |

- **Result:** A float from 0 to 1. It is the discrepancy itself, not the square. JavaScript type: `number`.
- **Errors:** `QmcError` with `code` `invalid_input` (or `length_mismatch` for a wrong list length) when: The length of the scratch list is not the length of `points`, the list of points is empty, the length is odd, or a number is outside 0 to 1. Read `error.input` for the name of the input and `error.reason` for the text. Change that input to a value inside its limits.
- **Example:**

  ```js
  console.log(qmc.f64.starDiscrepancy2d(4, [0.25, 0.25, 0.75, 0.75]));
  console.log(qmc.f32.starDiscrepancy2d(4, [0.25, 0.25, 0.75, 0.75]));
  ```

  ```text
  0.4375
  0.4375
  ```

- **Method:** It sorts the points and checks each box that has a point on its upper corner.

## Errors

A failed call throws `QmcError`. It extends `Error`.
It has the members `status` (full status code), `code` (name of the status kind), `input` (name of the failed input) and `reason` (reason text).

`STATUS` holds these codes: `OK` 0, `INVALID_INPUT` 1, `LENGTH_MISMATCH` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
- A malformed call or a list that is too long throws `QmcError` with status 100.
- A panic in the module traps as a `WebAssembly.RuntimeError`. It is not a `QmcError`.

## Number types

- A u64 argument is a `BigInt` or an integer number. Use `BigInt` to keep all 64 bits.
- A u64 result is a `BigInt`.
- A point is a list of numbers. A list result is a frozen array.
- `f64` calls use 64-bit floats. `f32` calls round float inputs to f32 and return f32 results as JavaScript numbers.
- Point coordinates truncate exact fractions in the chosen precision, so they stay below 1.
- A list and the argument buffer hold at most 16,777,216 values.
- Use one module instance for each thread or worker. Calls on one instance must be sequential.

## Accuracy

The result bits of this binding are the same as the result bits of the Rust core. A point function cuts an exact fraction and does not round.
The [validation report](https://github.com/ricemath/ricemath-qmc/blob/main/docs/validation-report.json) compares the Rust core with exact reference values: whole-number fractions for points, and mpmath at 50 digits for discrepancies. Where the method is the same, it also compares with scipy.
For each function, the report gives the count of test rows and the largest error.
Point and whole-number rows agree bit for bit, so their largest error is 0.
These values hold for the test inputs only. They are not an error limit for other inputs.

Not in this language: `batch_kernel`, `l2_star_discrepancy_squared_batch`, `centered_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`.

The discrepancy batch functions and `batch_kernel` are in the Rust library only.

## Release notes

Newest first. The [full list of changes](https://github.com/ricemath/ricemath-qmc/blob/main/CHANGELOG.md) is in CHANGELOG.md.

- **0.1.1 (2026-12-11):** first release on npm. A WebAssembly module with a JavaScript wrapper. Each function works with `f64` and `f32`. Type declarations for TypeScript.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-qmc/issues).

## Technical notes

- The full maintainer documentation is in [docs/wasm.md](https://github.com/ricemath/ricemath-qmc/blob/main/docs/wasm.md).
- The wrapper `qmc.js` loads `qmc.wasm`, moves values in and out of its memory and computes nothing. The declarations are in `qmc.d.ts`.
- The README examples run in the gate: a test runs each example block and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
