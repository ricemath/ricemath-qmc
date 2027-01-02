# Visual Basic: ricemath-qmc

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-qmc/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qmc/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qmc/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qmc/blob/main/vb/README.md)

This library makes quasi-random points that spread out evenly in a space.
Use them to estimate integrals, test a model, or compare designs.
It also measures how evenly points cover the space.
Coordinates have no physical units. They range from zero up to, but not including, one.
Discrepancies are dimensionless. Methods named `Squared` return the square.
Sobol uses this library's own direction numbers; their quality in high dimension is not tuned.

This page is for Visual Basic (VB.NET) on .NET 10 or later. A Visual Basic program calls the C# assembly `RiceMath.Qmc`.
There is no second wrapper. VBA in Office is not covered. For Excel, read the page [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md).

## Install

```sh
dotnet add package RiceMath.Qmc --version 0.1.2
```

If the registry does not have this version, build it from the source:

From a clone of this repository, build the C library:

```sh
cargo build --release -p ricemath-qmc-capi
```

Add a project reference to the C# project in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Qmc.csproj" />
</ItemGroup>
```

Use the path from your project to that file. Set the environment variable `RICEMATH_QMC_LIB` to the full path of the built C library
in `target/release/`. The file is `libricemath_qmc_capi.so` on Linux, `libricemath_qmc_capi.dylib` on macOS,
or `ricemath_qmc_capi.dll` on Windows. If the file does not load, the loader stops with an error that names `RICEMATH_QMC_LIB`.

## Example

Save this program as `Program.vb`:

```vb
Imports RiceMath.Qmc

Module Example
    Sub Main()
        Dim point(2) As Double
        Qmc.HaltonPoint(5UL, point)
        Console.WriteLine(String.Join(", ", point.Select(Function(x) x.ToString("R", Globalization.CultureInfo.InvariantCulture))))
        Try
            Qmc.RadicalInverse(5UL, 1UI)
        Catch e As QmcException
            Console.WriteLine($"{e.Kind} argument={e.Argument} field={e.Field} reason={e.Reason}")
        End Try
    End Sub
End Module
```

Output:

```text
0.625, 0.7777777777777777, 0.039999999999999994
InvalidInput argument=1 field=base reason=must be at least 2
```

The first line is point 5 of the Halton sequence in 3 dimensions.
The second line is the error of the call with base 1.
An array of `Double` or `Single` goes where the C# method takes a span.

## How to read an error

Every error is a `QmcException`. A status code of the C library never reaches you as a number.
The exception has these properties:

- `Kind`: a `QmcErrorKind`: `InvalidInput`, `LengthMismatch`, `NullPointer`, `Panic` or `UnknownError`.
- `Argument`: the zero-based position of the bad argument, or -1.
- `Field` and `Reason`: the name of the bad value and a short reason.
- `Set`: a bit set that tells which of the next values are present: 1 `Expected`, 2 `Found`, 4 `Index`, 8 `ExpectedValue`, 16 `FoundValue`.

The process does not stop. Catch the exception with `Try` and `Catch e As QmcException`, and go on.

## Results with a standard deviation

This library has no call that returns a measured number with a standard deviation, so there is nothing to read here.

## Functions

Each name is a shared method of the class `Qmc`. The table has one line for each method.
For the inputs and the errors of a method, read the table of the page [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md).

| Method | What it does |
| --- | --- |
| `HaltonPoints` | Fills many Halton points at one time. |
| `HammersleyPoint` | Fills one point of a Hammersley set, when you know the total count of points in advance. |
| `CenteredDiscrepancySquared` | Tells you how uneven a set of points is, with the centered measure. |
| `L2StarDiscrepancySquared` | Tells you how uneven a set of points is, with the star measure. |
| `MixtureDiscrepancySquared` | Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. |
| `WrapAroundDiscrepancySquared` | Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. |
| `HaltonPoint` | Fills one point of a Halton sequence. |
| `NthPrime` | Tells you which prime number is at a given place in the list of primes. |
| `DimensionSeed` | Makes a separate key for each dimension from one main key. |
| `Mix64` | Turns a whole number into a very different whole number. |
| `KorobovGenerator` | Makes a generating vector from one whole number. |
| `LatticePoint` | Gives one point of a lattice rule. |
| `ShiftedLatticePoint` | Gives one point of a lattice rule that you moved by a fixed shift. |
| `OwenScrambleU64` | Scrambles a fixed-point number with Owen scrambling. |
| `OwenVanDerCorput` | Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. |
| `OwenSobolPoint` | Fills one Sobol point with Owen scrambling. |
| `LeapedHaltonPoint` | Fills one Halton point, but it skips ahead by a fixed step. |
| `ScrambledHaltonPoint` | Fills one Halton point with scrambled digits. |
| `ScrambledRadicalInverse` | Gives a mirrored-digit number whose digits you scrambled with a seed. |
| `RadicalInverse` | Gives the mirrored-digit number of an index in any base that you pick. |
| `RadicalInverseExact` | Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. |
| `UnitFromU64` | Turns a fixed-point whole number into a float below 1. |
| `VanDerCorput` | Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. |
| `SobolPoint` | Fills one Sobol point as floats. |
| `SobolPointU64` | Fills one Sobol point as fixed-point whole numbers. |
| `SobolPointU64With` | Fills one Sobol point as fixed-point whole numbers, with a table that you made before. |
| `SobolPointWith` | Fills one Sobol point as floats, with a table that you made before. |
| `SobolPointsWith` | Fills a block of Sobol points in a row, with a table that you made before. |
| `SobolTableInit` | Makes a table of direction numbers that you keep and reuse. |

Not in this language: `batch_kernel`, `centered_discrepancy_squared_batch`, `l2_star_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch` (the C library has no export for them; call the single-set methods in a loop).

### HaltonPoints

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

### HammersleyPoint

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

### CenteredDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

### L2StarDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

### MixtureDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

### WrapAroundDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

### HaltonPoint

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

### NthPrime

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

### DimensionSeed

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

### Mix64

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

### KorobovGenerator

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

### LatticePoint

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

### ShiftedLatticePoint

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

### OwenScrambleU64

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

### OwenVanDerCorput

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

### OwenSobolPoint

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

### LeapedHaltonPoint

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

### ScrambledHaltonPoint

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

### ScrambledRadicalInverse

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

### RadicalInverse

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

### RadicalInverseExact

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

### UnitFromU64

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

### VanDerCorput

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

### SobolPoint

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

### SobolPointU64

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

### SobolPointU64With

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

### SobolPointWith

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

### SobolPointsWith

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

### SobolTable::new

In Visual Basic, the method is `SobolTableInit`.

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

## Release notes

Version 0.1.2.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
