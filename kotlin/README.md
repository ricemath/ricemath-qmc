# Kotlin: ricemath-qmc

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-qmc/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qmc/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qmc/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qmc/blob/main/vb/README.md)

This library makes quasi-random points that spread out evenly in a space.
Use them to estimate integrals, test a model, or compare designs.
It also measures how evenly points cover the space.
Coordinates have no physical units. They range from zero up to, but not including, one.
Discrepancies are dimensionless. Functions named `...Squared` return the square.

The Kotlin package is a thin layer over the [Java package](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md).
It adds named and default arguments and results with field names. It does no calculation.
It runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Use Java 22 or later and a 64-bit runtime. Add the Java library used by this Kotlin layer.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-qmc</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
repositories { mavenCentral() }
dependencies { implementation 'com.ricemath:ricemath-qmc:0.1.2' }
```

If the registry does not have this version, build it from the source:

From a clone of this repository, build the C library:

```sh
cargo build --release -p ricemath-qmc-capi
```

Compile the Java files, then the Kotlin files:

```sh
mkdir -p build/java build/kotlin
javac --release 22 -d build/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp build/java -d build/kotlin \
  $(find kotlin/src/main/kotlin -name '*.kt') Example.kt
```

Run the program with the Kotlin runtime `kotlin-stdlib.jar` on the class path. Set the system
property `ricemath.qmc.lib` to the full path of the C library file from `target/release/`:

```sh
java --enable-native-access=ALL-UNNAMED -Dricemath.qmc.lib=/absolute/path/to/library \
  -cp build/java:build/kotlin:/path/to/kotlin-stdlib.jar ExampleKt
```

The native file is `libricemath_qmc_capi.so` on Linux, `libricemath_qmc_capi.dylib` on macOS,
or `ricemath_qmc_capi.dll` on Windows.

## Example

Save this complete program as `Example.kt`:

```kotlin
import com.ricemath.qmc.kotlin.QmcException
import com.ricemath.qmc.kotlin.haltonPoint
import com.ricemath.qmc.kotlin.radicalInverse
import com.ricemath.qmc.kotlin.vanDerCorput

fun main() {
    val point = DoubleArray(3)
    haltonPoint(n = 5, out = point)
    println(point.toList())
    println(vanDerCorput(n = 6))
    try {
        radicalInverse(n = 5, base = 1)
    } catch (error: QmcException) {
        println(error.kind())
        println(error.field())
        println(error.reason())
    }
}
```

It prints:

```text
[0.625, 0.7777777777777777, 0.039999999999999994]
0.375
INVALID_INPUT
base
must be at least 2
```

## Errors

A failed call throws `QmcException`, an unchecked exception. The example above shows how to catch it.
`kind()` is `INVALID_INPUT`, `LENGTH_MISMATCH`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`.
`field()` names the input and `reason()` explains the error. `argument()` is the zero-based
argument, or -1 when unknown. For a length error, read `expected()` and `found()` for the two lengths.
Output arrays stay unchanged when a call fails. No function returns a status number.

## Results with a standard deviation

This library has no call that returns a standard deviation or a note with its result.
Each function returns the number, the numbers in the `out` array, or a `Fraction` with the fields
`numLo`, `numHi`, `denLo` and `denHi`: the unsigned 64-bit halves of two 128-bit whole numbers.

## Types

C `uint64_t` values are Kotlin `Long` values with the same bits. For example, `-1L` means
18446744073709551615. C `uint32_t` values are `Int` bits. Use `DoubleArray` for 64-bit floats and
the same function with `FloatArray` for 32-bit floats. A scalar function with no float input has the
suffix `F32` for the 32-bit form. Pass a writable `work` array where a function needs one;
the default is an array of the right size.

## Functions

Each function is a top-level function of the package `com.ricemath.qmc.kotlin`.
The table has one line for each function. The `float` form is the 32-bit form of the same function.

<!-- functions-table:begin -->
| Function | Inputs, with units | Result, with unit | `float` form |
| --- | --- | --- | --- |
| `errorKind` | `code` (error code, whole number) | whole number, no unit | none |
| `errorKindName` | `code` (error code, whole number) | text | none |
| `version` | none | text | none |
| `radicalInverse` | `n` (index, whole number), `base` (digit base, whole number) | point coordinate, unit interval (0 up to, not including, 1) | `radicalInverseF32` |
| `vanDerCorput` | `n` (index, whole number) | point coordinate, unit interval (0 up to, not including, 1) | `vanDerCorputF32` |
| `unitFromU64` | `x` (fixed-point whole number) | point coordinate, unit interval (0 up to, not including, 1) | `unitFromU64F32` |
| `radicalInverseExact` | `n` (index, whole number), `base` (digit base, whole number) | `Fraction`, no unit | none |
| `nthPrime` | `j` (place, whole number) | whole number, no unit | none |
| `haltonPoint` | `n` (index, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `mix64` | `x` (fixed-point whole number) | whole number, no unit | none |
| `dimensionSeed` | `seed` (seed, whole number), `j` (place, whole number) | whole number, no unit | none |
| `owenVanDerCorput` | `n` (index, whole number), `seed` (seed, whole number) | point coordinate, unit interval (0 up to, not including, 1) | `owenVanDerCorputF32` |
| `owenScrambleU64` | `x` (fixed-point whole number), `seed` (seed, whole number) | whole number, no unit | none |
| `scrambledRadicalInverse` | `n` (index, whole number), `base` (digit base, whole number), `seed` (seed, whole number) | point coordinate, unit interval (0 up to, not including, 1) | `scrambledRadicalInverseF32` |
| `scrambledHaltonPoint` | `n` (index, whole number), `seed` (seed, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `leapedHaltonPoint` | `n` (index, whole number), `leap` (step, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `permutedRadicalInverse` | `n` (index, whole number), `base` (digit base, whole number), `seed` (seed, whole number) | point coordinate, unit interval (0 up to, not including, 1) | `permutedRadicalInverseF32` |
| `permutedHaltonPoint` | `n` (index, whole number), `seed` (seed, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `owenSobolPoint` | `n` (index, whole number), `seed` (seed, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `digitalShiftSobolPoint` | `n` (index, whole number), `seed` (seed, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `lmsSobolPointU64` | `n` (index, whole number), `seed` (seed, whole number), `out` (output array) | none; the numbers go in `out` (whole numbers) | none |
| `lmsSobolPoint` | `n` (index, whole number), `seed` (seed, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `hammersleyPoint` | `i` (index, whole number), `nPoints` (count of points), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `haltonPoints` | `start` (first index, whole number), `dim` (count of coordinates), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `korobovGenerator` | `a` (multiplier, whole number), `nPoints` (count of points), `out` (output array) | none; the numbers go in `out` (whole numbers) | none |
| `latticePoint` | `n` (index, whole number), `nPoints` (count of points), `generator` (generating vector, whole numbers), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `shiftedLatticePoint` | `n` (index, whole number), `nPoints` (count of points), `generator` (generating vector, whole numbers), `shift` (shift, unit interval), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `cbcGenerator` | `nPoints` (count of points), `weights` (weights, no unit), `out` (output array), `work` (scratch array) | no unit | none |
| `latticeCriterion` | `nPoints` (count of points), `generator` (generating vector, whole numbers), `weights` (weights, no unit) | no unit | none |
| `embeddedLatticePoint` | `i` (index, whole number), `mMax` (level, whole number), `generator` (generating vector, whole numbers), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `embeddedLatticePointU64` | `i` (index, whole number), `mMax` (level, whole number), `generator` (generating vector, whole numbers), `out` (output array) | none; the numbers go in `out` (whole numbers) | none |
| `sobolPoint` | `n` (index, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `sobolPointU64` | `n` (index, whole number), `out` (output array) | none; the numbers go in `out` (whole numbers) | none |
| `interlacedSobolPointU64` | `n` (index, whole number), `alpha` (interlacing order, whole number), `out` (output array) | none; the numbers go in `out` (whole numbers) | none |
| `interlacedSobolPoint` | `n` (index, whole number), `alpha` (interlacing order, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `sobolTableInit` | `dim` (count of coordinates) | table, no unit | none |
| `sobolPointU64With` | `table` (Sobol table), `n` (index, whole number), `out` (output array) | none; the numbers go in `out` (whole numbers) | none |
| `sobolPointWith` | `table` (Sobol table), `n` (index, whole number), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `sobolPointsWith` | `table` (Sobol table), `start` (first index, whole number), `count` (count of points), `out` (output array) | none; the numbers go in `out` (coordinates, unit interval) | none |
| `l2StarDiscrepancySquared` | `points` (coordinates, unit interval), `dim` (count of coordinates) | no unit | none |
| `centeredDiscrepancySquared` | `points` (coordinates, unit interval), `dim` (count of coordinates) | no unit | none |
| `wrapAroundDiscrepancySquared` | `points` (coordinates, unit interval), `dim` (count of coordinates) | no unit | none |
| `mixtureDiscrepancySquared` | `points` (coordinates, unit interval), `dim` (count of coordinates) | no unit | none |
| `symmetricDiscrepancySquared` | `points` (coordinates, unit interval), `dim` (count of coordinates) | no unit | none |
| `unanchoredDiscrepancySquared` | `points` (coordinates, unit interval), `dim` (count of coordinates) | no unit | none |
| `weightedL2StarDiscrepancySquared` | `points` (coordinates, unit interval), `dim` (count of coordinates), `weights` (weights, no unit) | no unit | none |
| `weightedCenteredDiscrepancySquared` | `points` (coordinates, unit interval), `dim` (count of coordinates), `weights` (weights, no unit) | no unit | none |
| `starDiscrepancy1d` | `points` (coordinates, unit interval), `work` (scratch array) | no unit | none |
| `starDiscrepancy2d` | `points` (coordinates, unit interval), `work` (scratch array) | no unit | none |
<!-- functions-table:end -->

The sections below tell what each function does and show its call.

<!-- functions-sections:begin -->
### haltonPoints

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Call:**

```kotlin
fun haltonPoints(start: Long, dim: Long, out: DoubleArray): Unit
fun haltonPoints(start: Long, dim: Long, out: FloatArray): Unit
```

### hammersleyPoint

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Call:**

```kotlin
fun hammersleyPoint(i: Long, nPoints: Long, out: DoubleArray): Unit
fun hammersleyPoint(i: Long, nPoints: Long, out: FloatArray): Unit
```

### centeredDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Call:**

```kotlin
fun centeredDiscrepancySquared(points: DoubleArray, dim: Long): Double
fun centeredDiscrepancySquared(points: FloatArray, dim: Long): Float
```

### l2StarDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Call:**

```kotlin
fun l2StarDiscrepancySquared(points: DoubleArray, dim: Long): Double
fun l2StarDiscrepancySquared(points: FloatArray, dim: Long): Float
```

### mixtureDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Call:**

```kotlin
fun mixtureDiscrepancySquared(points: DoubleArray, dim: Long): Double
fun mixtureDiscrepancySquared(points: FloatArray, dim: Long): Float
```

### wrapAroundDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Call:**

```kotlin
fun wrapAroundDiscrepancySquared(points: DoubleArray, dim: Long): Double
fun wrapAroundDiscrepancySquared(points: FloatArray, dim: Long): Float
```

### haltonPoint

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Call:**

```kotlin
fun haltonPoint(n: Long, out: DoubleArray): Unit
fun haltonPoint(n: Long, out: FloatArray): Unit
```

### nthPrime

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Call:**

```kotlin
fun nthPrime(j: Long): Int
```

### dimensionSeed

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Call:**

```kotlin
fun dimensionSeed(seed: Long, j: Long): Long
```

### mix64

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Call:**

```kotlin
fun mix64(x: Long): Long
```

### korobovGenerator

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Call:**

```kotlin
fun korobovGenerator(a: Long, nPoints: Long, out: LongArray): Unit
```

### latticePoint

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Call:**

```kotlin
fun latticePoint(n: Long, nPoints: Long, generator: LongArray, out: DoubleArray): Unit
fun latticePoint(n: Long, nPoints: Long, generator: LongArray, out: FloatArray): Unit
```

### shiftedLatticePoint

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Call:**

```kotlin
fun shiftedLatticePoint(n: Long, nPoints: Long, generator: LongArray, shift: DoubleArray, out: DoubleArray): Unit
fun shiftedLatticePoint(n: Long, nPoints: Long, generator: LongArray, shift: FloatArray, out: FloatArray): Unit
```

### owenScrambleU64

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Call:**

```kotlin
fun owenScrambleU64(x: Long, seed: Long): Long
```

### owenVanDerCorput

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Call:**

```kotlin
fun owenVanDerCorput(n: Long, seed: Long): Double
fun owenVanDerCorputF32(n: Long, seed: Long): Float
```

### owenSobolPoint

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Call:**

```kotlin
fun owenSobolPoint(n: Long, seed: Long, out: DoubleArray): Unit
fun owenSobolPoint(n: Long, seed: Long, out: FloatArray): Unit
```

### leapedHaltonPoint

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Call:**

```kotlin
fun leapedHaltonPoint(n: Long, leap: Long, out: DoubleArray): Unit
fun leapedHaltonPoint(n: Long, leap: Long, out: FloatArray): Unit
```

### scrambledHaltonPoint

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Call:**

```kotlin
fun scrambledHaltonPoint(n: Long, seed: Long, out: DoubleArray): Unit
fun scrambledHaltonPoint(n: Long, seed: Long, out: FloatArray): Unit
```

### scrambledRadicalInverse

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Call:**

```kotlin
fun scrambledRadicalInverse(n: Long, base: Int, seed: Long): Double
fun scrambledRadicalInverseF32(n: Long, base: Int, seed: Long): Float
```

### radicalInverse

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Call:**

```kotlin
fun radicalInverse(n: Long, base: Int): Double
fun radicalInverseF32(n: Long, base: Int): Float
```

### radicalInverseExact

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Call:**

```kotlin
fun radicalInverseExact(n: Long, base: Int): Fraction
```

### unitFromU64

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Call:**

```kotlin
fun unitFromU64(x: Long): Double
fun unitFromU64F32(x: Long): Float
```

### vanDerCorput

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Call:**

```kotlin
fun vanDerCorput(n: Long): Double
fun vanDerCorputF32(n: Long): Float
```

### sobolPoint

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Call:**

```kotlin
fun sobolPoint(n: Long, out: DoubleArray): Unit
fun sobolPoint(n: Long, out: FloatArray): Unit
```

### sobolPointU64

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Call:**

```kotlin
fun sobolPointU64(n: Long, out: LongArray): Unit
```

### sobolPointU64With

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Call:**

```kotlin
fun sobolPointU64With(table: SobolTable, n: Long, out: LongArray): Unit
```

### sobolPointWith

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Call:**

```kotlin
fun sobolPointWith(table: SobolTable, n: Long, out: DoubleArray): Unit
fun sobolPointWith(table: SobolTable, n: Long, out: FloatArray): Unit
```

### sobolPointsWith

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Call:**

```kotlin
fun sobolPointsWith(table: SobolTable, start: Long, count: Long, out: DoubleArray): Unit
fun sobolPointsWith(table: SobolTable, start: Long, count: Long, out: FloatArray): Unit
```

### SobolTable::new

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Call:**

```kotlin
fun sobolTableInit(dim: Long): SobolTable
```

Not in this language: `batch_kernel`, `centered_discrepancy_squared_batch`, `l2_star_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`. These Rust batch helpers have no export in the C header. Use the single-set functions in a Kotlin loop.
<!-- functions-sections:end -->

## Release notes

Kotlin sources are included in this repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
