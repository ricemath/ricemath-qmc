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
@@CODE@@```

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

@@TABLE@@

Not in this language: @@MISSING@@ (the C library has no export for them; call the single-set methods in a loop).

@@SECTIONS@@
## Release notes

Version 0.1.2.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
