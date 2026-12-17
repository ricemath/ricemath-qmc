# ricemath-qmc

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> d52e36ee00c0f0ba36cfdec48bbeb2f7622c17ec

## In plain words

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly than random points. These points are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. For example, a builder wants to test a roof design. The builder picks 1000 combinations of span, slope and load. The points cover the range of combinations without big gaps. A person who writes software uses the library, for example an engineer, a scientist or a data analyst. The library gives the same points on every computer. It needs no other library.

## Words to know

- **Point:** a list of numbers. Each number is at least 0 and below 1.
- **Dimension:** the count of numbers in one point. A point with 3 numbers has dimension 3. This library allows at most 1000.
- **Index:** the position of a point in a sequence. The first point has index 0.
- **Quasi-random:** made by a fixed rule, not by chance, but spread out evenly. Other names are low-discrepancy and quasi-Monte Carlo (QMC).
- **Base:** the number that you use to write digits. Base 10 gives the usual digits. Base 2 gives bits.
- **Prime number:** a whole number above 1 that only 1 and itself divide. Examples are 2, 3, 5 and 7.
- **Radical inverse:** the number that you make when you write the index in a base and mirror the digits across the decimal point. Index 6 in base 2 is 110. The mirror is 0.011, which is 0.375.
- **Van der Corput sequence:** the radical inverse in base 2, for index 0, 1, 2 and on.
- **Halton sequence:** points that use the radical inverse with a different prime base for each number in the point.
- **Hammersley set:** like a Halton sequence, but the first number is the index divided by the total count of points. You must know the count first.
- **Sobol sequence:** another kind of quasi-random points. It works in base 2 with a table of whole numbers. This library uses its own table.
- **Direction numbers:** the table of whole numbers that sets how a Sobol sequence mixes bits.
- **Lattice rule:** a way to make points from a list of whole numbers. The points repeat after a fixed count.
- **Generating vector:** the list of whole numbers that sets a lattice rule. It has one number for each dimension.
- **Korobov vector:** a generating vector made from the powers of one whole number.
- **Shift modulo one:** you add a number and then drop the whole part. So 0.9 plus 0.3 gives 0.2.
- **Scrambling:** a change of the digits of the points by a key. The points stay even. Scrambling gives you many different but equally good sets.
- **Seed:** the whole number that is the key of a scramble. The same seed always gives the same result.
- **Owen scrambling:** a strong kind of scrambling for base 2 points. Each bit changes in a way that depends on the bits before it.
- **Discrepancy:** a number that tells how uneven a set of points is. A smaller number means a more even set.
- **Squared discrepancy:** the discrepancy multiplied by itself. This library gives the squared value.
- **Fixed-point number:** a whole number that stands for a fraction. The whole number `x` stands for `x` divided by 2 to the power 64.
- **Float:** a number with a decimal point in the computer. The types are `f32` (about 7 digits) and `f64` (about 15 digits).
- **Truncate:** cut off the digits that do not fit. This library cuts and does not round. So a result never reaches 1.
- **Exact fraction:** a fraction with a whole numerator and a whole denominator, with no rounding.

## Radical inverses and conversions

### radical_inverse

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1).
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 gives 0.

**It fails when:** `base` is below 2.

**Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### radical_inverse_exact

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.

**It fails when:** `base` is below 2.

**Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### van_der_corput

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### unit_from_u64

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Inputs:**
- `x`: a fixed-point number, a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.

**It fails when:** It never fails.

**Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

## Halton and Hammersley points

### nth_prime

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Inputs:**
- `j`: place in the list, counted from 0, a whole number from 0 to 999.

**Result:** A prime number. Place 0 gives 2 and place 999 gives 7919.

**It fails when:** `j` is 1000 or more.

**Method:** It reads the number from a fixed table of the first 1000 primes.

### halton_point

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It takes the radical inverse of the index in the prime base of each place.

### halton_points

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Inputs:**
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `dim`: the count of numbers in one point, from 1 to 1000.
- `out`: the list that receives the points, one point after another. Its length must be a multiple of `dim`. It can be empty.

**Result:** The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was.

**Method:** It calls the single-point rule for each row.

### hammersley_point

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Inputs:**
- `i`: index of the point, a whole number below `n_points`.
- `n_points`: the total count of points in the set, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`. The list stays as it was.

**Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### leaped_halton_point

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Inputs:**
- `n`: index of the point, a whole number. The product of `n` and `leap` must not pass 18446744073709551615.
- `leap`: the step, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was.

**Method:** It multiplies the index by the step and takes the Halton point at that index.

## Sobol points

### sobol_point_u64

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.

### sobol_point

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It makes the fixed-point point and cuts it to the float type.

### SobolTable::new

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Inputs:**
- `dim`: the count of active dimensions, a whole number from 1 to 1000. It must not be above the capacity `D` that you pick when you write the code.

**Result:** A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.

**It fails when:** `dim` is 0, or above 1000, or above the capacity `D`.

**Method:** It computes the direction numbers once and stores them in an array.

### sobol_point_u64_with

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point.

**Result:** One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** It combines the stored direction numbers with the exclusive-or operation.

### sobol_point_with

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table.

**Result:** One float (`f32` or `f64`) for each place of `out`, each from 0 up to, but not including, 1.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### sobol_points_with

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `count`: how many points to make, a whole number.
- `out`: the list that receives the points, one point after another. Its length must be `count` times the active dimension of the table.

**Result:** The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was.

**Method:** It makes each point from the stored numbers and cuts it to the float type.

## Lattice rules

### lattice_point

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** `n_points` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was.

**Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### korobov_generator

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Inputs:**
- `a`: the base number, a whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the vector. Its length is the dimension.

**Result:** The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`.

**It fails when:** `n_points` is 0. The list stays as it was.

**Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### shifted_lattice_point

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Inputs:**
- `n`: index of the point, any whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `shift`: the shifts, a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point.

**It fails when:** `n_points` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was.

**Method:** It takes the lattice point, adds the shift and drops the whole part.

## Scrambling and seeds

### mix64

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Inputs:**
- `x`: any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. The same input always gives the same result.

**It fails when:** It never fails.

**Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### dimension_seed

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Inputs:**
- `seed`: the main key, any whole number from 0 to 18446744073709551615.
- `j`: the place of the dimension, counted from 0. Any whole number that fits the type `usize`.

**Result:** A whole number from 0 to 18446744073709551615.

**It fails when:** It never fails.

**Method:** It mixes the main key with the mixed place number.

### scrambled_radical_inverse

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: a prime number from 2 to 7919. It must be one of the first 1000 primes.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 does not always give 0.

**It fails when:** `base` is not one of the first 1000 primes.

**Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### scrambled_halton_point

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It scrambles each number with its own key from `dimension_seed`.

### owen_scramble_u64

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Inputs:**
- `x`: a fixed-point number, any whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.

**It fails when:** It never fails.

**Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### owen_van_der_corput

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### owen_sobol_point

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

## Discrepancy

### l2_star_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### centered_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### wrap_around_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### mixture_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.
### batch_kernel

**In plain words:** Show the batch method in use. This release uses the scalar method.

### l2_star_discrepancy_squared_batch

**In plain words:** Compute l2 star discrepancy squared for each point set. Each result has the same bits or error as a single call.

Pass a slice of point-set slices, one dimension per set, and one output per set. Outputs hold `Result<T, Error>`. A `BatchError` reports unequal lengths before any output is written. Empty batches are valid.

### centered_discrepancy_squared_batch

**In plain words:** Compute centered discrepancy squared for each point set. Each result has the same bits or error as a single call.

Pass a slice of point-set slices, one dimension per set, and one output per set. Outputs hold `Result<T, Error>`. A `BatchError` reports unequal lengths before any output is written. Empty batches are valid.

### wrap_around_discrepancy_squared_batch

**In plain words:** Compute wrap around discrepancy squared for each point set. Each result has the same bits or error as a single call.

Pass a slice of point-set slices, one dimension per set, and one output per set. Outputs hold `Result<T, Error>`. A `BatchError` reports unequal lengths before any output is written. Empty batches are valid.

### mixture_discrepancy_squared_batch

**In plain words:** Compute mixture discrepancy squared for each point set. Each result has the same bits or error as a single call.

Pass a slice of point-set slices, one dimension per set, and one output per set. Outputs hold `Result<T, Error>`. A `BatchError` reports unequal lengths before any output is written. Empty batches are valid.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
