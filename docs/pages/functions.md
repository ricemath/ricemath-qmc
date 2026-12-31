# ricemath-qmc

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-qmc/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qmc/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qmc/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qmc/blob/main/vb/README.md)

## In plain words

Each real-number function has four input forms: `name` takes `f64`, `name_f32` takes `f32` and rounds once, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. A ratio result is exact when its fraction calculation fits; an integer that `f64` cannot hold exactly is an error. See `docs/number-forms.tsv` for the complete list. For example, `van_der_corput::<f64>(1)` gives `0.5`; `van_der_corput_f32(1)` gives `0.5_f32`; a measured input can use `centered_discrepancy_squared_u(&[0.5], 1, &mut [0.0; 1])`; and `l2_star_discrepancy_squared_ratio(&[(1, 2)], 1, &mut [0.0; 1])` returns the exact ratio `1/12`.

This library makes sample points that cover a space more evenly than random points do. These points are called [quasi-random](https://en.wikipedia.org/wiki/Low-discrepancy_sequence) points, and they give the same numbers on every computer.

![Two squares with 32 points each. Random points on the left leave gaps and make clumps. The first 32 Halton points on the right cover the square more evenly.](../images/random-vs-halton.svg)

**What you can do with it:**
- Make points to estimate an average or an [integral](https://en.wikipedia.org/wiki/Numerical_integration) with fewer samples than random points need: [halton_point](#halton_point), [sobol_point](#sobol_point), [hammersley_point](#hammersley_point).
- Pick the settings of a test: for example 1000 combinations of span, slope and load, with no big gaps: [sobol_points_with](#sobol_points_with), [halton_points](#halton_points).
- Place points on a repeating pattern, a <abbr title="a way to make points from a list of whole numbers, the generating vector; the points repeat after a fixed count">lattice rule</abbr>: [lattice_point](#lattice_point), [korobov_generator](#korobov_generator).
- Get many different but equally good sets, so that you can measure the error of an estimate: [scrambled_halton_point](#scrambled_halton_point), [owen_sobol_point](#owen_sobol_point).
- Score how even a set of points is, with a number called the <abbr title="a number that tells how uneven a set of points is; a smaller number means a more even set">discrepancy</abbr>: [l2_star_discrepancy_squared](#l2_star_discrepancy_squared), [mixture_discrepancy_squared](#mixture_discrepancy_squared).
- Get one number of a sequence as an exact fraction, with no rounding: [radical_inverse_exact](#radical_inverse_exact).
- Score many point sets in one call: [l2_star_discrepancy_squared_batch](#l2_star_discrepancy_squared_batch).

**Who uses it:**
- Engineers, who test a design with many settings at once.
- Financial analysts, who price an [option](https://en.wikipedia.org/wiki/Option_(finance)) or measure a risk with a [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method).
- Computer graphics programmers, who place sample points to draw an image.
- Scientists, who average a quantity over many input values in a simulation.
- Data analysts, who plan an [experiment](https://en.wikipedia.org/wiki/Design_of_experiments) with many factors.

**Main topics:**
- [Low-discrepancy sequences](https://en.wikipedia.org/wiki/Low-discrepancy_sequence): points that fill a space evenly. The next topics are the kinds that this library makes.
- [Quasi-Monte Carlo method](https://en.wikipedia.org/wiki/Quasi-Monte_Carlo_method): use of such points in place of random points to estimate an average.
- [Van der Corput sequence](https://en.wikipedia.org/wiki/Van_der_Corput_sequence): the simplest sequence. It writes the index in a base and mirrors the digits.
- [Halton sequence](https://en.wikipedia.org/wiki/Halton_sequence): the van der Corput idea in many dimensions, with a different prime base for each number.
- [Hammersley set](https://en.wikipedia.org/wiki/Hammersley_set): like Halton, for a set whose size you know in advance.
- [Sobol sequence](https://en.wikipedia.org/wiki/Sobol_sequence): points in base 2, made from a table of <abbr title="a table of whole numbers that tells a Sobol sequence which bits to combine for each index">direction numbers</abbr>.
- [Lattice](https://en.wikipedia.org/wiki/Lattice_(group)) rule: points that come from a list of whole numbers and repeat after a fixed count.
- Scrambling and [seeds](https://en.wikipedia.org/wiki/Random_seed): a change of the digits of the points by a key. The points stay even, and each key gives a new set. See [Quasi-Monte Carlo method](https://en.wikipedia.org/wiki/Quasi-Monte_Carlo_method) for the use of such random copies.
- [Discrepancy](https://en.wikipedia.org/wiki/Equidistributed_sequence#Discrepancy): a number that tells how uneven a set of points is.

**A small example.** Point 1 of the Halton sequence in 2 dimensions is `[0.5, 1/3]`. The first number is the mirror of the bits of 1 (binary `1` gives `0.1`, which is 0.5). The second is the mirror of the base 3 digits of 1 (`0.1` in base 3, which is 1/3). The code is:

```rust
use ricemath_qmc::halton_point;
let mut p = [0.0_f64; 2];
halton_point(1, &mut p).unwrap();
assert_eq!(p, [0.5, 1.0 / 3.0]);
```

The next result comes from the tests of the library. The index 6 is `110` in base 2. The mirror is `0.011`, which is 3/8. So `radical_inverse_exact(6, 2)` gives `(3, 8)`.

## Words to know

- **Point:** a list of numbers. Each number is at least 0 and below 1. A point is a place in the [unit cube](https://en.wikipedia.org/wiki/Hypercube).
- **Dimension:** the count of numbers in one point. A point with 3 numbers has dimension 3. This library allows at most 1000.
- **Index:** the position of a point in a sequence. The first point has index 0.
- **[Quasi-random](https://en.wikipedia.org/wiki/Low-discrepancy_sequence):** made by a fixed rule, not by chance, but spread out evenly. Other names are low-discrepancy and [quasi-Monte Carlo](https://en.wikipedia.org/wiki/Quasi-Monte_Carlo_method) (QMC).
- **[Base](https://en.wikipedia.org/wiki/Radix):** the number that you use to write digits. Base 10 gives the usual digits. Base 2 gives bits.
- **[Prime number](https://en.wikipedia.org/wiki/Prime_number):** a whole number above 1 that only 1 and itself divide. Examples are 2, 3, 5 and 7.
- **Radical inverse:** the number that you make when you write the index in a base and mirror the digits across the decimal point. Index 6 in base 2 is 110. The mirror is 0.011, which is 0.375. See the [van der Corput sequence](https://en.wikipedia.org/wiki/Van_der_Corput_sequence).
- **[Van der Corput sequence](https://en.wikipedia.org/wiki/Van_der_Corput_sequence):** the radical inverse in base 2, for index 0, 1, 2 and on.
- **[Halton sequence](https://en.wikipedia.org/wiki/Halton_sequence):** points that use the radical inverse with a different prime base for each number in the point.
- **[Hammersley set](https://en.wikipedia.org/wiki/Hammersley_set):** like a Halton sequence, but the first number is the index divided by the total count of points. You must know the count first.
- **[Sobol sequence](https://en.wikipedia.org/wiki/Sobol_sequence):** another kind of quasi-random points. It works in base 2 with a table of whole numbers. This library uses its own table.
- **Direction numbers:** the table of whole numbers that sets how a Sobol sequence mixes bits. They come from a [primitive polynomial](https://en.wikipedia.org/wiki/Primitive_polynomial_(field_theory)) for each dimension.
- **Lattice rule** (see [lattice](https://en.wikipedia.org/wiki/Lattice_(group))): a way to make points from a list of whole numbers. The points repeat after a fixed count.
- **Generating vector:** the list of whole numbers that sets a lattice rule. It has one number for each dimension.
- **Korobov vector:** a generating vector made from the powers of one whole number, each reduced with [modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
- **Shift modulo one:** you add a number and then drop the whole part. So 0.9 plus 0.3 gives 0.2.
- **Scrambling:** a change of the digits of the points by a key. The points stay even. Scrambling gives you many different but equally good sets.
- **[Seed](https://en.wikipedia.org/wiki/Random_seed):** the whole number that is the key of a scramble. The same seed always gives the same result.
- **Owen scrambling:** a strong kind of scrambling for base 2 points. Each bit changes in a way that depends on the bits before it.
- **[Hash function](https://en.wikipedia.org/wiki/Hash_function):** a rule that turns a whole number into an unrelated whole number. This library uses one to make its scrambling choices.
- **[Discrepancy](https://en.wikipedia.org/wiki/Equidistributed_sequence#Discrepancy):** a number that tells how uneven a set of points is. A smaller number means a more even set.
- **Squared discrepancy:** the discrepancy multiplied by itself. This library gives the squared value.
- **[Net](https://en.wikipedia.org/wiki/Sobol_sequence):** a point set that puts the same count of points into every box of a fixed family of small boxes. The Sobol points of this library keep this property, also after Owen scrambling.
- **[Fixed-point number](https://en.wikipedia.org/wiki/Fixed-point_arithmetic):** a whole number that stands for a fraction. The whole number `x` stands for `x` divided by 2 to the power 64.
- **[Float](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a number with a decimal point in the computer. The types are `f32` ([single precision](https://en.wikipedia.org/wiki/Single-precision_floating-point_format), about 7 digits) and `f64` ([double precision](https://en.wikipedia.org/wiki/Double-precision_floating-point_format), about 15 digits).
- **<abbr title="Cut off the digits that do not fit, with no rounding up.">Truncate</abbr>:** cut off the digits that do not fit. This library cuts and does not round. So a result never reaches 1.
- **[Exact fraction](https://en.wikipedia.org/wiki/Rational_number):** a fraction with a whole numerator and a whole denominator, with no rounding.
- **[Exclusive or](https://en.wikipedia.org/wiki/Exclusive_or) (XOR):** a bit operation. The result bit is 1 when exactly one of the two input bits is 1. Sobol points combine direction numbers with it.
- **<abbr title="A flat list that holds the points one after another: all numbers of point 0, then all numbers of point 1, and so on.">Row by row</abbr>:** the layout of a list of many points. Each point is a row of `dim` numbers.
- **[Batch](https://en.wikipedia.org/wiki/Batch_processing):** many jobs in one call. The batch functions score many point sets at once.

## How the parts fit together

![A map of the function groups. Radical inverses feed Halton and Hammersley points. Halton and Sobol points can be scrambled. Lattice points, scrambled points and plain points can all be scored with a discrepancy function.](../images/function-map.svg)

- **Start with a point maker.** Pick one: [halton_point](#halton_point) (an open-ended sequence), [hammersley_point](#hammersley_point) (a set with a fixed size), [sobol_point](#sobol_point) (base 2, up to 1000 dimensions) or [lattice_point](#lattice_point) (a repeating set with a fixed size).
- **Radical inverses are the base.** [radical_inverse](#radical_inverse) and [van_der_corput](#van_der_corput) make one number. [halton_point](#halton_point) takes one radical inverse for each dimension, with the bases from [nth_prime](#nth_prime). [unit_from_u64](#unit_from_u64) turns fixed-point bits into a float.
- **Blocks and tables save time.** Use [halton_points](#halton_points) for a block of Halton points. Make a table once with [SobolTable::new](#soboltablenew). Then call [sobol_point_with](#sobol_point_with), [sobol_point_u64_with](#sobol_point_u64_with) or [sobol_points_with](#sobol_points_with).
- **Lattice rules need a generating vector.** Make one with [korobov_generator](#korobov_generator) or bring your own. Then call [lattice_point](#lattice_point). Add a shift with [shifted_lattice_point](#shifted_lattice_point).
- **Scramble to get many equal sets.** Choose a seed. [dimension_seed](#dimension_seed) (built on [mix64](#mix64)) gives each dimension its own key. Use [scrambled_halton_point](#scrambled_halton_point) for Halton, [owen_sobol_point](#owen_sobol_point) for Sobol and [owen_van_der_corput](#owen_van_der_corput) for one dimension. [owen_scramble_u64](#owen_scramble_u64) is the base 2 step for fixed-point numbers.
- **Score the result.** Put the points in one list, row by row. Call a discrepancy function: [l2_star_discrepancy_squared](#l2_star_discrepancy_squared), [centered_discrepancy_squared](#centered_discrepancy_squared), [wrap_around_discrepancy_squared](#wrap_around_discrepancy_squared) or [mixture_discrepancy_squared](#mixture_discrepancy_squared). Use the `_batch` form for many sets. [batch_kernel](#batch_kernel) names the code path in use.
- **Use instead of:** [halton_point](#halton_point) instead of [hammersley_point](#hammersley_point) when you do not know the count of points; [leaped_halton_point](#leaped_halton_point) to skip points in a fixed step; [wrap_around_discrepancy_squared](#wrap_around_discrepancy_squared) for sets that repeat, such as lattice rules.

**COBOL:** the functions `cbc_generator`, `digital_shift_sobol_point`, `embedded_lattice_point`, `interlaced_sobol_point`, `lattice_criterion`, `lms_sobol_point`, `permuted_halton_point`, `permuted_radical_inverse`, `star_discrepancy_1d`, `star_discrepancy_2d`, `symmetric_discrepancy_squared`, `unanchored_discrepancy_squared`, `weighted_centered_discrepancy_squared` and `weighted_l2_star_discrepancy_squared` (with their `_u64` and `_f32` forms) are on the [COBOL page](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md), with units, errors, one example with its real output, and tests that replay the reference files.

## Radical inverses and conversions

![The first eight points of the base 2 sequence on a line from 0 to 1. Index 0 to 7, with the bits mirrored, land at 0, 1/2, 1/4, 3/4, 1/8, 5/8, 3/8 and 7/8.](../images/radical-inverse-line.svg)

### radical_inverse

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1).
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 gives 0.

**It fails when:** `base` is below 2.

**Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

**Sources:** method in [docs/methods/radical.md](../methods/radical.md#radical_inverse); works named: halton1960.

**More detail:** Write the index in the chosen base, then mirror its digits across the point. This gives a number from 0 up to, but not including, 1. For example, 6 is 110 in base 2, and the mirror 0.011 is 3/8. The code builds the exact fraction first and truncates it once, so `f32` results never exceed the exact value. The idea comes from the [van der Corput sequence](https://en.wikipedia.org/wiki/Van_der_Corput_sequence), which uses base 2.

**How it fits:** Use [van_der_corput](#van_der_corput) when the base is 2. Use [radical_inverse_exact](#radical_inverse_exact) to keep the exact fraction. [halton_point](#halton_point) calls this idea once per dimension, each time with a different prime base.

### radical_inverse_exact

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.

**It fails when:** `base` is below 2.

**Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

**Sources:** method in [docs/methods/radical.md](../methods/radical.md#radical_inverse_exact); works named: halton1960.

**More detail:** This is the same mirrored-digit number as [radical_inverse](#radical_inverse), but as a pair of integers (numerator, denominator). For index 6 in base 2 the pair is `(3, 8)`. The denominator is a power of the base, so both numbers fit in 128 bits for every index and every base. No rounding happens. You can use the pair to check a float result, or to do exact [rational](https://en.wikipedia.org/wiki/Rational_number) arithmetic.

**How it fits:** Call [radical_inverse](#radical_inverse) when a float is enough. [van_der_corput](#van_der_corput) is the float form for base 2.

### van_der_corput

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

**Sources:** method in [docs/methods/radical.md](../methods/radical.md#van_der_corput); works named: none.

**More detail:** This is the simplest quasi-random sequence. It takes the bits of the index and mirrors them across the point. The first values are 0, 1/2, 1/4, 3/4, 1/8 and so on. Each new value falls into one of the largest gaps. The code computes `reverse_bits(n) / 2^64` and truncates. For the largest index the result is 1 minus 2 to the power -24 in `f32`, or 1 minus 2 to the power -53 in `f64`. It never reaches 1.

**How it fits:** Use [radical_inverse](#radical_inverse) for other bases. [owen_van_der_corput](#owen_van_der_corput) is the scrambled form. [halton_point](#halton_point) uses base 2 for its first number.

### unit_from_u64

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Inputs:**
- `x`: a fixed-point number, a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.

**It fails when:** It never fails.

**Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

**Sources:** method in [docs/methods/radical.md](../methods/radical.md#unit_from_u64); works named: none.

## Halton and Hammersley points

**More detail:** A [fixed-point](https://en.wikipedia.org/wiki/Fixed-point_arithmetic) number `x` stands for the fraction `x / 2^64`. This function turns that whole number into a float. It cuts off the extra bits and does not round to nearest, so even the largest `x` gives a result below 1. Every base 2 point of this library, such as a Sobol point, goes through this step.

**How it fits:** Call it on the output of [sobol_point_u64](#sobol_point_u64) or [owen_scramble_u64](#owen_scramble_u64). Use [van_der_corput](#van_der_corput) when you start from an index and not from fixed-point bits.

### nth_prime

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Inputs:**
- `j`: place in the list, counted from 0, a whole number from 0 to 999.

**Result:** A prime number. Place 0 gives 2 and place 999 gives 7919.

**It fails when:** `j` is 1000 or more.

**Method:** It reads the number from a fixed table of the first 1000 primes.

**Sources:** method in [docs/methods/halton.md](../methods/halton.md#nth_prime); works named: none.

**More detail:** A [prime number](https://en.wikipedia.org/wiki/Prime_number) has no divisors except 1 and itself. The Halton sequence needs one prime base for each dimension, and this function gives them in order: 2, 3, 5, 7 and so on. It reads a fixed table of the first 1000 primes. So the largest dimension of this library is 1000, and the largest base is 7919.

**How it fits:** [halton_point](#halton_point) uses `nth_prime(j)` as the base of number `j`. [scrambled_radical_inverse](#scrambled_radical_inverse) accepts only these primes as its base.

### halton_point

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It takes the radical inverse of the index in the prime base of each place.

**Sources:** method in [docs/methods/halton.md](../methods/halton.md#halton_point); works named: halton1960.

**More detail:** The [Halton sequence](https://en.wikipedia.org/wiki/Halton_sequence) extends the van der Corput idea to many dimensions. Number `j` of point `n` is the radical inverse of `n` in the `j`-th prime base. The different bases keep the numbers from lining up with each other. Point 0 is the origin. For example, point 1 in two dimensions is `[0.5, 1/3]`. The points do not depend on how many you use, so you can always add more.

**How it fits:** Use [halton_points](#halton_points) for a block of points. Use [scrambled_halton_point](#scrambled_halton_point) for random-like copies. Use [hammersley_point](#hammersley_point) when you know the count in advance. [nth_prime](#nth_prime) tells you the base of each number.

### halton_points

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Inputs:**
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `dim`: the count of numbers in one point, from 1 to 1000.
- `out`: the list that receives the points, one point after another. Its length must be a multiple of `dim`. It can be empty.

**Result:** The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was.

**Method:** It calls the single-point rule for each row.

**Sources:** same method as `halton_point`.

**More detail:** This writes many points into one flat list, row by row. Row `r` is the Halton point of index `start + r`, so the result is the same as calling [halton_point](#halton_point) in a loop. An empty list is valid and does nothing. The function checks `dim`, then the length of `out`, then the last index, and it changes nothing if a check fails. For the idea, see the [Halton sequence](https://en.wikipedia.org/wiki/Halton_sequence).

**How it fits:** Use [halton_point](#halton_point) for a single point. The result is a good input for the [discrepancy](#l2_star_discrepancy_squared) functions, which expect points one after another.

### hammersley_point

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Inputs:**
- `i`: index of the point, a whole number below `n_points`.
- `n_points`: the total count of points in the set, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`. The list stays as it was.

**Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

**Sources:** method in [docs/methods/batch.md](../methods/batch.md#hammersley_point); works named: hammersley1960.

**More detail:** The [Hammersley set](https://en.wikipedia.org/wiki/Hammersley_set) is like a Halton sequence, with one change. The first number of point `i` is `i / n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. The set has a fixed size, so you must choose the count `n_points` first. If you change the count, every first number changes. In one dimension, the result is only `i / n_points`. For example, point 1 of 4 in two dimensions is `[0.25, 0.5]`.

**How it fits:** Use [halton_point](#halton_point) when you do not know the count in advance. Use [halton_points](#halton_points) for a block of Halton points.

### leaped_halton_point

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Inputs:**
- `n`: index of the point, a whole number. The product of `n` and `leap` must not pass 18446744073709551615.
- `leap`: the step, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was.

**Method:** It multiplies the index by the step and takes the Halton point at that index.

**Sources:** method in [docs/methods/permuted.md](../methods/permuted.md#leaped_halton_point); works named: kocis1997.

## Sobol points

**More detail:** A leaped Halton sequence keeps only every `leap`-th point of the Halton sequence and skips the points in between. This function gives the Halton point of index `n * leap`. With `leap` equal to 1 it gives the plain Halton point. The product `n * leap` must fit in 64 bits, or the function fails.

**How it fits:** This is [halton_point](#halton_point) at a larger step. Use [scrambled_halton_point](#scrambled_halton_point) when you want scrambling and not skipping.

### sobol_point_u64

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It combines the direction numbers of the set bits of the index, in natural order, with the exclusive-or operation.

**Sources:** method in [docs/methods/sobol.md](../methods/sobol.md#sobol_point_u64); works named: bratley1988, sobol1967. Gap: formula and recurrence are published in works that nobody read; no full derivation written.

**More detail:** A [Sobol sequence](https://en.wikipedia.org/wiki/Sobol_sequence) works in base 2. Coordinate 0 is the van der Corput sequence. Each later coordinate uses its own table of direction numbers, built from a primitive polynomial. The index bits pick direction numbers, and the code combines them with the [exclusive-or](https://en.wikipedia.org/wiki/Exclusive_or) operation. This version keeps all 64 bits as a fixed-point whole number. Index 1 in coordinate 0 gives `1 << 63`, which stands for 0.5.

**How it fits:** Use [sobol_point](#sobol_point) to get floats. Use [sobol_point_u64_with](#sobol_point_u64_with) to reuse a table of direction numbers. [unit_from_u64](#unit_from_u64) converts each number to a float.

### sobol_point

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It makes the fixed-point point and cuts it to the float type.

**Sources:** same method as `sobol_point_u64`. Gap: same as sobol_point_u64, which is a gap.

**More detail:** This gives the point of index `n` of the [Sobol sequence](https://en.wikipedia.org/wiki/Sobol_sequence) as floats. The first `2^m` points of the first `s` coordinates form a `(t, m, s)`-net in base 2. In plain words, the points share out evenly among many small boxes. The number `t` says how good the share is, and a smaller `t` is better. The direction numbers belong to this library, so the points are not the same as those of other libraries, except in coordinate 0. They are not tuned for high dimensions.

**How it fits:** Use [sobol_point_with](#sobol_point_with) or [sobol_points_with](#sobol_points_with) to save time with a table. Use [owen_sobol_point](#owen_sobol_point) to scramble. Use [sobol_point_u64](#sobol_point_u64) for the exact bits.

### SobolTable::new

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Inputs:**
- `dim`: the count of active dimensions, a whole number from 1 to 1000. It must not be above the capacity `D` that you pick when you write the code.

**Result:** A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.

**It fails when:** `dim` is 0, or above 1000, or above the capacity `D`.

**Method:** It computes the direction numbers once and stores them in an array.

**Sources:** method in [docs/methods/sobol.md](../methods/sobol.md#sobol_table_new); works named: none.

**More detail:** The direction numbers of a Sobol point take time to compute. This function computes them once and keeps them in a table that you own. The table has room for `D` coordinates and uses `dim` of them. It uses a fixed-size array, so it needs no heap memory. It stores running exclusive-or values of the direction numbers, which allows one exclusive-or per coordinate for each step to the next index. The result is the same as the functions without a table.

**How it fits:** Make the table once. Then call [sobol_point_with](#sobol_point_with), [sobol_point_u64_with](#sobol_point_u64_with) or [sobol_points_with](#sobol_points_with) many times.

### sobol_point_u64_with

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point.

**Result:** One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** It combines the stored direction numbers with the exclusive-or operation.

**Sources:** method in [docs/methods/sobol.md](../methods/sobol.md#sobol_point_u64_with); works named: none.

**More detail:** This does the same work as [sobol_point_u64](#sobol_point_u64), but it reads the direction numbers from a table that you made before. That saves the set-up work at each call. The list `out` may be shorter than the table, and then it holds the first numbers of the point. The values are fixed-point numbers: `x` stands for `x / 2^64`.

**How it fits:** Make the table with [SobolTable::new](#soboltablenew). Use [sobol_point_with](#sobol_point_with) for floats.

### sobol_point_with

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Inputs:**
- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table.

**Result:** One float (`f32` or `f64`) for each place of `out`, each from 0 up to, but not including, 1.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

**Sources:** same method as `sobol_point_u64_with`.

**More detail:** This gives a Sobol point as floats from a table that you made before. It builds the fixed-point point and truncates each number, so every number is below 1. It gives the same numbers as [sobol_point](#sobol_point), but faster when you call it many times. The list `out` may be shorter than the table.

**How it fits:** Make the table with [SobolTable::new](#soboltablenew). Use [sobol_points_with](#sobol_points_with) for a block of points. Use [sobol_point_u64_with](#sobol_point_u64_with) for fixed-point numbers.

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

**Sources:** method in [docs/methods/sobol.md](../methods/sobol.md#sobol_points_with); works named: none.

## Lattice rules

![A square with 8 lattice points. Point n is at n/8 across and 3n mod 8 over 8 up. The points form a regular slanted pattern.](../images/lattice-rule.svg)

**More detail:** This fills a block of consecutive Sobol points, row by row, with the full active dimension of the table. Row `r` is the point of index `start + r`. One call replaces a loop of [sobol_point_with](#sobol_point_with) calls. The length of `out` must be exactly `count` times the active dimension. A failed check leaves the list as it was.

**How it fits:** Make the table with [SobolTable::new](#soboltablenew). Use [sobol_point_with](#sobol_point_with) for one point. The block is a good input for the [discrepancy](#l2_star_discrepancy_squared) functions.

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

**Sources:** method in [docs/methods/lattice.md](../methods/lattice.md#lattice_point); works named: hlawka1962, sloan1994.

**More detail:** A rank-1 lattice rule makes the points of a [lattice](https://en.wikipedia.org/wiki/Lattice_(group)), wrapped into the unit cube, from one list of whole numbers, the generating vector `g`. With `N` points, coordinate `j` of point `n` is `(n * g[j] mod N) / N`. For example, with `N = 4` and `g = [1, 3]`, point 1 is `[0.25, 0.75]`. The points repeat after `N` points, so a lattice rule is a fixed set, not an open-ended sequence. The product is formed in 128 bits, so it cannot overflow. A bad generating vector gives poor points, for example when an entry is 0.

**How it fits:** Make `generator` with [korobov_generator](#korobov_generator) or bring your own. Add a random shift with [shifted_lattice_point](#shifted_lattice_point). Measure the result with [wrap_around_discrepancy_squared](#wrap_around_discrepancy_squared).

### korobov_generator

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Inputs:**
- `a`: the base number, a whole number from 0 to 18446744073709551615.
- `n_points`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the vector. Its length is the dimension.

**Result:** The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`.

**It fails when:** `n_points` is 0. The list stays as it was.

**Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

**Sources:** method in [docs/methods/lattice.md](../methods/lattice.md#korobov_generator); works named: hlawka1962.

**More detail:** A Korobov vector is the generating vector `(1, a, a^2, ...)` with each entry reduced [modulo](https://en.wikipedia.org/wiki/Modular_arithmetic) `n_points`. You pick only one number `a` instead of one number for each dimension. Each entry is the previous entry times `a`, with the product formed in 128 bits. A good `a` depends on `n_points` and on the dimension. This function does not search for it. For example, `a = 76` and `n_points = 1021` give `[1, 76, 671]`.

**How it fits:** Pass the result to [lattice_point](#lattice_point) or [shifted_lattice_point](#shifted_lattice_point).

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

**Sources:** method in [docs/methods/lattice.md](../methods/lattice.md#shifted_lattice_point); works named: cranley1976.

## Scrambling and seeds

**More detail:** This is a lattice rule point plus a shift in each coordinate. After the sum, the whole part is dropped, so the result wraps around inside the unit cube. The wrap is called a shift modulo one. If you draw the shift at random, the set stays an even lattice, but each draw gives a different set. The code uses exact integer arithmetic. It reads each shift to 64 bits, so shift bits below `2^-64` are dropped.

**How it fits:** Start from [lattice_point](#lattice_point) and a vector from [korobov_generator](#korobov_generator). Measure each shifted copy with [wrap_around_discrepancy_squared](#wrap_around_discrepancy_squared).

### mix64

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Inputs:**
- `x`: any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. The same input always gives the same result.

**It fails when:** It never fails.

**Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

**Sources:** method in [docs/methods/hash.md](../methods/hash.md#mix64); works named: steele2014. Gap: constants not traced to a source that was read; Steele, Lea and Flood (2014) not read.

**More detail:** This is a [hash function](https://en.wikipedia.org/wiki/Hash_function) for 64-bit whole numbers. It is the output step of SplitMix64. Close inputs, such as 1, 2 and 3, give unrelated outputs. It is a bijection: no two inputs give the same output. It keeps no state, so the same input always gives the same output. This makes scrambled points repeat exactly on every computer. It is not made for secrets.

**How it fits:** [dimension_seed](#dimension_seed) uses it. [owen_scramble_u64](#owen_scramble_u64) uses it to choose which bits to flip.

### dimension_seed

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Inputs:**
- `seed`: the main key, any whole number from 0 to 18446744073709551615.
- `j`: the place of the dimension, counted from 0. Any whole number that fits the type `usize`.

**Result:** A whole number from 0 to 18446744073709551615.

**It fails when:** It never fails.

**Method:** It mixes the main key with the mixed place number.

**Sources:** method in [docs/methods/hash.md](../methods/hash.md#dimension_seed); works named: none.

**More detail:** One scramble seed is not enough, because every dimension needs its own random choices. If all dimensions used the same seed, their numbers would be linked. This function makes a separate key for each dimension `j`. The formula is `mix64(seed ^ mix64(j + 1))`. Two dimensions of one point, or one dimension under two seeds, get unrelated keys. The function accepts every seed and every `j`.

**How it fits:** Built on [mix64](#mix64). [scrambled_halton_point](#scrambled_halton_point) and [owen_sobol_point](#owen_sobol_point) call it for you.

### scrambled_radical_inverse

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: a prime number from 2 to 7919. It must be one of the first 1000 primes.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 does not always give 0.

**It fails when:** `base` is not one of the first 1000 primes.

**Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

**Sources:** method in [docs/methods/permuted.md](../methods/permuted.md#scrambled_radical_inverse); works named: none.

**More detail:** This is a [radical inverse](#radical_inverse) with a random permutation of each digit. Each digit `d` becomes `(a * d + c) mod base`. The numbers `a` and `c` come from a hash of the seed and the digit position. A zero digit is not left at 0, so index 0 does not always give 0. The scramble keeps the points even, but different seeds give different sets. You can use the spread of the results to measure the error of an estimate.

**How it fits:** [scrambled_halton_point](#scrambled_halton_point) calls this once per dimension. Use [radical_inverse](#radical_inverse) when you do not want a scramble. [owen_van_der_corput](#owen_van_der_corput) is the base 2 form with nested scrambling.

### scrambled_halton_point

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It scrambles each number with its own key from `dimension_seed`.

**Sources:** method in [docs/methods/permuted.md](../methods/permuted.md#scrambled_halton_point); works named: none.

**More detail:** This is a [Halton point](#halton_point) whose digits are scrambled. Number `j` is the scrambled radical inverse of `n` in the `j`-th prime base, with the key `dimension_seed(seed, j)`. Use one seed for all points of one set. A new seed gives a new, equally good set. You can then run your calculation with several seeds and look at how much the answers differ. Point 0 need not be the origin.

**How it fits:** Use [halton_point](#halton_point) for no scramble and [leaped_halton_point](#leaped_halton_point) to skip points. The keys come from [dimension_seed](#dimension_seed).

### owen_scramble_u64

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Inputs:**
- `x`: a fixed-point number, any whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.

**It fails when:** It never fails.

**Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

**Sources:** method in [docs/methods/owen.md](../methods/owen.md#owen_scramble_u64); works named: owen1995.

**More detail:** Owen scrambling flips bits of a number in base 2. Whether bit `j` flips depends on the bits above it, so each node of the binary tree of leading bits gets its own random flip. The code gets each flip from `mix64` of the seed and the leading bits. The result is a bijection: two different inputs give two different outputs. This kind of scrambling keeps the net structure of a Sobol set. This library uses its own hash rule, which is not that of any other library.

**How it fits:** Use [unit_from_u64](#unit_from_u64) to turn the result into a float. [owen_van_der_corput](#owen_van_der_corput) and [owen_sobol_point](#owen_sobol_point) call it. The key comes from [dimension_seed](#dimension_seed) or your own choice.

### owen_van_der_corput

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Inputs:**
- `n`: index, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

**Sources:** method in [docs/methods/owen.md](../methods/owen.md#owen_van_der_corput); works named: owen1995.

**More detail:** This takes the van der Corput point of index `n`, scrambles its 64 bits with Owen scrambling, and truncates to a float. Each seed gives a different set. Use one seed for the whole sequence.

**How it fits:** It is [van_der_corput](#van_der_corput) plus [owen_scramble_u64](#owen_scramble_u64). For many dimensions, use [owen_sobol_point](#owen_sobol_point).

### owen_sobol_point

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Inputs:**
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

**Sources:** method in [docs/methods/owen_sobol.md](../methods/owen_sobol.md#owen_sobol_point); works named: owen1995. Gap: uses the Sobol point sobol_point_u64, which is a gap.

## Discrepancy

**More detail:** This is a [Sobol point](#sobol_point) with Owen scrambling on each coordinate. Coordinate `j` uses the key `dimension_seed(seed, j)`. The scramble keeps the net property of the unscrambled points. So each seed gives a new set that is still even. You can use several seeds to estimate the error of an average. The function uses a stack array of 8000 bytes and no heap memory.

**How it fits:** Use [sobol_point](#sobol_point) for no scramble. It combines [dimension_seed](#dimension_seed) and [owen_scramble_u64](#owen_scramble_u64). For one dimension use [owen_van_der_corput](#owen_van_der_corput).

### l2_star_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

**Sources:** method in [docs/methods/discrepancy.md](../methods/discrepancy.md#l2_star_discrepancy_squared); works named: none. Gap: formula is published in a work that nobody read; no full derivation written.

**More detail:** Discrepancy measures how far a point set is from a perfectly even one. The star version compares the share of points in each box that starts at the origin with the volume of the box. The L2 version averages the squared difference over all such boxes. The code gives the square of that value, with a closed formula over all points and all ordered pairs of points. For one point at 0.5 in one dimension the square is 1/12. The work grows as `n * n * dim` for `n` points.

**How it fits:** Compare it with [centered_discrepancy_squared](#centered_discrepancy_squared), [wrap_around_discrepancy_squared](#wrap_around_discrepancy_squared) and [mixture_discrepancy_squared](#mixture_discrepancy_squared). The input can come from [halton_points](#halton_points) or [sobol_points_with](#sobol_points_with). [l2_star_discrepancy_squared_batch](#l2_star_discrepancy_squared_batch) runs many sets at once.

### centered_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

**Sources:** method in [docs/methods/discrepancy.md](../methods/discrepancy.md#centered_discrepancy_squared); works named: hickernell1998. Gap: formula is published in a work that nobody read; no full derivation written.

**More detail:** The centered version looks at boxes that a point spans with the nearest corner of the unit cube. So the corners count no more than the middle. The code gives the square of the centered L2 discrepancy, from a closed formula over all points and ordered pairs. The work grows as `n * n * dim`. A smaller value means a more even set.

**How it fits:** Compare it with [l2_star_discrepancy_squared](#l2_star_discrepancy_squared). [mixture_discrepancy_squared](#mixture_discrepancy_squared) mixes it with the wrap-around view. [centered_discrepancy_squared_batch](#centered_discrepancy_squared_batch) runs many sets at once.

### wrap_around_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

**Sources:** method in [docs/methods/discrepancy_periodic.md](../methods/discrepancy_periodic.md#wrap_around_discrepancy_squared); works named: hickernell1998. Gap: formula is published in a work that nobody read; no full derivation written.

**More detail:** This view treats the unit cube as a [torus](https://en.wikipedia.org/wiki/Torus): the left edge joins the right edge, and the bottom joins the top. The distance between two coordinates is then a distance that can wrap around. This fits point sets that repeat, such as lattice rules. The code gives the square of the wrap-around discrepancy, the same value as `WD` of `scipy.stats.qmc.discrepancy`. For one point at 0.5 in one dimension the square is 1/6.

**How it fits:** Use it on [lattice_point](#lattice_point) sets. Compare it with [centered_discrepancy_squared](#centered_discrepancy_squared). [wrap_around_discrepancy_squared_batch](#wrap_around_discrepancy_squared_batch) runs many sets at once.

### mixture_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Inputs:**
- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

**Sources:** method in [docs/methods/discrepancy_periodic.md](../methods/discrepancy_periodic.md#mixture_discrepancy_squared); works named: zhou2013. Gap: formula is published in a work that nobody read; no full derivation written.

**More detail:** This mixes the centered view with the wrap-around view into one number. It gives the square of the mixture discrepancy, the same value as `MD` of `scipy.stats.qmc.discrepancy`. For one point at 0.5 in one dimension the value is 1/8. The work grows as `n * n * dim`.

**How it fits:** Use it when you want one number that is fair to both views. Compare it with [centered_discrepancy_squared](#centered_discrepancy_squared) and [wrap_around_discrepancy_squared](#wrap_around_discrepancy_squared). [mixture_discrepancy_squared_batch](#mixture_discrepancy_squared_batch) runs many sets at once.

### batch_kernel

**In plain words:** Show the batch method in use. This release uses the scalar method.

**Inputs:** None.

**Result:** A text: `"avx2"`, `"neon"` or `"scalar"`. It is `"avx2"` or `"neon"` only when the optional `simd` feature is on and the computer supports it.

**It fails when:** It never fails.

**Method:** It asks the optional SIMD code if it is available. If not, it answers `"scalar"`.

**Sources:** method in [docs/methods/batch.md](../methods/batch.md#batch_kernel); works named: none.

**More detail:** The batch functions can use a fast [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) path when the optional `simd` feature is on and the computer supports it. This function names the path in use: `"avx2"`, `"neon"` or `"scalar"`. The batch results do not change with the path. Set `RICEMATH_QMC_FORCE_SCALAR` before the build to force the scalar path for tests.

**How it fits:** It reports on the path that the [batch discrepancy functions](#l2_star_discrepancy_squared_batch) use.

### l2_star_discrepancy_squared_batch

**In plain words:** Compute l2 star discrepancy squared for each point set. Each result has the same bits or error as a single call.

Pass a slice of point-set slices, one dimension per set, and one output per set. Outputs hold `Result<T, Error>`. A `BatchError` reports unequal lengths before any output is written. Empty batches are valid.

**Inputs:**
- `points`: a list of point sets. Each set is a list of floats, one point after another, each number from 0 to 1.
- `dims`: the dimension of each set. It has one whole number for each set.
- `out`: one slot for each set. Slot `i` receives the result or the error of set `i`.

**Result:** Slot `i` of `out` holds the same value, bit for bit, as one call of `l2_star_discrepancy_squared` on set `i`. The call itself returns success when the lengths are right. Both `f32` and `f64` work.

**It fails when:** `dims` or `out` has a different length from `points`. The call finds this before it writes anything. A fault in one set goes to the slot of that set, and the other sets still run.

**Method:** It runs `l2_star_discrepancy_squared` on each set, with the same work and the same order of arithmetic. It needs no extra memory.

**Sources:** same method as `l2_star_discrepancy_squared`. Gap: same as l2_star_discrepancy_squared, which is a gap.

**More detail:** This scores many point sets in one call. Set `i` has dimension `dims[i]`, and it gives the same bits or the same error as one call of [l2_star_discrepancy_squared](#l2_star_discrepancy_squared). An error in one set does not stop the others. The only error of the call itself is a wrong length of `dims` or `out`, found before anything is written. An empty batch is valid.

**How it fits:** Each set is scored as [l2_star_discrepancy_squared](#l2_star_discrepancy_squared) would score it. [batch_kernel](#batch_kernel) names the code path in use.

### centered_discrepancy_squared_batch

**In plain words:** Compute centered discrepancy squared for each point set. Each result has the same bits or error as a single call.

Pass a slice of point-set slices, one dimension per set, and one output per set. Outputs hold `Result<T, Error>`. A `BatchError` reports unequal lengths before any output is written. Empty batches are valid.

**Inputs:**
- `points`: a list of point sets. Each set is a list of floats, one point after another, each number from 0 to 1.
- `dims`: the dimension of each set. It has one whole number for each set.
- `out`: one slot for each set. Slot `i` receives the result or the error of set `i`.

**Result:** Slot `i` of `out` holds the same value, bit for bit, as one call of `centered_discrepancy_squared` on set `i`. The call itself returns success when the lengths are right. Both `f32` and `f64` work.

**It fails when:** `dims` or `out` has a different length from `points`. The call finds this before it writes anything. A fault in one set goes to the slot of that set, and the other sets still run.

**Method:** It runs `centered_discrepancy_squared` on each set, with the same work and the same order of arithmetic. It needs no extra memory.

**Sources:** same method as `centered_discrepancy_squared`. Gap: same as centered_discrepancy_squared, which is a gap.

**More detail:** This scores many point sets in one call. Set `i` has dimension `dims[i]`, and it gives the same bits or the same error as one call of [centered_discrepancy_squared](#centered_discrepancy_squared). An error in one set does not stop the others. The only error of the call itself is a wrong length of `dims` or `out`, found before anything is written. An empty batch is valid.

**How it fits:** Each set is scored as [centered_discrepancy_squared](#centered_discrepancy_squared) would score it. [batch_kernel](#batch_kernel) names the code path in use.

### wrap_around_discrepancy_squared_batch

**In plain words:** Compute wrap around discrepancy squared for each point set. Each result has the same bits or error as a single call.

Pass a slice of point-set slices, one dimension per set, and one output per set. Outputs hold `Result<T, Error>`. A `BatchError` reports unequal lengths before any output is written. Empty batches are valid.

**Inputs:**
- `points`: a list of point sets. Each set is a list of floats, one point after another, each number from 0 to 1.
- `dims`: the dimension of each set. It has one whole number for each set.
- `out`: one slot for each set. Slot `i` receives the result or the error of set `i`.

**Result:** Slot `i` of `out` holds the same value, bit for bit, as one call of `wrap_around_discrepancy_squared` on set `i`. The call itself returns success when the lengths are right. Both `f32` and `f64` work.

**It fails when:** `dims` or `out` has a different length from `points`. The call finds this before it writes anything. A fault in one set goes to the slot of that set, and the other sets still run.

**Method:** It runs `wrap_around_discrepancy_squared` on each set, with the same work and the same order of arithmetic. It needs no extra memory.

**Sources:** same method as `wrap_around_discrepancy_squared`. Gap: same as wrap_around_discrepancy_squared, which is a gap.

**More detail:** This scores many point sets in one call. Set `i` has dimension `dims[i]`, and it gives the same bits or the same error as one call of [wrap_around_discrepancy_squared](#wrap_around_discrepancy_squared). An error in one set does not stop the others. The only error of the call itself is a wrong length of `dims` or `out`, found before anything is written. An empty batch is valid.

**How it fits:** Each set is scored as [wrap_around_discrepancy_squared](#wrap_around_discrepancy_squared) would score it. [batch_kernel](#batch_kernel) names the code path in use.

### mixture_discrepancy_squared_batch

**In plain words:** Compute mixture discrepancy squared for each point set. Each result has the same bits or error as a single call.

Pass a slice of point-set slices, one dimension per set, and one output per set. Outputs hold `Result<T, Error>`. A `BatchError` reports unequal lengths before any output is written. Empty batches are valid.

**Inputs:**
- `points`: a list of point sets. Each set is a list of floats, one point after another, each number from 0 to 1.
- `dims`: the dimension of each set. It has one whole number for each set.
- `out`: one slot for each set. Slot `i` receives the result or the error of set `i`.

**Result:** Slot `i` of `out` holds the same value, bit for bit, as one call of `mixture_discrepancy_squared` on set `i`. The call itself returns success when the lengths are right. Both `f32` and `f64` work.

**It fails when:** `dims` or `out` has a different length from `points`. The call finds this before it writes anything. A fault in one set goes to the slot of that set, and the other sets still run.

**Method:** It runs `mixture_discrepancy_squared` on each set, with the same work and the same order of arithmetic. It needs no extra memory.

**Sources:** same method as `mixture_discrepancy_squared`. Gap: same as mixture_discrepancy_squared, which is a gap.

**More detail:** This scores many point sets in one call. Set `i` has dimension `dims[i]`, and it gives the same bits or the same error as one call of [mixture_discrepancy_squared](#mixture_discrepancy_squared). An error in one set does not stop the others. The only error of the call itself is a wrong length of `dims` or `out`, found before anything is written. An empty batch is valid.

**How it fits:** Each set is scored as [mixture_discrepancy_squared](#mixture_discrepancy_squared) would score it. [batch_kernel](#batch_kernel) names the code path in use.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
