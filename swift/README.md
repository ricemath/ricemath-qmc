# Swift: ricemath-qmc

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-qmc/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qmc/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qmc/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qmc/blob/main/vb/README.md)

This library makes quasi-random points that spread out evenly in a space.
Use them to estimate integrals, test a model, or compare designs.
It also measures how evenly points cover the space.
Coordinates have no physical units. They range from zero up to, but not including, one.
Discrepancies are dimensionless. Functions named `Squared` return the square.
Sobol uses this library's own direction numbers; their quality in high dimension is not tuned.

This page is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

The package is not on a package index yet. Build it from the source.
You need Swift 6 or later, a Rust toolchain (cargo) and a 64-bit Linux system.
The package has no dependency.

From a clone of this repository, build the C library:

```sh
cargo build --release -p ricemath-qmc-capi
```

Add the `swift/` folder as a path dependency in your `Package.swift`:

```swift
dependencies: [
    .package(path: "/absolute/path/to/ricemath-qmc/swift")
],
targets: [
    .executableTarget(
        name: "App",
        dependencies: [.product(name: "RiceMathQmc", package: "swift")]
    )
]
```

Tell the linker where the C library is. Use the folder `target/release` of the clone:

```sh
swift build -Xlinker -L -Xlinker /absolute/path/to/ricemath-qmc/target/release \
    -Xlinker -rpath -Xlinker /absolute/path/to/ricemath-qmc/target/release
```

## Example

Save this complete program as `main.swift` of an executable target:

```swift
import RiceMathQmc

do {
    var point = [Double](repeating: 0, count: 3)
    try Qmc.haltonPoint(n: 5, out: &point)
    print(point)
    print(try Qmc.vanDerCorput(n: 6))
    _ = try Qmc.radicalInverse(n: 5, base: 1)
} catch let error as QmcError {
    print(error.kind)
    print(error.field)
    print(error.reason)
}
```

It prints:

```text
[0.625, 0.7777777777777777, 0.039999999999999994]
0.375
invalidInput
base
must be at least 2
```

## Errors

A failed call throws `QmcError`. The program can catch it and continue.
`kind` is `invalidInput`, `lengthMismatch`, `nullPointer`, `panic`, or `unknownError`.
`argument` is the zero-based argument of the C function, or -1 when it is not known.
`field` and `reason` name the input and explain the error. A length error can have an empty `reason`:
read `expected` and `found` for the two lengths.
`set` gives the presence bits of `expected` (1), `found` (2), `index` (4),
`expectedValue` (8), and `foundValue` (16).
An output array stays unchanged when a call fails.

## Results

All functions are static members of `Qmc`. A call that makes one number returns it.
A call that fills points takes an `inout` array: make the array with the length that you need.
Each `Float` form has the same name as the `Double` form when it takes an array of floats.
When a call has no float array, the `Float` form has the suffix `F32`.
The calls here return no standard deviation, so there is no note to read.
Whole numbers are `UInt64`, `UInt32`, or `Int`. `Fraction` holds the four unsigned halves
`numLo`, `numHi`, `denLo`, and `denHi` of two 128-bit whole numbers.
`SobolTable` holds the direction numbers; make it with `SobolTable(dimension:)`.
For every `work` argument, pass a writable array of scratch space.
Calls can run on several threads. Use separate output and work arrays for each call.
A `SobolTable` can be shared between threads. `Qmc.version` gives the version of the C library.

## Functions

The table has one line for each function. The `Double` form and the `Float` form share a line.
The list covers each call of the C library, also the `batch` and `bulk` calls.
The C library has no `batch` call for whole columns; the five Rust batch helpers are not exported.

<!-- swift-functions:begin -->

| Swift call | Inputs | Result |
|---|---|---|
| `radicalInverse` / `radicalInverseF32` | `n`, `base`; no units | numbers from 0 up to 1, no unit |
| `vanDerCorput` / `vanDerCorputF32` | `n`; no units | numbers from 0 up to 1, no unit |
| `unitFromU64` / `unitFromU64F32` | `x`; no units | numbers from 0 up to 1, no unit |
| `radicalInverseExact` | `n`, `base`; no units | `Fraction` (exact), no unit |
| `nthPrime` | `j`; no units | whole numbers, no unit |
| `haltonPoint` / `haltonPoint` | `n`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `mix64` | `x`; no units | whole numbers, no unit |
| `dimensionSeed` | `seed`, `j`; no units | whole numbers, no unit |
| `owenVanDerCorput` / `owenVanDerCorputF32` | `n`, `seed`; no units | numbers from 0 up to 1, no unit |
| `owenScrambleU64` | `x`, `seed`; no units | whole numbers, no unit |
| `scrambledRadicalInverse` / `scrambledRadicalInverseF32` | `n`, `base`, `seed`; no units | numbers from 0 up to 1, no unit |
| `scrambledHaltonPoint` / `scrambledHaltonPoint` | `n`, `seed`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `leapedHaltonPoint` / `leapedHaltonPoint` | `n`, `leap`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `permutedRadicalInverse` / `permutedRadicalInverseF32` | `n`, `base`, `seed`; no units | numbers from 0 up to 1, no unit |
| `permutedHaltonPoint` / `permutedHaltonPoint` | `n`, `seed`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `owenSobolPoint` / `owenSobolPoint` | `n`, `seed`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `digitalShiftSobolPoint` / `digitalShiftSobolPoint` | `n`, `seed`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `lmsSobolPointU64` | `n`, `seed`, `out` (output array); no units | whole numbers, no unit |
| `lmsSobolPoint` / `lmsSobolPoint` | `n`, `seed`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `hammersleyPoint` / `hammersleyPoint` | `i`, `nPoints`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `haltonPoints` / `haltonPoints` | `start`, `dim`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `korobovGenerator` | `a`, `nPoints`, `out` (output array); no units | whole numbers, no unit |
| `latticePoint` / `latticePoint` | `n`, `nPoints`, `generator`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `shiftedLatticePoint` / `shiftedLatticePoint` | `n`, `nPoints`, `generator`, `shift`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `cbcGenerator` / `cbcGenerator` | `nPoints`, `weights`, `out` (output array), `work` (output array); no units | number, no unit |
| `latticeCriterion` / `latticeCriterion` | `nPoints`, `generator`, `weights`; no units | number, no unit |
| `embeddedLatticePoint` / `embeddedLatticePoint` | `i`, `mMax`, `generator`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `embeddedLatticePointU64` | `i`, `mMax`, `generator`, `out` (output array); no units | whole numbers, no unit |
| `sobolPoint` / `sobolPoint` | `n`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `sobolPointU64` | `n`, `out` (output array); no units | whole numbers, no unit |
| `interlacedSobolPointU64` | `n`, `alpha`, `out` (output array); no units | whole numbers, no unit |
| `interlacedSobolPoint` / `interlacedSobolPoint` | `n`, `alpha`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `SobolTable(dimension:)` | `dimension`; no units | `SobolTable`, no unit |
| `sobolPointU64With` | `table`, `n`, `out` (output array); no units | whole numbers, no unit |
| `sobolPointWith` / `sobolPointWith` | `table`, `n`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `sobolPointsWith` / `sobolPointsWith` | `table`, `start`, `count`, `out` (output array); no units | numbers from 0 up to 1, no unit |
| `l2StarDiscrepancySquared` / `l2StarDiscrepancySquared` | `points`, `dim`; no units | number, no unit |
| `centeredDiscrepancySquared` / `centeredDiscrepancySquared` | `points`, `dim`; no units | number, no unit |
| `wrapAroundDiscrepancySquared` / `wrapAroundDiscrepancySquared` | `points`, `dim`; no units | number, no unit |
| `mixtureDiscrepancySquared` / `mixtureDiscrepancySquared` | `points`, `dim`; no units | number, no unit |
| `symmetricDiscrepancySquared` / `symmetricDiscrepancySquared` | `points`, `dim`; no units | number, no unit |
| `unanchoredDiscrepancySquared` / `unanchoredDiscrepancySquared` | `points`, `dim`; no units | number, no unit |
| `weightedL2StarDiscrepancySquared` / `weightedL2StarDiscrepancySquared` | `points`, `dim`, `weights`; no units | number, no unit |
| `weightedCenteredDiscrepancySquared` / `weightedCenteredDiscrepancySquared` | `points`, `dim`, `weights`; no units | number, no unit |
| `starDiscrepancy1d` / `starDiscrepancy1d` | `points`, `work` (output array); no units | number, no unit |
| `starDiscrepancy2d` / `starDiscrepancy2d` | `points`, `work` (output array); no units | number, no unit |

### radicalInverse

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Call:**

```swift
radicalInverse(n: UInt64, base: UInt32) throws -> Double
radicalInverseF32(n: UInt64, base: UInt32) throws -> Float
```

### vanDerCorput

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Call:**

```swift
vanDerCorput(n: UInt64) throws -> Double
vanDerCorputF32(n: UInt64) throws -> Float
```

### unitFromU64

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Call:**

```swift
unitFromU64(x: UInt64) throws -> Double
unitFromU64F32(x: UInt64) throws -> Float
```

### radicalInverseExact

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Call:**

```swift
radicalInverseExact(n: UInt64, base: UInt32) throws -> Fraction
```

### nthPrime

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Call:**

```swift
nthPrime(j: Int) throws -> UInt32
```

### haltonPoint

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Call:**

```swift
haltonPoint(n: UInt64, out: inout [Double]) throws
haltonPoint(n: UInt64, out: inout [Float]) throws
```

### mix64

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Call:**

```swift
mix64(x: UInt64) throws -> UInt64
```

### dimensionSeed

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Call:**

```swift
dimensionSeed(seed: UInt64, j: Int) throws -> UInt64
```

### owenVanDerCorput

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Call:**

```swift
owenVanDerCorput(n: UInt64, seed: UInt64) throws -> Double
owenVanDerCorputF32(n: UInt64, seed: UInt64) throws -> Float
```

### owenScrambleU64

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Call:**

```swift
owenScrambleU64(x: UInt64, seed: UInt64) throws -> UInt64
```

### scrambledRadicalInverse

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Call:**

```swift
scrambledRadicalInverse(n: UInt64, base: UInt32, seed: UInt64) throws -> Double
scrambledRadicalInverseF32(n: UInt64, base: UInt32, seed: UInt64) throws -> Float
```

### scrambledHaltonPoint

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Call:**

```swift
scrambledHaltonPoint(n: UInt64, seed: UInt64, out: inout [Double]) throws
scrambledHaltonPoint(n: UInt64, seed: UInt64, out: inout [Float]) throws
```

### leapedHaltonPoint

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Call:**

```swift
leapedHaltonPoint(n: UInt64, leap: UInt64, out: inout [Double]) throws
leapedHaltonPoint(n: UInt64, leap: UInt64, out: inout [Float]) throws
```

### owenSobolPoint

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Call:**

```swift
owenSobolPoint(n: UInt64, seed: UInt64, out: inout [Double]) throws
owenSobolPoint(n: UInt64, seed: UInt64, out: inout [Float]) throws
```

### hammersleyPoint

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Call:**

```swift
hammersleyPoint(i: UInt64, nPoints: UInt64, out: inout [Double]) throws
hammersleyPoint(i: UInt64, nPoints: UInt64, out: inout [Float]) throws
```

### haltonPoints

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Call:**

```swift
haltonPoints(start: UInt64, dim: Int, out: inout [Double]) throws
haltonPoints(start: UInt64, dim: Int, out: inout [Float]) throws
```

### korobovGenerator

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Call:**

```swift
korobovGenerator(a: UInt64, nPoints: UInt64, out: inout [UInt64]) throws
```

### latticePoint

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Call:**

```swift
latticePoint(n: UInt64, nPoints: UInt64, generator: [UInt64], out: inout [Double]) throws
latticePoint(n: UInt64, nPoints: UInt64, generator: [UInt64], out: inout [Float]) throws
```

### shiftedLatticePoint

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Call:**

```swift
shiftedLatticePoint(n: UInt64, nPoints: UInt64, generator: [UInt64], shift: [Double], out: inout [Double]) throws
shiftedLatticePoint(n: UInt64, nPoints: UInt64, generator: [UInt64], shift: [Float], out: inout [Float]) throws
```

### sobolPoint

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Call:**

```swift
sobolPoint(n: UInt64, out: inout [Double]) throws
sobolPoint(n: UInt64, out: inout [Float]) throws
```

### sobolPointU64

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Call:**

```swift
sobolPointU64(n: UInt64, out: inout [UInt64]) throws
```

### SobolTable

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Call:**

```swift
SobolTable(dimension: Int) throws
```

### sobolPointU64With

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Call:**

```swift
sobolPointU64With(table: SobolTable, n: UInt64, out: inout [UInt64]) throws
```

### sobolPointWith

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Call:**

```swift
sobolPointWith(table: SobolTable, n: UInt64, out: inout [Double]) throws
sobolPointWith(table: SobolTable, n: UInt64, out: inout [Float]) throws
```

### sobolPointsWith

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Call:**

```swift
sobolPointsWith(table: SobolTable, start: UInt64, count: Int, out: inout [Double]) throws
sobolPointsWith(table: SobolTable, start: UInt64, count: Int, out: inout [Float]) throws
```

### l2StarDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Call:**

```swift
l2StarDiscrepancySquared(points: [Double], dim: Int) throws -> Double
l2StarDiscrepancySquared(points: [Float], dim: Int) throws -> Float
```

### centeredDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Call:**

```swift
centeredDiscrepancySquared(points: [Double], dim: Int) throws -> Double
centeredDiscrepancySquared(points: [Float], dim: Int) throws -> Float
```

### wrapAroundDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Call:**

```swift
wrapAroundDiscrepancySquared(points: [Double], dim: Int) throws -> Double
wrapAroundDiscrepancySquared(points: [Float], dim: Int) throws -> Float
```

### mixtureDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Call:**

```swift
mixtureDiscrepancySquared(points: [Double], dim: Int) throws -> Double
mixtureDiscrepancySquared(points: [Float], dim: Int) throws -> Float
```

<!-- swift-functions:end -->

Not in this language: `batch_kernel`, `l2_star_discrepancy_squared_batch`, `centered_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`. The C header has no export for them. Call the single-set functions in a loop.

## Release notes

Version 0.1.2: first Swift package. It covers all functions of the C library on Linux.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
