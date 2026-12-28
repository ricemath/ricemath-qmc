# PHP: ricemath-qmc

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-qmc/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qmc/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qmc/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qmc/blob/main/vb/README.md)

<!-- functions:begin (made by tools/gen_php.py) -->

| Method | Inputs | Result |
| --- | --- | --- |
| `Qmc::errorKind` | `code`: table, no unit | whole number, no unit |
| `Qmc::errorKindName` | `code`: table, no unit | text |
| `Qmc::version` | none | text |
| `Qmc::radicalInverse` and `Qmc::radicalInverseF32` | `n`: whole number, no unit; `base`: whole number, no unit | float, no unit |
| `Qmc::vanDerCorput` and `Qmc::vanDerCorputF32` | `n`: whole number, no unit | float, no unit |
| `Qmc::unitFromU64` and `Qmc::unitFromU64F32` | `x`: whole number, no unit | float, no unit |
| `Qmc::radicalInverseExact` | `n`: whole number, no unit; `base`: whole number, no unit | `Fraction`, no unit |
| `Qmc::nthPrime` | `j`: count, no unit | whole number, no unit |
| `Qmc::haltonPoint` and `Qmc::haltonPointF32` | `n`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::mix64` | `x`: whole number, no unit | whole number, no unit |
| `Qmc::dimensionSeed` | `seed`: whole number, no unit; `j`: count, no unit | whole number, no unit |
| `Qmc::owenVanDerCorput` and `Qmc::owenVanDerCorputF32` | `n`: whole number, no unit; `seed`: whole number, no unit | float, no unit |
| `Qmc::owenScrambleU64` | `x`: whole number, no unit; `seed`: whole number, no unit | whole number, no unit |
| `Qmc::scrambledRadicalInverse` and `Qmc::scrambledRadicalInverseF32` | `n`: whole number, no unit; `base`: whole number, no unit; `seed`: whole number, no unit | float, no unit |
| `Qmc::scrambledHaltonPoint` and `Qmc::scrambledHaltonPointF32` | `n`: whole number, no unit; `seed`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::leapedHaltonPoint` and `Qmc::leapedHaltonPointF32` | `n`: whole number, no unit; `leap`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::permutedRadicalInverse` and `Qmc::permutedRadicalInverseF32` | `n`: whole number, no unit; `base`: whole number, no unit; `seed`: whole number, no unit | float, no unit |
| `Qmc::permutedHaltonPoint` and `Qmc::permutedHaltonPointF32` | `n`: whole number, no unit; `seed`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::owenSobolPoint` and `Qmc::owenSobolPointF32` | `n`: whole number, no unit; `seed`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::digitalShiftSobolPoint` and `Qmc::digitalShiftSobolPointF32` | `n`: whole number, no unit; `seed`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::lmsSobolPointU64` | `n`: whole number, no unit; `seed`: whole number, no unit; `outLen`: count of slots, no unit | list of whole number, no unit |
| `Qmc::lmsSobolPoint` and `Qmc::lmsSobolPointF32` | `n`: whole number, no unit; `seed`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::hammersleyPoint` and `Qmc::hammersleyPointF32` | `i`: whole number, no unit; `nPoints`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::haltonPoints` and `Qmc::haltonPointsF32` | `start`: whole number, no unit; `dim`: count, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::korobovGenerator` | `a`: whole number, no unit; `nPoints`: whole number, no unit; `outLen`: count of slots, no unit | list of whole number, no unit |
| `Qmc::latticePoint` and `Qmc::latticePointF32` | `n`: whole number, no unit; `nPoints`: whole number, no unit; `generator`: list of whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::shiftedLatticePoint` and `Qmc::shiftedLatticePointF32` | `n`: whole number, no unit; `nPoints`: whole number, no unit; `generator`: list of whole number, no unit; `shift`: list of float, coordinate, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::cbcGenerator` and `Qmc::cbcGeneratorF32` | `nPoints`: whole number, no unit; `weights`: list of float, coordinate, no unit; `outLen`: count of slots, no unit; `workLen`: count of slots, no unit | list of whole number, no unit; float, no unit |
| `Qmc::latticeCriterion` and `Qmc::latticeCriterionF32` | `nPoints`: whole number, no unit; `generator`: list of whole number, no unit; `weights`: list of float, coordinate, no unit | float, no unit |
| `Qmc::embeddedLatticePoint` and `Qmc::embeddedLatticePointF32` | `i`: whole number, no unit; `mMax`: whole number, no unit; `generator`: list of whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::embeddedLatticePointU64` | `i`: whole number, no unit; `mMax`: whole number, no unit; `generator`: list of whole number, no unit; `outLen`: count of slots, no unit | list of whole number, no unit |
| `Qmc::sobolPoint` and `Qmc::sobolPointF32` | `n`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::sobolPointU64` | `n`: whole number, no unit; `outLen`: count of slots, no unit | list of whole number, no unit |
| `Qmc::interlacedSobolPointU64` | `n`: whole number, no unit; `alpha`: whole number, no unit; `outLen`: count of slots, no unit | list of whole number, no unit |
| `Qmc::interlacedSobolPoint` and `Qmc::interlacedSobolPointF32` | `n`: whole number, no unit; `alpha`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::sobolTableInit` | `dim`: count, no unit; `out`: list of table, no unit | `SobolTable`, no unit |
| `Qmc::sobolPointU64With` | `table`: list of table, no unit; `n`: whole number, no unit; `outLen`: count of slots, no unit | list of whole number, no unit |
| `Qmc::sobolPointWith` and `Qmc::sobolPointWithF32` | `table`: list of table, no unit; `n`: whole number, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::sobolPointsWith` and `Qmc::sobolPointsWithF32` | `table`: list of table, no unit; `start`: whole number, no unit; `count`: count, no unit; `outLen`: count of slots, no unit | list of float, no unit |
| `Qmc::l2StarDiscrepancySquared` and `Qmc::l2StarDiscrepancySquaredF32` | `points`: list of float, coordinate, no unit; `dim`: count, no unit | float, no unit |
| `Qmc::centeredDiscrepancySquared` and `Qmc::centeredDiscrepancySquaredF32` | `points`: list of float, coordinate, no unit; `dim`: count, no unit | float, no unit |
| `Qmc::wrapAroundDiscrepancySquared` and `Qmc::wrapAroundDiscrepancySquaredF32` | `points`: list of float, coordinate, no unit; `dim`: count, no unit | float, no unit |
| `Qmc::mixtureDiscrepancySquared` and `Qmc::mixtureDiscrepancySquaredF32` | `points`: list of float, coordinate, no unit; `dim`: count, no unit | float, no unit |
| `Qmc::symmetricDiscrepancySquared` and `Qmc::symmetricDiscrepancySquaredF32` | `points`: list of float, coordinate, no unit; `dim`: count, no unit | float, no unit |
| `Qmc::unanchoredDiscrepancySquared` and `Qmc::unanchoredDiscrepancySquaredF32` | `points`: list of float, coordinate, no unit; `dim`: count, no unit | float, no unit |
| `Qmc::weightedL2StarDiscrepancySquared` and `Qmc::weightedL2StarDiscrepancySquaredF32` | `points`: list of float, coordinate, no unit; `dim`: count, no unit; `weights`: list of float, coordinate, no unit | float, no unit |
| `Qmc::weightedCenteredDiscrepancySquared` and `Qmc::weightedCenteredDiscrepancySquaredF32` | `points`: list of float, coordinate, no unit; `dim`: count, no unit; `weights`: list of float, coordinate, no unit | float, no unit |
| `Qmc::starDiscrepancy1d` and `Qmc::starDiscrepancy1dF32` | `points`: list of float, coordinate, no unit; `workLen`: count of slots, no unit | float, no unit |
| `Qmc::starDiscrepancy2d` and `Qmc::starDiscrepancy2dF32` | `points`: list of float, coordinate, no unit; `workLen`: count of slots, no unit | float, no unit |

### radical_inverse

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Call:** `radicalInverse`; see the table for the inputs and the result.

### radical_inverse_exact

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Call:** `radicalInverseExact`; see the table for the inputs and the result.

### van_der_corput

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Call:** `vanDerCorput`; see the table for the inputs and the result.

### unit_from_u64

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Call:** `unitFromU64`; see the table for the inputs and the result.

### nth_prime

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Call:** `nthPrime`; see the table for the inputs and the result.

### halton_point

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Call:** `haltonPoint`; see the table for the inputs and the result.

### halton_points

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Call:** `haltonPoints`; see the table for the inputs and the result.

### hammersley_point

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Call:** `hammersleyPoint`; see the table for the inputs and the result.

### leaped_halton_point

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Call:** `leapedHaltonPoint`; see the table for the inputs and the result.

### sobol_point_u64

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Call:** `sobolPointU64`; see the table for the inputs and the result.

### sobol_point

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Call:** `sobolPoint`; see the table for the inputs and the result.

### SobolTable::new

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Call:** `Qmc::sobolTableInit`; see the table for the inputs and the result.

### sobol_point_u64_with

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Call:** `sobolPointU64With`; see the table for the inputs and the result.

### sobol_point_with

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Call:** `sobolPointWith`; see the table for the inputs and the result.

### sobol_points_with

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Call:** `sobolPointsWith`; see the table for the inputs and the result.

### lattice_point

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Call:** `latticePoint`; see the table for the inputs and the result.

### korobov_generator

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Call:** `korobovGenerator`; see the table for the inputs and the result.

### shifted_lattice_point

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Call:** `shiftedLatticePoint`; see the table for the inputs and the result.

### mix64

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Call:** `mix64`; see the table for the inputs and the result.

### dimension_seed

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Call:** `dimensionSeed`; see the table for the inputs and the result.

### scrambled_radical_inverse

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Call:** `scrambledRadicalInverse`; see the table for the inputs and the result.

### scrambled_halton_point

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Call:** `scrambledHaltonPoint`; see the table for the inputs and the result.

### owen_scramble_u64

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Call:** `owenScrambleU64`; see the table for the inputs and the result.

### owen_van_der_corput

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Call:** `owenVanDerCorput`; see the table for the inputs and the result.

### owen_sobol_point

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Call:** `owenSobolPoint`; see the table for the inputs and the result.

### l2_star_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Call:** `l2StarDiscrepancySquared`; see the table for the inputs and the result.

### centered_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Call:** `centeredDiscrepancySquared`; see the table for the inputs and the result.

### wrap_around_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Call:** `wrapAroundDiscrepancySquared`; see the table for the inputs and the result.

### mixture_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Call:** `mixtureDiscrepancySquared`; see the table for the inputs and the result.

### batch_kernel

**In plain words:** Show the batch method in use. This release uses the scalar method.

**Call:** `batchKernel`; see the table for the inputs and the result.

### l2_star_discrepancy_squared_batch

**In plain words:** Compute l2 star discrepancy squared for each point set. Each result has the same bits or error as a single call.

**Call:** `l2StarDiscrepancySquaredBatch`; see the table for the inputs and the result.

### centered_discrepancy_squared_batch

**In plain words:** Compute centered discrepancy squared for each point set. Each result has the same bits or error as a single call.

**Call:** `centeredDiscrepancySquaredBatch`; see the table for the inputs and the result.

### wrap_around_discrepancy_squared_batch

**In plain words:** Compute wrap around discrepancy squared for each point set. Each result has the same bits or error as a single call.

**Call:** `wrapAroundDiscrepancySquaredBatch`; see the table for the inputs and the result.

### mixture_discrepancy_squared_batch

**In plain words:** Compute mixture discrepancy squared for each point set. Each result has the same bits or error as a single call.

**Call:** `mixtureDiscrepancySquaredBatch`; see the table for the inputs and the result.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
