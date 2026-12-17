# ricemath-qmc for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)

## What it does

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly. They are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. The same call gives the same points on every computer.

## Install

You need R, a C compiler and the Rust tool `cargo`. Run these commands in the source folder:

```sh
cargo build --release -p ricemath-qmc-capi
PKG_CPPFLAGS="-I$PWD/capi/include" PKG_LIBS="$PWD/target/release/libricemath_qmc_capi.a -ldl -lpthread -lm" R CMD INSTALL r
```

## Example

```r
library(ricemathqmc)
points <- qmc_halton_points(0, 2, 4)
print(points[, 1])
print(qmc_sobol_point(1, 3))
```

Output:

```text
[1] 0.00 0.50 0.25 0.75
[1] 0.5 0.5 0.5
```

## Whole numbers

R has no 64-bit whole number. Give a number up to 2 to the power 53, or give the digits as text, such as `"18446744073709551615"`. A 64-bit result comes back as text.

## Precision

Most functions take `precision = "double"` (the default) or `precision = "single"`. The single form cuts the result to about 7 digits.

## How to read an error

A rejected input stops the call with an error of class `qmc_error`. R goes on. The error has the fields `kind`, `field` (the input that is wrong), `reason` and `code`.

```r
e <- tryCatch(qmc_radical_inverse(1, 1), qmc_error = function(e) e)
print(e$kind)
print(e$field)
```

Output:

```text
[1] "invalid_input"
[1] "base"
```

A value that is not a whole number, such as -1 for an index, gives a plain R error that names the input.

## Radical inverses and conversions

### radical_inverse

**Call:** `qmc_radical_inverse(n, base)`

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1).
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A number from 0 up to, but not including, 1. Index 0 gives 0.

**It fails when:** `base` is below 2.

**Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### radical_inverse_exact

**Call:** `qmc_radical_inverse_exact(n, base)`

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.

**It fails when:** `base` is below 2.

**Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### van_der_corput

**Call:** `qmc_van_der_corput(n)`

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.

**Result:** A number from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### unit_from_u64

**Call:** `qmc_unit_from_u64(x)`

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Inputs:**
- `x`: a fixed-point number, a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64.

**Result:** A number from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.

**It fails when:** It never fails.

**Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

## Halton and Hammersley points

### nth_prime

**Call:** `qmc_nth_prime(j)`

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Inputs:**
- `j`: place in the list, counted from 0, a whole number from 0 to 999.

**Result:** A prime number. Place 0 gives 2 and place 999 gives 7919.

**It fails when:** `j` is 1000 or more.

**Method:** It reads the number from a fixed table of the first 1000 primes.

### halton_point

**Call:** `qmc_halton_point(n, dim)`

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `dim`: the dimension, from 1 to 1000.

**Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.

**It fails when:** The length of the result is 0 or above 1000.

**Method:** It takes the radical inverse of the index in the prime base of each place.

### halton_points

**Call:** `qmc_halton_points(start, dim, count)`

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Inputs:**
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `dim`: the count of numbers in one point, from 1 to 1000.

**Result:** The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `dim` is 0 or above 1000, or the length of the result is not a multiple of `dim`, or the last index passes 18446744073709551615.

**Method:** It calls the single-point rule for each row.

### hammersley_point

**Call:** `qmc_hammersley_point(i, n_points, dim)`

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Inputs:**
- `i`: index of the point, a whole number below `n_points`.
- `n_points`: the total count of points in the set, a whole number from 1 to 18446744073709551615.
- `dim`: the dimension, from 1 to 1000.

**Result:** The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1.

**It fails when:** The length of the result is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`.

**Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### leaped_halton_point

**Call:** `qmc_leaped_halton_point(n, leap, dim)`

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Inputs:**
- `n`: index of the point, a whole number. The product of `n` and `leap` must not pass 18446744073709551615.
- `leap`: the step, a whole number from 1 to 18446744073709551615.
- `dim`: the dimension, from 1 to 1000.

**Result:** The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.

**It fails when:** The length of the result is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large.

**Method:** It multiplies the index by the step and takes the Halton point at that index.

## Sobol points

### sobol_point_u64

**Call:** `qmc_sobol_point_u64(n, dim)`

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `dim`: the dimension, from 1 to 1000.

**Result:** One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.

**It fails when:** The length of the result is 0 or above 1000.

**Method:** It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.

### sobol_point

**Call:** `qmc_sobol_point(n, dim)`

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `dim`: the dimension, from 1 to 1000.

**Result:** One number for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.

**It fails when:** The length of the result is 0 or above 1000.

**Method:** It makes the fixed-point point and cuts it to the float type.

### SobolTable::new

**Call:** `qmc_sobol_table(dim)`

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Inputs:**
- `dim`: the count of active dimensions, a whole number from 1 to 1000. It must not be above 64.

**Result:** A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.

**It fails when:** `dim` is 0, or above 1000, or above 64.

**Method:** It computes the direction numbers once and stores them in an array.

### sobol_point_u64_with

**Call:** `qmc_sobol_point_u64_with(table, n)`

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Inputs:**
- `table`: a table from `qmc_sobol_table`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.

**Result:** One whole number for each place of the result. Each stands for `x` divided by 2 to the power 64.

**It fails when:** the result is empty or longer than the active dimension of the table.

**Method:** It combines the stored direction numbers with the exclusive-or operation.

### sobol_point_with

**Call:** `qmc_sobol_point_with(table, n)`

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Inputs:**
- `table`: a table from `qmc_sobol_table`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.

**Result:** One number for each place of the result, each from 0 up to, but not including, 1.

**It fails when:** the result is empty or longer than the active dimension of the table.

**Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### sobol_points_with

**Call:** `qmc_sobol_points_with(table, start, count)`

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Inputs:**
- `table`: a table from `qmc_sobol_table`.
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `count`: how many points to make, a whole number.

**Result:** The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `count` times the dimension is too large, or the length of the result is wrong, or the last index passes 18446744073709551615.

**Method:** It makes each point from the stored numbers and cuts it to the float type.

## Lattice rules

### lattice_point

**Call:** `qmc_lattice_point(n, n_points, generator)`

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of the result.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** `n_points` is 0, or the result is empty, or `generator` and the result differ in length.

**Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### korobov_generator

**Call:** `qmc_korobov_generator(a, n_points, dim)`

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Inputs:**
- `a`: the base number, a whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.

**Result:** The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`.

**It fails when:** `n_points` is 0.

**Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### shifted_lattice_point

**Call:** `qmc_shifted_lattice_point(n, n_points, generator, shift)`

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of the result.
- `shift`: the shifts, a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of the result.

**Result:** One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point.

**It fails when:** `n_points` is 0, or the result is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from the result.

**Method:** It takes the lattice point, adds the shift and drops the whole part.

## Scrambling and seeds

### mix64

**Call:** `qmc_mix64(x)`

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Inputs:**
- `x`: any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. The same input always gives the same result.

**It fails when:** It never fails.

**Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### dimension_seed

**Call:** `qmc_dimension_seed(seed, j)`

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Inputs:**
- `seed`: the main key, any whole number from 0 to 18446744073709551615.
- `j`: the place of the dimension, counted from 0. Any whole number from 0.

**Result:** A whole number from 0 to 18446744073709551615.

**It fails when:** It never fails.

**Method:** It mixes the main key with the mixed place number.

### scrambled_radical_inverse

**Call:** `qmc_scrambled_radical_inverse(n, base, seed)`

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: a prime number from 2 to 7919. It must be one of the first 1000 primes.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A number from 0 up to, but not including, 1. Index 0 does not always give 0.

**It fails when:** `base` is not one of the first 1000 primes.

**Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### scrambled_halton_point

**Call:** `qmc_scrambled_halton_point(n, seed, dim)`

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.
- `dim`: the dimension, from 1 to 1000.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of the result is 0 or above 1000.

**Method:** It scrambles each number with its own key from `dimension_seed`.

### owen_scramble_u64

**Call:** `qmc_owen_scramble_u64(x, seed)`

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Inputs:**
- `x`: a fixed-point number, any whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.

**It fails when:** It never fails.

**Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### owen_van_der_corput

**Call:** `qmc_owen_van_der_corput(n, seed)`

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A number from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### owen_sobol_point

**Call:** `qmc_owen_sobol_point(n, seed, dim)`

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set.
- `dim`: the dimension, from 1 to 1000.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of the result is 0 or above 1000.

**Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

## Discrepancy

### l2_star_discrepancy_squared

**Call:** `qmc_l2_star_discrepancy_squared(points, dim)`

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### centered_discrepancy_squared

**Call:** `qmc_centered_discrepancy_squared(points, dim)`

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### wrap_around_discrepancy_squared

**Call:** `qmc_wrap_around_discrepancy_squared(points, dim)`

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### mixture_discrepancy_squared

**Call:** `qmc_mixture_discrepancy_squared(points, dim)`

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.
## More functions

### symmetric_discrepancy_squared

**Call:** `qmc_symmetric_discrepancy_squared(points, dim)`

**In plain words:** Tells you how uneven a set of points is, with the symmetric measure. A smaller number is better.

**Inputs:**
- `points`: a matrix with one point in each row, or a vector with `dim`. Each number is from 0 to 1.

**Result:** A number that is 0 or more.

**It fails when:** The points or `dim` are not valid.

### unanchored_discrepancy_squared

**Call:** `qmc_unanchored_discrepancy_squared(points, dim)`

**In plain words:** Tells you how uneven a set of points is, over all boxes inside the cube. A smaller number is better.

**Inputs:**
- `points`: a matrix with one point in each row, or a vector with `dim`. Each number is from 0 to 1.

**Result:** A number that is 0 or more.

**It fails when:** The points or `dim` are not valid.

### weighted_l2_star_discrepancy_squared

**Call:** `qmc_weighted_l2_star_discrepancy_squared(points, weights, dim)`

**In plain words:** The star measure with a weight for each dimension.

**Inputs:**
- `points`: a matrix with one point in each row, or a vector with `dim`. Each number is from 0 to 1.
- `weights`: one weight for each dimension, a number of 0 or more.

**Result:** A number that is 0 or more.

**It fails when:** The points, weights or `dim` are not valid.

### weighted_centered_discrepancy_squared

**Call:** `qmc_weighted_centered_discrepancy_squared(points, weights, dim)`

**In plain words:** The centered measure with a weight for each dimension.

**Inputs:**
- `points`: a matrix with one point in each row, or a vector with `dim`. Each number is from 0 to 1.
- `weights`: one weight for each dimension, a number of 0 or more.

**Result:** A number that is 0 or more.

**It fails when:** The points, weights or `dim` are not valid.

### star_discrepancy_1d

**Call:** `qmc_star_discrepancy_1d(points)`

**In plain words:** The exact star discrepancy of points on a line.

**Inputs:**
- `points`: numbers from 0 to 1.

**Result:** A number from 0 to 1. It is not squared.

**It fails when:** A number is outside 0 to 1, or there are no points.

### star_discrepancy_2d

**Call:** `qmc_star_discrepancy_2d(points)`

**In plain words:** The exact star discrepancy of points in a square.

**Inputs:**
- `points`: a matrix with 2 columns, or x and y values one after another. Each is from 0 to 1.

**Result:** A number from 0 to 1. It is not squared.

**It fails when:** The points are not valid.

### cbc_generator

**Call:** `qmc_cbc_generator(n_points, weights)`

**In plain words:** Searches for a good generating vector, one number at a time.

**Inputs:**
- `n_points`: the count of points.
- `weights`: one weight for each dimension, a number of 0 or more.

**Result:** A list with `generator` (whole numbers as text) and `criterion` (smaller is better).

**It fails when:** `n_points` or the weights are not valid.

### lattice_criterion

**Call:** `qmc_lattice_criterion(n_points, generator, weights)`

**In plain words:** Gives the score of a generating vector. A smaller number is better.

**Inputs:**
- `n_points`: the count of points.
- `generator`: the generating vector, whole numbers, one for each dimension.
- `weights`: one weight for each dimension, a number of 0 or more.

**Result:** A number.

**It fails when:** The inputs are not valid.

### embedded_lattice_point

**Call:** `qmc_embedded_lattice_point(i, m_max, generator)`

**In plain words:** Gives one point of a lattice rule that you can grow in steps of 2.

**Inputs:**
- `i`: index of the point.
- `m_max`: the largest set has 2 to the power `m_max` points.
- `generator`: the generating vector, whole numbers, one for each dimension.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The inputs are not valid.

### embedded_lattice_point_u64

**Call:** `qmc_embedded_lattice_point_u64(i, m_max, generator)`

**In plain words:** The same point as fixed-point whole numbers.

**Inputs:**
- `i`, `m_max`, `generator`: as above.

**Result:** Whole numbers as text.

**It fails when:** The inputs are not valid.

### permuted_radical_inverse

**Call:** `qmc_permuted_radical_inverse(n, base, seed)`

**In plain words:** A mirrored-digit number with its digits put in a random order.

**Inputs:**
- `n`: index.
- `base`: a prime from 2 to 7919.
- `seed`: the key.

**Result:** A number from 0 up to, but not including, 1.

**It fails when:** `base` is not one of the first 1000 primes.

### permuted_halton_point

**Call:** `qmc_permuted_halton_point(n, seed, dim)`

**In plain words:** A Halton point with permuted digits.

**Inputs:**
- `n`: index of the point, a whole number from 0.
- `seed`: the key, a whole number from 0.
- `dim`: the dimension, from 1 to 1000.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** `dim` is not from 1 to 1000.

### digital_shift_sobol_point

**Call:** `qmc_digital_shift_sobol_point(n, seed, dim)`

**In plain words:** A Sobol point moved by a random bit pattern.

**Inputs:**
- `n`: index of the point, a whole number from 0.
- `seed`: the key, a whole number from 0.
- `dim`: the dimension, from 1 to 1000.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** `dim` is not from 1 to 1000.

### lms_sobol_point

**Call:** `qmc_lms_sobol_point(n, seed, dim)`

**In plain words:** A Sobol point with a linear scramble.

**Inputs:**
- `n`: index of the point, a whole number from 0.
- `seed`: the key, a whole number from 0.
- `dim`: the dimension, from 1 to 1000.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** `dim` is not from 1 to 1000.

### lms_sobol_point_u64

**Call:** `qmc_lms_sobol_point_u64(n, seed, dim)`

**In plain words:** The same point as fixed-point whole numbers.

**Inputs:**
- `n`: index of the point, a whole number from 0.
- `seed`: the key, a whole number from 0.
- `dim`: the dimension, from 1 to 1000.

**Result:** Whole numbers as text.

**It fails when:** `dim` is not from 1 to 1000.

### interlaced_sobol_point

**Call:** `qmc_interlaced_sobol_point(n, alpha, dim)`

**In plain words:** A Sobol point made from interlaced bits, for smooth functions.

**Inputs:**
- `n`: index.
- `alpha`: the interlacing factor, a whole number.
- `dim`: the dimension.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** `alpha` or `dim` is out of range.

### interlaced_sobol_point_u64

**Call:** `qmc_interlaced_sobol_point_u64(n, alpha, dim)`

**In plain words:** The same point as fixed-point whole numbers.

**Inputs:**
- `n`, `alpha`, `dim`: as above.

**Result:** Whole numbers as text.

**It fails when:** `alpha` or `dim` is out of range.

## Release notes

### 0.1.1

First R package.

Source folder: https://github.com/ricemath/ricemath-qmc/tree/main/r

Not in this language: batch_kernel, l2_star_discrepancy_squared_batch, centered_discrepancy_squared_batch, wrap_around_discrepancy_squared_batch, mixture_discrepancy_squared_batch

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
