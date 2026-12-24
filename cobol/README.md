# ricemath-qmc for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly than random points. These points are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample runs.

This is the COBOL binding of the library. It is for people who write COBOL with GnuCOBOL 3 or later. You do not need to know Rust or C. Your program calls the C library of this project with `CALL`. The folder `cobol/copy` holds the copybooks. They name the status codes and the constants.

## Words to know

- **Point:** a list of numbers. Each number is at least 0 and below 1.
- **Dimension:** the count of numbers in one point. This library allows at most 1000.
- **Index:** the position of a point in a sequence. The first point has index 0.
- **Seed:** the whole number that is the key of a scramble. The same seed always gives the same result.

## Install

You need `cobc` (GnuCOBOL 3 or later) and a Rust toolchain. Build the C library, then compile your program with the copybooks:

```sh
cargo build --release -p ricemath-qmc-capi
cobc -x -free -fstatic-call -I cobol/copy -o myprog myprog.cob \
  target/release/libricemath_qmc_capi.a -lpthread -ldl -lm
```

## Quick start

This program asks for a radical inverse in base 1, which is not allowed, and shows the status. Then it asks for the radical inverse of 5 in base 2 and shows the result.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-qmc-const.cpy".
       COPY "ricemath-qmc-detail.cpy".
       01 WS-IDX     BINARY-DOUBLE UNSIGNED VALUE 5.
       01 WS-BASE    BINARY-LONG VALUE 1.
       01 WS-R       COMP-2.
       01 WS-ST      BINARY-LONG.
       01 WS-KIND    BINARY-LONG.
       01 WS-SHOW    PIC 9.999999.
       PROCEDURE DIVISION.
           CALL "rm_qmc_radical_inverse" USING BY VALUE WS-IDX
               BY VALUE WS-BASE BY REFERENCE WS-R
               RM-QMC-ERROR-DETAIL RETURNING WS-ST
           CALL "rm_qmc_error_kind" USING BY VALUE WS-ST
               RETURNING WS-KIND
           DISPLAY WS-KIND
           MOVE 2 TO WS-BASE
           CALL "rm_qmc_radical_inverse" USING BY VALUE WS-IDX
               BY VALUE WS-BASE BY REFERENCE WS-R
               RM-QMC-ERROR-DETAIL RETURNING WS-ST
           MOVE WS-R TO WS-SHOW
           DISPLAY WS-SHOW
           STOP RUN.
```

It prints this:
```text
+0000000001
0.625000
```

## How to read an error

Each function returns a status code in `RETURNING`. The last argument is a detail record (`ricemath-qmc-detail.cpy`) that gets the reason of an error, or a null pointer if you do not want it. Call `rm_qmc_error_kind` with the status to get the kind. The value 0 (`RM-QMC-OK`) means success. Any other value means an error: 1 is `RM-QMC-INVALID-INPUT`, 2 is `RM-QMC-LENGTH-MISMATCH`, 3 is `RM-QMC-NULL-POINTER`, 4 is `RM-QMC-PANIC` and 5 is `RM-QMC-UNKNOWN-ERROR`. The function does not stop the program and does not change the result argument.

## Functions

Pass a `double` as `COMP-2` and a `float` as `COMP-1`. Pass whole numbers with the width of the C type: `BINARY-DOUBLE UNSIGNED` for 64 bits and `BINARY-LONG` for 32 bits. Pass scalars `BY VALUE` and lists `BY REFERENCE`. The header has no callback, so there is no `PROCEDURE-POINTER` to pass.

Not in this language: `batch_kernel`, `centered_discrepancy_squared_batch`, `l2_star_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`.

The batch functions are in the Rust library only.

### `halton_points`

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Call:** `CALL "rm_qmc_halton_points"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_halton_points_f32` where it exists.

**Inputs:**
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `dim`: the count of numbers in one point, from 1 to 1000.
- `out`: the list that receives the points, one point after another. Its length must be a multiple of `dim`. It can be empty.

**Result:** The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was.

**Method:** It calls the single-point rule for each row.

### `hammersley_point`

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Call:** `CALL "rm_qmc_hammersley_point"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_hammersley_point_f32` where it exists.

**Inputs:**
- `i`: index of the point, a whole number below `n_points`.
- `n_points`: the total count of points in the set, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`. The list stays as it was.

**Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### `centered_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Call:** `CALL "rm_qmc_centered_discrepancy_squared"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_centered_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### `l2_star_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Call:** `CALL "rm_qmc_l2_star_discrepancy_squared"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_l2_star_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### `mixture_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Call:** `CALL "rm_qmc_mixture_discrepancy_squared"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_mixture_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### `wrap_around_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Call:** `CALL "rm_qmc_wrap_around_discrepancy_squared"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_wrap_around_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### `halton_point`

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Call:** `CALL "rm_qmc_halton_point"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_halton_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It takes the radical inverse of the index in the prime base of each place.

### `nth_prime`

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Call:** `CALL "rm_qmc_nth_prime"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_nth_prime_f32` where it exists.

**Inputs:**
- `j`: place in the list, counted from 0, a whole number from 0 to 999.

**Result:** A prime number. Place 0 gives 2 and place 999 gives 7919.

**It fails when:** `j` is 1000 or more.

**Method:** It reads the number from a fixed table of the first 1000 primes.

### `dimension_seed`

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Call:** `CALL "rm_qmc_dimension_seed"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_dimension_seed_f32` where it exists.

**Inputs:**
- `seed`: the main key, any whole number from 0 to 18446744073709551615.
- `j`: the place of the dimension, counted from 0. Any whole number that fits the type `usize`.

**Result:** A whole number from 0 to 18446744073709551615.

**It fails when:** It never fails.

**Method:** It mixes the main key with the mixed place number.

### `mix64`

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Call:** `CALL "rm_qmc_mix64"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_mix64_f32` where it exists.

**Inputs:**
- `x`: any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. The same input always gives the same result.

**It fails when:** It never fails.

**Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### `korobov_generator`

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Call:** `CALL "rm_qmc_korobov_generator"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_korobov_generator_f32` where it exists.

**Inputs:**
- `a`: the base number, a whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the vector. Its length is the dimension.

**Result:** The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`.

**It fails when:** `n_points` is 0. The list stays as it was.

**Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### `lattice_point`

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Call:** `CALL "rm_qmc_lattice_point"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_lattice_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** `n_points` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was.

**Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### `shifted_lattice_point`

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Call:** `CALL "rm_qmc_shifted_lattice_point"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_shifted_lattice_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `shift`: the shifts, a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point.

**It fails when:** `n_points` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was.

**Method:** It takes the lattice point, adds the shift and drops the whole part.

### `owen_scramble_u64`

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Call:** `CALL "rm_qmc_owen_scramble_u64"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_owen_scramble_u64_f32` where it exists.

**Inputs:**
- `x`: a fixed-point number, any whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.

**It fails when:** It never fails.

**Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### `owen_van_der_corput`

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Call:** `CALL "rm_qmc_owen_van_der_corput"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_owen_van_der_corput_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### `owen_sobol_point`

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Call:** `CALL "rm_qmc_owen_sobol_point"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_owen_sobol_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

### `leaped_halton_point`

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Call:** `CALL "rm_qmc_leaped_halton_point"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_leaped_halton_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number. The product of `n` and `leap` must not pass 18446744073709551615.
- `leap`: the step, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was.

**Method:** It multiplies the index by the step and takes the Halton point at that index.

### `scrambled_halton_point`

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Call:** `CALL "rm_qmc_scrambled_halton_point"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_scrambled_halton_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It scrambles each number with its own key from `dimension_seed`.

### `scrambled_radical_inverse`

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Call:** `CALL "rm_qmc_scrambled_radical_inverse"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_scrambled_radical_inverse_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: a prime number from 2 to 7919. It must be one of the first 1000 primes.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 does not always give 0.

**It fails when:** `base` is not one of the first 1000 primes.

**Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### `radical_inverse`

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Call:** `CALL "rm_qmc_radical_inverse"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_radical_inverse_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1).
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 gives 0.

**It fails when:** `base` is below 2.

**Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### `radical_inverse_exact`

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Call:** `CALL "rm_qmc_radical_inverse_exact"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_radical_inverse_exact_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.

**It fails when:** `base` is below 2.

**Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### `unit_from_u64`

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Call:** `CALL "rm_qmc_unit_from_u64"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_unit_from_u64_f32` where it exists.

**Inputs:**
- `x`: a fixed-point number, a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.

**It fails when:** It never fails.

**Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

### `van_der_corput`

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Call:** `CALL "rm_qmc_van_der_corput"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_van_der_corput_f32` where it exists.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### `sobol_point`

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Call:** `CALL "rm_qmc_sobol_point"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_sobol_point_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It makes the fixed-point point and cuts it to the float type.

### `sobol_point_u64`

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Call:** `CALL "rm_qmc_sobol_point_u64"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_sobol_point_u64_f32` where it exists.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It combines the direction numbers of the set bits of the index, in natural order, with the exclusive-or operation.

### `sobol_point_u64_with`

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Call:** `CALL "rm_qmc_sobol_point_u64_with"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_sobol_point_u64_with_f32` where it exists.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point.

**Result:** One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** It combines the stored direction numbers with the exclusive-or operation.

### `sobol_point_with`

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Call:** `CALL "rm_qmc_sobol_point_with"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_sobol_point_with_f32` where it exists.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table.

**Result:** One float (`f32` or `f64`) for each place of `out`, each from 0 up to, but not including, 1.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### `sobol_points_with`

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Call:** `CALL "rm_qmc_sobol_points_with"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_sobol_points_with_f32` where it exists.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `count`: how many points to make, a whole number.
- `out`: the list that receives the points, one point after another. Its length must be `count` times the active dimension of the table.

**Result:** The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was.

**Method:** It makes each point from the stored numbers and cuts it to the float type.

### `SobolTable::new`

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Call:** `CALL "rm_qmc_sobol_table_init"` with the inputs below, then the result field last. The returned status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_sobol_table_init_f32` where it exists.

**Inputs:**
- `dim`: the count of active dimensions, a whole number from 1 to 1000. It must not be above the capacity `D` that you pick when you write the code.

**Result:** A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.

**It fails when:** `dim` is 0, or above 1000, or above the capacity `D`.

**Method:** It computes the direction numbers once and stores them in an array.

## More functions of the C library

These functions are new on this page. They are called the same way as the functions above. Units: all points and results are pure numbers (no unit). The tests are in `cobol/test/replay_data.cob`; run them with `bash cobol/test_data.sh`. They replay `tests/data` files at the tolerance of the Rust tests. The example output of each function is a row of those files. Every function has one invalid-input test.

The replay leaves out the rows of `cbc_generator` with more than 251 points, and the single-precision files of `permuted_halton_point` and `embedded_lattice_point`, to keep the run under 1 minute. The Rust tests cover them.

### `digital_shift_sobol_point`

**In plain words:** Fills one Sobol point with a random digital shift. Use it when you want a Sobol set that hides its first point.

**Call:** `CALL "rm_qmc_digital_shift_sobol_point"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_digital_shift_sobol_point_f32` where it exists.

**Inputs:**
- `n`: index of the point.
- `seed`: whole number, the key of the shift.
- `out`: list of `COMP-2` for the point; its length is the dimension (1 to 1000).

**Result:** Each number is from 0 up to, but not including, 1. The same seed gives the same point.

**It fails when:** The length of `out` is 0 or above 1000. The result stays as it was.

**Example:** `n` 0, `seed` 0, length 1.
Output (a row of the reference file): `0.6935121390102292`

### `lms_sobol_point`

**In plain words:** Fills one Sobol point with a linear matrix scramble and a digital shift. Use it when you want the Owen-like error rate at low cost. `rm_qmc_lms_sobol_point_u64` gives the 64 bit integer (`BINARY-DOUBLE UNSIGNED` list) in place of the float; the float is that integer over 2^64.

**Call:** `CALL "rm_qmc_lms_sobol_point"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_lms_sobol_point_f32` where it exists.

**Inputs:**
- `n`: index of the point.
- `seed`: whole number, the key of the scramble.
- `out`: list for the point; its length is the dimension (1 to 1000).

**Result:** Each float is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The result stays as it was.

**Example:** `n` 0, `seed` 0, length 1. The `_u64` call gives 12793040940332582595.
Output (a row of the reference file): `0.6935121390102292`

### `interlaced_sobol_point`

**In plain words:** Fills one interlaced Sobol point. Use it for smooth functions: higher `alpha` gives a higher order of convergence. `rm_qmc_interlaced_sobol_point_u64` gives the 64 bit integer.

**Call:** `CALL "rm_qmc_interlaced_sobol_point"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_interlaced_sobol_point_f32` where it exists.

**Inputs:**
- `n`: index of the point.
- `alpha`: `BINARY-LONG`, the order, 1 or more.
- `out`: list for the point; its length is the dimension (1 to 1000 divided by `alpha`).

**Result:** Each float is from 0 up to, but not including, 1.

**It fails when:** `alpha` is 0, or the length of `out` is 0 or too large. The result stays as it was.

**Example:** `n` 3, `alpha` 2, length 2. The `_u64` call gives 12682136550675316736 for each place.
Output (a row of the reference file): `0.6875`

### `permuted_radical_inverse`

**In plain words:** Gives the radical inverse of `n` in a base with a digit permutation that the seed picks. Use it to break the patterns of a Halton set.

**Call:** `CALL "rm_qmc_permuted_radical_inverse"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_permuted_radical_inverse_f32` where it exists.

**Inputs:**
- `n`: index.
- `base`: `BINARY-LONG`, 2 or more.
- `seed`: whole number.
- `out`: one `COMP-2`.

**Result:** A number from 0 up to, but not including, 1.

**It fails when:** `base` is 0, 1 or not a prime. The result stays as it was.

**Example:** `n` 0, `base` 2, `seed` 0.
Output (a row of the reference file): `0.9387147715502676`

### `permuted_halton_point`

**In plain words:** Fills one Halton point whose digits are permuted by a seed. Use it as a random Halton set.

**Call:** `CALL "rm_qmc_permuted_halton_point"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_permuted_halton_point_f32` where it exists.

**Inputs:**
- `n`: index of the point.
- `seed`: whole number.
- `out`: list for the point; its length is the dimension (1 to 1000).

**Result:** Each number is from 0 up to, but not including, 1; place `j` uses the prime at place `j` as its base.

**It fails when:** The length of `out` is 0 or above 1000. The result stays as it was.

**Example:** `n` 1, `seed` 0, length 2. The first number is 0.3548955994093112 and the second is 0.8470160190012962.
Output (a row of the reference file): `0.3548955994093112`

### `embedded_lattice_point`

**In plain words:** Fills one point of an embedded lattice: the first 2^m points are a lattice rule for each m up to `m_max`. Use it when you may stop at any power of 2. `rm_qmc_embedded_lattice_point_u64` gives the numerator over 2^`m_max`.

**Call:** `CALL "rm_qmc_embedded_lattice_point"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_embedded_lattice_point_f32` where it exists.

**Inputs:**
- `i`: index of the point.
- `m_max`: `BINARY-LONG`, from 1 to 63.
- `generator`: list of `BINARY-DOUBLE UNSIGNED`, one per place; `generator_len` is its length.
- `out`: list for the point; its length equals the generator length.

**Result:** Each number is from 0 up to, but not including, 1.

**It fails when:** `m_max` is outside 1 to 63, the generator is empty, or its length is not the length of `out`. The result stays as it was.

**Example:** `i` 1, `m_max` 2, generator 1 and 3. Both numbers are 0.5.
Output (a row of the reference file): `0.5`

### `lattice_criterion`

**In plain words:** Gives the worst-case error figure (the weighted P2 criterion, `e2`) of a lattice rule. Use it to compare generating vectors.

**Call:** `CALL "rm_qmc_lattice_criterion"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_lattice_criterion_f32` where it exists.

**Inputs:**
- `n_points`: the count of points, from 2 to 1048576.
- `generator`: list of `BINARY-DOUBLE UNSIGNED`; `generator_len` is its length.
- `weights`: list of `COMP-2`, 0 or more, as long as the generator; `weights_len` is its length.
- `out`: one `COMP-2`.

**Result:** The value of `e2`, 0 or more.

**It fails when:** `n_points` is below 2 or above 1048576, the generator is empty, the lengths differ, or a weight is negative or not a number. The result stays as it was.

**Example:** `n_points` 2, generator 1, weight 1.0.
Output (a row of the reference file): `0.25`

### `cbc_generator`

**In plain words:** Builds a generating vector one place after another (component by component) so that `e2` is small. Use it to get a good lattice rule for a given weight list.

**Call:** `CALL "rm_qmc_cbc_generator"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_cbc_generator_f32` where it exists.

**Inputs:**
- `n_points`: the count of points, from 2 to 1048576.
- `weights`: list of `COMP-2`; its length is the dimension.
- `out`: list of `BINARY-DOUBLE UNSIGNED` as long as `weights`; it gets the generating vector.
- `work`: scratch list of `COMP-2`, as long as `n_points` (or longer).
- `criterion`: one `COMP-2` that gets the final `e2`.

**Result:** `out` holds the vector and `criterion` holds its `e2`. Ties go to the smallest value.

**It fails when:** `n_points` is below 2 or above 1048576, a weight is negative or not a number, or the work list is too short. The result stays as it was.

**Example:** `n_points` 3, weights 1.0 and 0.25. The vector is 1 and 1.
Output (a row of the reference file): `e2 0.24074074074074073`

### `star_discrepancy_1d`

**In plain words:** Gives the star discrepancy (not squared) of points on a line. Use it when the dimension is 1.

**Call:** `CALL "rm_qmc_star_discrepancy_1d"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_star_discrepancy_1d_f32` where it exists.

**Inputs:**
- `points`: a list of `COMP-2`, one point after another, each from 0 to 1; `points_len` is its length (for 2D, a multiple of 2).
- `work`: scratch list of `COMP-2`; give 4 times the count of points, plus 4.
- `out`: one `COMP-2`.

**Result:** A number from 0 to 1.

**It fails when:** The points are empty, one is not a number or is outside 0 to 1, the length is odd (2D), or the work list is too short. The result stays as it was.

**Example:** The points 0.25 and 0.75 give 0.25.
Output (a row of the reference file): `0.25`

### `star_discrepancy_2d`

**In plain words:** Gives the star discrepancy (not squared) of points in the plane. Use it when the dimension is 2.

**Call:** `CALL "rm_qmc_star_discrepancy_2d"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_star_discrepancy_2d_f32` where it exists.

**Inputs:**
- `points`: a list of `COMP-2`, one point after another, each from 0 to 1; `points_len` is its length (for 2D, a multiple of 2).
- `work`: scratch list of `COMP-2`; give 4 times the count of points, plus 4.
- `out`: one `COMP-2`.

**Result:** A number from 0 to 1.

**It fails when:** The points are empty, one is not a number or is outside 0 to 1, the length is odd (2D), or the work list is too short. The result stays as it was.

**Example:** The first 2 Halton points.
Output (a row of the reference file): `0.83333333333333337`

### `symmetric_discrepancy_squared`

**In plain words:** Tells you how uneven a set is, with the symmetric measure (it counts a box and its mirror alike). The result is the square of the discrepancy.

**Call:** `CALL "rm_qmc_symmetric_discrepancy_squared"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_symmetric_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of `COMP-2`, one point after another, each from 0 to 1; `points_len` is its length; `dim`: the count of numbers in one point.

**Result:** A float that is 0 or more.

**It fails when:** `dim` is 0, the length is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. The result stays as it was.

**Example:** Points from the Halton set, dimension 1.
Output (a row of the reference file): `1.3333333333333333 (one point, dimension 1, halton:1)`

### `unanchored_discrepancy_squared`

**In plain words:** Tells you how uneven a set is, with boxes that need not touch a corner. The result is the square of the discrepancy.

**Call:** `CALL "rm_qmc_unanchored_discrepancy_squared"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_unanchored_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of `COMP-2`, one point after another, each from 0 to 1; `points_len` is its length; `dim`: the count of numbers in one point.

**Result:** A float that is 0 or more.

**It fails when:** `dim` is 0, the length is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. The result stays as it was.

**Example:** Points from the Halton set, dimension 1.
Output (a row of the reference file): `0.020833333333333332 (the first 2 Halton points, dimension 1)`

### `weighted_l2_star_discrepancy_squared`

**In plain words:** The star measure with a weight for each place. A small weight makes the place count less. The result is the square of the discrepancy.

**Call:** `CALL "rm_qmc_weighted_l2_star_discrepancy_squared"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_weighted_l2_star_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of `COMP-2`, one point after another, each from 0 to 1; `points_len` is its length; `dim`: the count of numbers in one point.
- `weights`: list of `COMP-2`, 0 or more, one per place; `weights_len` is its length.

**Result:** A float that is 0 or more.

**It fails when:** `dim` is 0, the length is not a positive multiple of `dim`, `weights_len` is not `dim`, a weight is negative or not a number, or a point is outside 0 to 1. The result stays as it was.

**Example:** Points from the Halton set, dimension 1, weight 1.0.
Output (a row of the reference file): `0.33333333333333331 (one Halton point, dimension 1, weight 1)`

### `weighted_centered_discrepancy_squared`

**In plain words:** The centered measure with a weight for each place. The result is the square of the discrepancy.

**Call:** `CALL "rm_qmc_weighted_centered_discrepancy_squared"` with the inputs below, then the result field last, then the detail record. The status goes in `RETURNING`. Scalars go `BY VALUE`, lists and results `BY REFERENCE`. The single-precision form is `rm_qmc_weighted_centered_discrepancy_squared_f32` where it exists.

**Inputs:**
- `points`: a list of `COMP-2`, one point after another, each from 0 to 1; `points_len` is its length; `dim`: the count of numbers in one point.
- `weights`: list of `COMP-2`, 0 or more, one per place; `weights_len` is its length.

**Result:** A float that is 0 or more.

**It fails when:** `dim` is 0, the length is not a positive multiple of `dim`, `weights_len` is not `dim`, a weight is negative or not a number, or a point is outside 0 to 1. The result stays as it was.

**Example:** Points from the Halton set, dimension 1, weight 1.0.
Output (a row of the reference file): `0.33333333333333331 (one Halton point, dimension 1, weight 1)`

## Release notes
Newest first. The [full list of changes](https://github.com/ricemath/ricemath-qmc/blob/main/CHANGELOG.md) covers all languages.

### Unreleased

- Page and tests for 17 more functions of the C library: `cbc_generator`, `digital_shift_sobol_point`, `embedded_lattice_point`, `interlaced_sobol_point`, `lattice_criterion`, `lms_sobol_point`, `permuted_halton_point`, `permuted_radical_inverse`, `star_discrepancy_1d`, `star_discrepancy_2d`, `symmetric_discrepancy_squared`, `unanchored_discrepancy_squared`, `weighted_centered_discrepancy_squared`, `weighted_l2_star_discrepancy_squared`, and the `_u64` forms.

### 0.1.0

- First version of the COBOL binding.
- It has the functions of the C library, in double and single precision.

## Help

The source folder is [cobol](https://github.com/ricemath/ricemath-qmc/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
