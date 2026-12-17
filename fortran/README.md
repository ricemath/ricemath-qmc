# ricemath-qmc for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly than random points. These points are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation.

This is the Fortran module of the library. It is for people who write Fortran. You do not need to know Rust or C. The module `ricemath_qmc` calls the C library of this project through `iso_c_binding`.

## Words to know

- **Point:** a list of numbers. Each number is at least 0 and below 1.
- **Dimension:** the count of numbers in one point. This library allows at most 1000.
- **Index:** the position of a point in a sequence. The first point has index 0.
- **Seed:** the whole number that is the key of a scramble. The same seed always gives the same result.
- **Discrepancy:** a number that tells how uneven a set of points is. A smaller number means a more even set.

## Install

You need `gfortran`, `fpm` (the Fortran package manager) and a Rust toolchain. Build the C library, then build the module:

```sh
cargo build --release -p ricemath-qmc-capi
cd fortran
LIBRARY_PATH=../target/release fpm build
```

To use the module in your own package, copy `fortran/src/ricemath_qmc.f90` into it. Link your program with `libricemath_qmc_capi.a` and add `-ldl -lpthread -lm`.

## Quick start

This program makes one Halton point, one Sobol point and eight Halton points in two dimensions. Then it calculates the squared L2-star discrepancy of the eight points. Then it asks for a radical inverse in base 1, which is not allowed, and shows the error.

```fortran
program example
  use iso_c_binding
  use ricemath_qmc
  implicit none
  real(c_double) :: p(3), q(3), pts(16), d, r
  integer(c_int32_t) :: st
  integer :: n
  st = qmc_halton_point(5_c_int64_t, p)
  print '(3f10.6)', p
  st = qmc_sobol_point(3_c_int64_t, q)
  print '(3f10.6)', q
  do n = 0, 7
    st = qmc_halton_point(int(n, c_int64_t), pts(2*n+1:2*n+2))
  end do
  st = qmc_l2_star_discrepancy_squared(pts, 2_c_size_t, d)
  print '(f10.6)', d
  st = qmc_radical_inverse(5_c_int64_t, 1_c_int32_t, r)
  print '(i0)', st
  print '(a)', qmc_error_kind_name(qmc_error_kind(st))
end program example
```

It prints this:
```text
  0.625000  0.777778  0.040000
  0.750000  0.250000  0.750000
  0.016228
513
invalid_input
```

## How to read an error

Each function returns a status code of type `integer(c_int32_t)`. The value 0 (`QMC_OK`) means success. Any other value means an error. The function does not stop the program and does not change the result argument. Call `qmc_error_kind(status)` to get the kind as a number and `qmc_error_kind_name(status)` to get its name. The kinds are `QMC_INVALID_INPUT` (1, an input is out of range), `QMC_LENGTH_MISMATCH` (2, a list has the wrong length), `QMC_NULL_POINTER` (3), `QMC_PANIC` (4) and `QMC_UNKNOWN_ERROR` (5). `qmc_version()` gives the version text of the library.

## Functions

Each function takes its inputs first and its result last. Whole numbers that the C library reads as unsigned are passed as signed integers of the same size with the same bits. A list argument is an array and its size is the length. Most functions with a `real(c_double)` result also have an `_f32` form with `real(c_float)`.

Not in this language: `batch_kernel`, `l2_star_discrepancy_squared_batch`, `centered_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`.

The batch functions are in the Rust library only.

### `halton_points`

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Call:** `status = qmc_halton_points(start, dim, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_halton_points_f32` where it exists.

**Inputs:**
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `dim`: the count of numbers in one point, from 1 to 1000.
- `out`: the list that receives the points, one point after another. Its length must be a multiple of `dim`. It can be empty.

**Result:** The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was.

**Method:** See the C library page for the method.

### `hammersley_point`

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Call:** `status = qmc_hammersley_point(i, n_points, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_hammersley_point_f32` where it exists.

**Inputs:**
- `i`: index of the point, a whole number below `n_points`.
- `n_points`: the total count of points in the set, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`. The list stays as it was.

**Method:** See the C library page for the method.

### `centered_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Call:** `status = qmc_centered_discrepancy_squared(points, dim, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_centered_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** See the C library page for the method.

### `l2_star_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Call:** `status = qmc_l2_star_discrepancy_squared(points, dim, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_l2_star_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** See the C library page for the method.

### `mixture_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Call:** `status = qmc_mixture_discrepancy_squared(points, dim, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_mixture_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** See the C library page for the method.

### `wrap_around_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Call:** `status = qmc_wrap_around_discrepancy_squared(points, dim, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_wrap_around_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** See the C library page for the method.

### `halton_point`

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Call:** `status = qmc_halton_point(n, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_halton_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** See the C library page for the method.

### `nth_prime`

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Call:** `status = qmc_nth_prime(j, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_nth_prime_f32` where it exists.

**Inputs:**
- `j`: place in the list, counted from 0, a whole number from 0 to 999.

**Result:** A prime number. Place 0 gives 2 and place 999 gives 7919.

**It fails when:** `j` is 1000 or more.

**Method:** See the C library page for the method.

### `dimension_seed`

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Call:** `status = qmc_dimension_seed(seed, j, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_dimension_seed_f32` where it exists.

**Inputs:**
- `seed`: the main key, any whole number from 0 to 18446744073709551615.
- `j`: the place of the dimension, counted from 0. Any whole number that fits the type `usize`.

**Result:** A whole number from 0 to 18446744073709551615.

**It fails when:** It never fails.

**Method:** See the C library page for the method.

### `mix64`

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Call:** `status = qmc_mix64(x, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_mix64_f32` where it exists.

**Inputs:**
- `x`: any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. The same input always gives the same result.

**It fails when:** It never fails.

**Method:** See the C library page for the method.

### `korobov_generator`

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Call:** `status = qmc_korobov_generator(a, n_points, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_korobov_generator_f32` where it exists.

**Inputs:**
- `a`: the base number, a whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the vector. Its length is the dimension.

**Result:** The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`.

**It fails when:** `n_points` is 0. The list stays as it was.

**Method:** See the C library page for the method.

### `lattice_point`

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Call:** `status = qmc_lattice_point(n, n_points, generator, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_lattice_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** `n_points` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was.

**Method:** See the C library page for the method.

### `shifted_lattice_point`

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Call:** `status = qmc_shifted_lattice_point(n, n_points, generator, shift, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_shifted_lattice_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `shift`: the shifts, a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point.

**It fails when:** `n_points` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was.

**Method:** See the C library page for the method.

### `owen_scramble_u64`

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Call:** `status = qmc_owen_scramble_u64(x, seed, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_owen_scramble_u64_f32` where it exists.

**Inputs:**
- `x`: a fixed-point number, any whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.

**It fails when:** It never fails.

**Method:** See the C library page for the method.

### `owen_van_der_corput`

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Call:** `status = qmc_owen_van_der_corput(n, seed, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_owen_van_der_corput_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** See the C library page for the method.

### `owen_sobol_point`

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Call:** `status = qmc_owen_sobol_point(n, seed, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_owen_sobol_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** See the C library page for the method.

### `leaped_halton_point`

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Call:** `status = qmc_leaped_halton_point(n, leap, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_leaped_halton_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number. The product of `n` and `leap` must not pass 18446744073709551615.
- `leap`: the step, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was.

**Method:** See the C library page for the method.

### `scrambled_halton_point`

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Call:** `status = qmc_scrambled_halton_point(n, seed, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_scrambled_halton_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** See the C library page for the method.

### `scrambled_radical_inverse`

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Call:** `status = qmc_scrambled_radical_inverse(n, base, seed, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_scrambled_radical_inverse_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: a prime number from 2 to 7919. It must be one of the first 1000 primes.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 does not always give 0.

**It fails when:** `base` is not one of the first 1000 primes.

**Method:** See the C library page for the method.

### `radical_inverse`

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Call:** `status = qmc_radical_inverse(n, base, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_radical_inverse_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1).
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 gives 0.

**It fails when:** `base` is below 2.

**Method:** See the C library page for the method.

### `radical_inverse_exact`

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Call:** `status = qmc_radical_inverse_exact(n, base, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_radical_inverse_exact_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.

**It fails when:** `base` is below 2.

**Method:** See the C library page for the method.

### `unit_from_u64`

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Call:** `status = qmc_unit_from_u64(x, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_unit_from_u64_f32` where it exists.

**Inputs:**
- `x`: a fixed-point number, a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.

**It fails when:** It never fails.

**Method:** See the C library page for the method.

### `van_der_corput`

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Call:** `status = qmc_van_der_corput(n, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_van_der_corput_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** See the C library page for the method.

### `sobol_point`

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Call:** `status = qmc_sobol_point(n, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_sobol_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** See the C library page for the method.

### `sobol_point_u64`

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Call:** `status = qmc_sobol_point_u64(n, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_sobol_point_u64_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** See the C library page for the method.

### `sobol_point_u64_with`

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Call:** `status = qmc_sobol_point_u64_with(table, n, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_sobol_point_u64_with_f32` where it exists.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point.

**Result:** One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** See the C library page for the method.

### `sobol_point_with`

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Call:** `status = qmc_sobol_point_with(table, n, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_sobol_point_with_f32` where it exists.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table.

**Result:** One float (`f32` or `f64`) for each place of `out`, each from 0 up to, but not including, 1.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** See the C library page for the method.

### `sobol_points_with`

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Call:** `status = qmc_sobol_points_with(table, start, count, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_sobol_points_with_f32` where it exists.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `count`: how many points to make, a whole number.
- `out`: the list that receives the points, one point after another. Its length must be `count` times the active dimension of the table.

**Result:** The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was.

**Method:** See the C library page for the method.

### `SobolTable::new`

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Call:** `status = qmc_sobol_table_init(dim, out)`. The function returns the status code (0 is success). The result goes into the last argument. The `_f32` form is `qmc_sobol_table_init_f32` where it exists.

**Inputs:**
- `dim`: the count of active dimensions, a whole number from 1 to 1000. It must not be above the capacity `D` that you pick when you write the code.

**Result:** A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.

**It fails when:** `dim` is 0, or above 1000, or above the capacity `D`.

**Method:** See the C library page for the method.


## Release notes
Newest first. The [full list of changes](https://github.com/ricemath/ricemath-qmc/blob/main/CHANGELOG.md) covers all languages.

### 0.1.0

- First version of the Fortran module.
- The module has the functions of the C library, in double and single precision.

## Help
The source is in the [fortran folder](https://github.com/ricemath/ricemath-qmc/tree/main/fortran). To report a problem or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-qmc/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
