# C# and .NET: RiceMath.Qmc

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-qmc/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qmc/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qmc/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qmc/blob/main/vb/README.md)

This library makes quasi-random points that spread out evenly in a space.
Use them to estimate integrals, test a model, or compare designs.
It also measures how evenly points cover the space.
Coordinates have no physical units. They range from zero up to, but not including, one.
Discrepancies are dimensionless. Methods named `Squared` return the square.
Sobol uses this library's own direction numbers; their quality in high dimension is not tuned.

## Install

Use .NET 10 or later.

```sh
dotnet add package RiceMath.Qmc --version 0.1.2
```

The package has no package dependency and holds the native library, so you install no C library.

If the registry does not have this version, build it from the source:

From a clone of this repository, build the C library:

```sh
cargo build --release -p ricemath-qmc-capi
```

Build the project file in `csharp/src/`:

```sh
dotnet build csharp/src/RiceMath.Qmc.csproj
```

Add a reference to it from your project:

```sh
dotnet add reference csharp/src/RiceMath.Qmc.csproj
```

Set the environment variable `RICEMATH_QMC_LIB` to the full path of the C library file
from `target/release/` (the file names are below).
The assembly is `RiceMath.Qmc`. The package has the library `ricemath_qmc_capi` in
`runtimes/<platform>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64.
The platform win-arm64 is not built, so the package has no library for it. On win-arm64, build the C library
yourself and set `RICEMATH_QMC_LIB`.

To work from the source, add a reference to `csharp/src/RiceMath.Qmc.csproj`, or to the built `RiceMath.Qmc.dll`.
The file of the library is `libricemath_qmc_capi.so` on Linux, `libricemath_qmc_capi.dylib` on macOS,
or `ricemath_qmc_capi.dll` on Windows.

The loader tries these choices in order:

1. The file that the environment variable `RICEMATH_QMC_LIB` names. If it is set and the file does not load, the loader stops with an error.
2. The file in `runtimes/<platform>/native/` next to the assembly, for example `runtimes/linux-x64/native/`.
3. The system search for the library.

If none works, the error names `RICEMATH_QMC_LIB` and the expected file name.

## Example

Save this program as `Program.cs` in a project that references the assembly:

```csharp
using RiceMath.Qmc;

Span<double> point = stackalloc double[3];
Qmc.HaltonPoint(5, point);
Console.WriteLine(string.Join(", ", point.ToArray()));

try
{
    Qmc.RadicalInverse(5, 1);
}
catch (QmcException e)
{
    Console.WriteLine($"{e.Kind} argument={e.Argument} field={e.Field} reason={e.Reason}");
}
```

Output:

```text
0.625, 0.7777777777777777, 0.039999999999999994
InvalidInput argument=1 field=base reason=must be at least 2
```

The first line is point 5 of the Halton sequence in 3 dimensions.
The second line is the error of the call with base 1.

## F# example

```fsharp
open System
open RiceMath.Qmc

let point : double[] = Array.zeroCreate 3
Qmc.HaltonPoint(5UL, Span<double>(point))
printfn "%A" point

try
    Qmc.RadicalInverse(5UL, 1u) |> ignore
with :? QmcException as e ->
    printfn "%A %s" e.Kind e.Reason
```

## Visual Basic example

Visual Basic cannot pass a `Span`. Use the methods that return one number, such as these:

```vb
Imports RiceMath.Qmc

Module Example
    Sub Main()
        Console.WriteLine(Qmc.VanDerCorput(6UL))
        Try
            Qmc.RadicalInverse(5UL, 1UI)
        Catch e As QmcException
            Console.WriteLine(e.Kind.ToString() & ": " & e.Reason)
        End Try
    End Sub
End Module
```

## How to read an error

Every error is a `QmcException`. A status code of the C library never reaches you as a number.
The exception has these properties:

- `Kind`: a `QmcErrorKind`: `InvalidInput`, `LengthMismatch`, `NullPointer`, `Panic` or `UnknownError`.
- `Argument`: the zero-based position of the bad argument, or -1.
- `Field` and `Reason`: the name of the bad value and a short reason.
- `Set`: a bit set that tells which of the next values are present: 1 `Expected`, 2 `Found`, 4 `Index`, 8 `ExpectedValue`, 16 `FoundValue`.

The process does not stop. Catch the exception and go on.
An exception that your own code throws in a callback does not cross the C call.
The library stops the solve and throws it again in C#.

## Types

Methods with `double` have a form with `float` where the C library has both.
A slice is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`; an output is a `Span`.
An exact fraction is a `readonly record struct` with a numerator and a denominator.

## Functions

Each name is a static method of the class `Qmc`. Method names are in PascalCase.
This library has no function that takes a callback, so no delegate is needed.

Every function of the C header is a method, except these:

- `rm_qmc_error_kind`: not needed; the exception holds the kind as `QmcErrorKind`.
- `rm_qmc_error_kind_name`: not needed; `QmcErrorKind` is an enum, and `ToString()` gives its name.
- `rm_qmc_centered_discrepancy_squared_i64`: the forms of this language come with its own task.
- `rm_qmc_centered_discrepancy_squared_ratio`: the forms of this language come with its own task.
- `rm_qmc_l2_star_discrepancy_squared_i64`: the forms of this language come with its own task.
- `rm_qmc_l2_star_discrepancy_squared_ratio`: the forms of this language come with its own task.
- `rm_qmc_lattice_criterion_i64`: the forms of this language come with its own task.
- `rm_qmc_lattice_criterion_ratio`: the forms of this language come with its own task.
- `rm_qmc_mixture_discrepancy_squared_i64`: the forms of this language come with its own task.
- `rm_qmc_mixture_discrepancy_squared_ratio`: the forms of this language come with its own task.
- `rm_qmc_symmetric_discrepancy_squared_i64`: the forms of this language come with its own task.
- `rm_qmc_symmetric_discrepancy_squared_ratio`: the forms of this language come with its own task.
- `rm_qmc_unanchored_discrepancy_squared_i64`: the forms of this language come with its own task.
- `rm_qmc_unanchored_discrepancy_squared_ratio`: the forms of this language come with its own task.
- `rm_qmc_weighted_centered_discrepancy_squared_i64`: the forms of this language come with its own task.
- `rm_qmc_weighted_centered_discrepancy_squared_ratio`: the forms of this language come with its own task.
- `rm_qmc_weighted_l2_star_discrepancy_squared_i64`: the forms of this language come with its own task.
- `rm_qmc_weighted_l2_star_discrepancy_squared_ratio`: the forms of this language come with its own task.
- `rm_qmc_wrap_around_discrepancy_squared_i64`: the forms of this language come with its own task.
- `rm_qmc_wrap_around_discrepancy_squared_ratio`: the forms of this language come with its own task.

Not in this language: batch_kernel, centered_discrepancy_squared_batch, l2_star_discrepancy_squared_batch, mixture_discrepancy_squared_batch, wrap_around_discrepancy_squared_batch (the C library has no export for them; call the single-set methods in a loop).

### HaltonPoints

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Inputs:**
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `dim`: the count of numbers in one point, from 1 to 1000.
- `out`: the list that receives the points, one point after another. Its length must be a multiple of `dim`. It can be empty.

**Result:** The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**Errors:** `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was.


### HammersleyPoint

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Inputs:**
- `i`: index of the point, a whole number below `n_points`.
- `n_points`: the total count of points in the set, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1.

**Errors:** The length of `out` is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`. The list stays as it was.


### CenteredDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**Errors:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.


### L2StarDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**Errors:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.


### MixtureDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**Errors:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.


### WrapAroundDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**Errors:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.


### HaltonPoint

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.

**Errors:** The length of `out` is 0 or above 1000. The list stays as it was.


### NthPrime

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Inputs:**
- `j`: place in the list, counted from 0, a whole number from 0 to 999.

**Result:** A prime number. Place 0 gives 2 and place 999 gives 7919.

**Errors:** `j` is 1000 or more.


### DimensionSeed

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Inputs:**
- `seed`: the main key, any whole number from 0 to 18446744073709551615.
- `j`: the place of the dimension, counted from 0. Any whole number that fits the type `usize`.

**Result:** A whole number from 0 to 18446744073709551615.

**Errors:** It never fails.


### Mix64

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Inputs:**
- `x`: any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. The same input always gives the same result.

**Errors:** It never fails.


### KorobovGenerator

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Inputs:**
- `a`: the base number, a whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the vector. Its length is the dimension.

**Result:** The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`.

**Errors:** `n_points` is 0. The list stays as it was.


### LatticePoint

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**Errors:** `n_points` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was.


### ShiftedLatticePoint

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `shift`: the shifts, a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point.

**Errors:** `n_points` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was.


### OwenScrambleU64

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Inputs:**
- `x`: a fixed-point number, any whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.

**Errors:** It never fails.


### OwenVanDerCorput

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**Errors:** It never fails.


### OwenSobolPoint

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**Errors:** The length of `out` is 0 or above 1000. The list stays as it was.


### LeapedHaltonPoint

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Inputs:**
- `n`: index of the point, a whole number. The product of `n` and `leap` must not pass 18446744073709551615.
- `leap`: the step, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.

**Errors:** The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was.


### ScrambledHaltonPoint

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**Errors:** The length of `out` is 0 or above 1000. The list stays as it was.


### ScrambledRadicalInverse

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: a prime number from 2 to 7919. It must be one of the first 1000 primes.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 does not always give 0.

**Errors:** `base` is not one of the first 1000 primes.


### RadicalInverse

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1).
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 gives 0.

**Errors:** `base` is below 2.


### RadicalInverseExact

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.

**Errors:** `base` is below 2.


### UnitFromU64

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Inputs:**
- `x`: a fixed-point number, a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.

**Errors:** It never fails.


### VanDerCorput

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**Errors:** It never fails.


### SobolPoint

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.

**Errors:** The length of `out` is 0 or above 1000. The list stays as it was.


### SobolPointU64

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.

**Errors:** The length of `out` is 0 or above 1000. The list stays as it was.


### SobolPointU64With

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point.

**Result:** One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.

**Errors:** `out` is empty or longer than the active dimension of the table. The list stays as it was.


### SobolPointWith

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table.

**Result:** One float (`f32` or `f64`) for each place of `out`, each from 0 up to, but not including, 1.

**Errors:** `out` is empty or longer than the active dimension of the table. The list stays as it was.


### SobolPointsWith

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `count`: how many points to make, a whole number.
- `out`: the list that receives the points, one point after another. Its length must be `count` times the active dimension of the table.

**Result:** The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**Errors:** `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was.


### SobolTable::new

In C#, the method is `SobolTableInit`.

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Inputs:**
- `dim`: the count of active dimensions, a whole number from 1 to 1000. It must not be above the capacity `D` that you pick when you write the code.

**Result:** A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.

**Errors:** `dim` is 0, or above 1000, or above the capacity `D`.


## Release notes

Version 0.1.2 provides the C# binding for all C exports, f32 and f64 spans,
exact fractions, Sobol tables, and one exception class with the error kind.

More: <https://github.com/ricemath/ricemath-qmc/tree/main/csharp>

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
