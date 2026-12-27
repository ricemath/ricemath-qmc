# Math::RiceMath::Qmc, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly than random points. These points are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. For example, a builder wants to test a roof design. The builder picks 1000 combinations of span, slope and load. The points cover the range of combinations without big gaps. A person who writes software uses the library, for example an engineer, a scientist or a data analyst. The library gives the same points on every computer. It needs no other library.

## Install

Install the C library before you install the Perl module. Download a prebuilt library from the
[release page](https://github.com/ricemath/ricemath-qmc/releases). Set `RICEMATH_QMC_LIB` to its path.
You can also install the C library on your system and let the loader find it.

Install the Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Qmc):

```sh
cpanm Math::RiceMath::Qmc
```

The module needs Perl 5.20 or later and FFI::Platypus 2.00 or later. FFI::Platypus is its only runtime dependency.

To build the module from a checkout, first build the C library with the Rust toolchain. Run this in the root of the checkout:

```sh
cargo build --release -p ricemath-qmc-capi
```

Then run your program with the module folder, and tell the module where the library is:

```sh
RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" perl -Iperl/lib your_program.pl
```

- **Platforms:** Linux (file `libricemath_qmc_capi.so`) and macOS (file `libricemath_qmc_capi.dylib`). When `RICEMATH_QMC_LIB` is not set, the module looks in `target/release/` of the checkout.
- **Import line:** `use Math::RiceMath::Qmc qw(halton_point);`. The module exports nothing by default, so list each name that you need.

## Quick start

This program calls five functions and then shows an error. Run it from the root of the checkout with `perl -Iperl/lib perl/examples/example.pl`.

```perl
package main;
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Qmc qw(
    van_der_corput halton_point lattice_point sobol_point
    centered_discrepancy_squared radical_inverse
);

printf "van der Corput: %.6f\n", van_der_corput(3);
my $halton = [ 0, 0 ];
halton_point( 3, $halton );
printf "Halton: %.6f %.6f\n", @{$halton};
my $lattice = [ 0, 0 ];
lattice_point( 1, 8, [ 1, 3 ], $lattice );
printf "lattice: %.6f %.6f\n", @{$lattice};
my $sobol = [ 0, 0 ];
sobol_point( 1, $sobol );
printf "Sobol: %.6f %.6f\n", @{$sobol};
printf "centered discrepancy squared: %.6f\n",
    centered_discrepancy_squared( [ @{$halton}, @{$sobol} ], 2 );

my $success = eval { radical_inverse( 1, 1 ); 1 };
my $error   = $@;
if ( !$success ) {
    if ( ref $error && $error->isa('Math::RiceMath::Qmc::Error::InvalidInput') ) {
        printf "caught: %s (%s)\n", $error->kind_name, $error->field;
    }
    else {
        ## no critic (ErrorHandling::RequireCarping) -- Rethrow unexpected exceptions with their original type.
        die $error;
    }
}
1;
```

<!-- expected output of perl/examples/example.pl -->

```text
van der Corput: 0.750000
Halton: 0.750000 0.111111
lattice: 0.125000 0.375000
Sobol: 0.500000 0.500000
centered discrepancy squared: 0.133922
caught: invalid_input (base)
```

This shorter program shows an error. Radical inverse needs a base of at least 2, and the program gives base 0:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Qmc qw(radical_inverse);

my $ok = eval { radical_inverse( 5, 0 ); 1 };
my $error = $@;
if ( !$ok ) {
    printf "caught: %s\n", ref $error;
    printf "%s: %s\n", $error->field, $error->reason;
}
```

```text
caught: Math::RiceMath::Qmc::Error::InvalidInput
base: must be at least 2
```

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

## Functions

| Function | Use |
|---|---|
| [`radical_inverse`](#radical_inverse) | Gives the mirrored-digit number of an index in any base that you pick. |
| [`radical_inverse_exact`](#radical_inverse_exact) | Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. |
| [`van_der_corput`](#van_der_corput) | Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. |
| [`unit_from_u64`](#unit_from_u64) | Turns a fixed-point whole number into a float below 1. |
| [`nth_prime`](#nth_prime) | Tells you which prime number is at a given place in the list of primes. |
| [`halton_point`](#halton_point) | Fills one point of a Halton sequence. |
| [`halton_points`](#halton_points) | Fills many Halton points at one time. |
| [`hammersley_point`](#hammersley_point) | Fills one point of a Hammersley set, when you know the total count of points in advance. |
| [`scrambled_radical_inverse`](#scrambled_radical_inverse) | Gives a mirrored-digit number whose digits you scrambled with a seed. |
| [`scrambled_halton_point`](#scrambled_halton_point) | Fills one Halton point with scrambled digits. |
| [`leaped_halton_point`](#leaped_halton_point) | Fills one Halton point, but it skips ahead by a fixed step. |
| [`permuted_radical_inverse`](#permuted_radical_inverse) | Gives the mirrored-digit number of an index in a prime base, after a full shuffle of the digits by a seed. |
| [`permuted_halton_point`](#permuted_halton_point) | Fills one Halton point where each number has its own full digit shuffle. |
| [`sobol_point_u64`](#sobol_point_u64) | Fills one Sobol point as fixed-point whole numbers. |
| [`sobol_point`](#sobol_point) | Fills one Sobol point as floats. |
| [`interlaced_sobol_point_u64`](#interlaced_sobol_point_u64) | Fills one interlaced Sobol point as fixed-point whole numbers. |
| [`interlaced_sobol_point`](#interlaced_sobol_point) | Fills one interlaced Sobol point as floats. |
| [`SobolTable::new`](#soboltablenew) | Makes a table of direction numbers that you keep and reuse. |
| [`sobol_point_u64_with`](#sobol_point_u64_with) | Fills one Sobol point as fixed-point whole numbers, with a table that you made before. |
| [`sobol_point_with`](#sobol_point_with) | Fills one Sobol point as floats, with a table that you made before. |
| [`sobol_points_with`](#sobol_points_with) | Fills a block of Sobol points in a row, with a table that you made before. |
| [`lattice_point`](#lattice_point) | Gives one point of a lattice rule. |
| [`korobov_generator`](#korobov_generator) | Makes a generating vector from one whole number. |
| [`shifted_lattice_point`](#shifted_lattice_point) | Gives one point of a lattice rule that you moved by a fixed shift. |
| [`cbc_generator`](#cbc_generator) | Finds a good generating vector for a lattice rule, one number at a time. |
| [`lattice_criterion`](#lattice_criterion) | Tells how good a generating vector is for a lattice rule. |
| [`embedded_lattice_point`](#embedded_lattice_point) | Fills one point of a lattice sequence that you can extend by doubling the count of points. |
| [`embedded_lattice_point_u64`](#embedded_lattice_point_u64) | Fills one point of the extensible lattice sequence as whole numbers. |
| [`mix64`](#mix64) | Turns a whole number into a very different whole number. |
| [`dimension_seed`](#dimension_seed) | Makes a separate key for each dimension from one main key. |
| [`owen_scramble_u64`](#owen_scramble_u64) | Scrambles a fixed-point number with Owen scrambling. |
| [`owen_van_der_corput`](#owen_van_der_corput) | Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. |
| [`owen_sobol_point`](#owen_sobol_point) | Fills one Sobol point with Owen scrambling. |
| [`digital_shift_sobol_point`](#digital_shift_sobol_point) | Fills one Sobol point with a random digital shift. |
| [`lms_sobol_point_u64`](#lms_sobol_point_u64) | Fills one scrambled Sobol point as fixed-point whole numbers. |
| [`lms_sobol_point`](#lms_sobol_point) | Fills one scrambled Sobol point as floats. |
| [`l2_star_discrepancy_squared`](#l2_star_discrepancy_squared) | Tells you how uneven a set of points is, with the star measure. |
| [`weighted_l2_star_discrepancy_squared`](#weighted_l2_star_discrepancy_squared) | Tells how uneven a set of points is, with a weight for each dimension, from the corner at 0. |
| [`centered_discrepancy_squared`](#centered_discrepancy_squared) | Tells you how uneven a set of points is, with the centered measure. |
| [`weighted_centered_discrepancy_squared`](#weighted_centered_discrepancy_squared) | Tells how uneven a set of points is, with a weight for each dimension, from the centre of the cube. |
| [`symmetric_discrepancy_squared`](#symmetric_discrepancy_squared) | Tells how uneven a set of points is, when the cube is treated as symmetric. |
| [`unanchored_discrepancy_squared`](#unanchored_discrepancy_squared) | Tells how uneven a set of points is, with boxes that need not touch a corner. |
| [`wrap_around_discrepancy_squared`](#wrap_around_discrepancy_squared) | Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. |
| [`mixture_discrepancy_squared`](#mixture_discrepancy_squared) | Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. |
| [`star_discrepancy_1d`](#star_discrepancy_1d) | Gives the star discrepancy of points on a line. |
| [`star_discrepancy_2d`](#star_discrepancy_2d) | Gives the star discrepancy of points on a plane. |

### `radical_inverse`

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

- **Call:** `radical_inverse(n, base)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `radical_inverse_f32`. Call it as `radical_inverse_f32(n, base)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index | a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1). |
  | `base` | integer | none (whole number) | the base of the digits | a whole number from 2 to 4294967295. |

- **Result:** Scalar number. A float from 0 up to, but not including, 1. Index 0 gives 0.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `base` is below 2. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(radical_inverse);
  printf "%.6f\n", radical_inverse( 6, 2 );
  ```

  ```text
  0.375000
  ```

- **Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### `radical_inverse_exact`

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

- **Call:** `radical_inverse_exact(n, base)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index | a whole number from 0 to 18446744073709551615. |
  | `base` | integer | none (whole number) | the base of the digits | a whole number from 2 to 4294967295. |

- **Result:** Fraction record. A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `base` is below 2. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(radical_inverse_exact);
  my $fraction = radical_inverse_exact( 6, 3 );
  print join( q{ }, $fraction->num_lo, $fraction->num_hi, $fraction->den_lo, $fraction->den_hi ), "\n";
  ```

  ```text
  2 0 9 0
  ```

- **Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### `van_der_corput`

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

- **Call:** `van_der_corput(n)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `van_der_corput_f32`. Call it as `van_der_corput_f32(n)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index | a whole number from 0 to 18446744073709551615. |

- **Result:** Scalar number. A float from 0 up to, but not including, 1.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(van_der_corput);
  printf "%.6f\n", van_der_corput(6);
  ```

  ```text
  0.375000
  ```

- **Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### `unit_from_u64`

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

- **Call:** `unit_from_u64(x)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `unit_from_u64_f32`. Call it as `unit_from_u64_f32(x)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | integer | none (whole number) | a fixed-point number | a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64. |

- **Result:** Scalar number. A float from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(unit_from_u64);
  printf "%.6f\n", unit_from_u64( 2**63 );
  ```

  ```text
  0.500000
  ```

- **Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

### `nth_prime`

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

- **Call:** `nth_prime(j)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `j` | integer | none (whole number) | place in the list | counted from 0, a whole number from 0 to 999. |

- **Result:** Unsigned integer. A prime number. Place 0 gives 2 and place 999 gives 7919.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `j` is 1000 or more. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(nth_prime);
  print nth_prime(3), "\n";
  ```

  ```text
  7
  ```

- **Method:** It reads the number from a fixed table of the first 1000 primes.

### `halton_point`

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

- **Call:** `halton_point(n, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `halton_point_f32`. Call it as `halton_point_f32(n, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | array reference | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** No value; updates `out`. The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(halton_point);
  my $out = [ (0) x 3 ];
  halton_point( 5, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.625000 0.777778 0.040000
  ```

- **Method:** It takes the radical inverse of the index in the prime base of each place.

### `halton_points`

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

- **Call:** `halton_points(start, dim, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `halton_points_f32`. Call it as `halton_points_f32(start, dim, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `start` | integer | none (whole number) | index of the first point | a whole number. The index of the last point must not pass 18446744073709551615. |
  | `dim` | integer | none (whole number) | the count of numbers in one point | from 1 to 1000. |
  | `out` | array reference | none | the list that receives the points | one point after another. Its length must be a multiple of `dim`. It can be empty. |

- **Result:** No value; updates `out`. The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(halton_points);
  my $out = [ (0) x 6 ];
  halton_points( 2, 2, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.250000 0.666667 0.750000 0.111111 0.125000 0.444444
  ```

- **Method:** It calls the single-point rule for each row.

### `hammersley_point`

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

- **Call:** `hammersley_point(i, n_points, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `hammersley_point_f32`. Call it as `hammersley_point_f32(i, n_points, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | integer | none (whole number) | index of the point | a whole number below `n_points`. |
  | `n_points` | integer | none (whole number) | the total count of points in the set | a whole number from 1 to 18446744073709551615. |
  | `out` | array reference | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** No value; updates `out`. The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: The length of `out` is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(hammersley_point);
  my $out = [ (0) x 3 ];
  hammersley_point( 3, 8, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.375000 0.750000 0.111111
  ```

- **Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### `scrambled_radical_inverse`

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

- **Call:** `scrambled_radical_inverse(n, base, seed)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `scrambled_radical_inverse_f32`. Call it as `scrambled_radical_inverse_f32(n, base, seed)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index | a whole number from 0 to 18446744073709551615. |
  | `base` | integer | none (whole number) | a prime number from 2 to 7919. It must be one of the first 1000 primes | none beyond the type |
  | `seed` | integer | none (whole number) | the key | any whole number from 0 to 18446744073709551615. |

- **Result:** Scalar number. A float from 0 up to, but not including, 1. Index 0 does not always give 0.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `base` is not one of the first 1000 primes. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(scrambled_radical_inverse);
  printf "%.6f\n", scrambled_radical_inverse( 5, 3, 42 );
  ```

  ```text
  0.826157
  ```

- **Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### `scrambled_halton_point`

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

- **Call:** `scrambled_halton_point(n, seed, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `scrambled_halton_point_f32`. Call it as `scrambled_halton_point_f32(n, seed, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | integer | none (whole number) | the key | any whole number from 0 to 18446744073709551615. |
  | `out` | array reference | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** No value; updates `out`. One float for each dimension, each from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(scrambled_halton_point);
  my $out = [ (0) x 2 ];
  scrambled_halton_point( 5, 42, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.672546 0.846654
  ```

- **Method:** It scrambles each number with its own key from `dimension_seed`.

### `leaped_halton_point`

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

- **Call:** `leaped_halton_point(n, leap, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `leaped_halton_point_f32`. Call it as `leaped_halton_point_f32(n, leap, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number. The product of `n` and `leap` must not pass 18446744073709551615. |
  | `leap` | integer | none (whole number) | the step | a whole number from 1 to 18446744073709551615. |
  | `out` | array reference | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** No value; updates `out`. The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(leaped_halton_point);
  my $out = [ (0) x 2 ];
  leaped_halton_point( 5, 3, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.937500 0.259259
  ```

- **Method:** It multiplies the index by the step and takes the Halton point at that index.

### `permuted_radical_inverse`

**In plain words:** Gives the mirrored-digit number of an index in a prime base, after a full shuffle of the digits by a seed. Use it when a simple scramble is not enough.

- **Call:** `permuted_radical_inverse(n, base, seed)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `permuted_radical_inverse_f32`. Call it as `permuted_radical_inverse_f32(n, base, seed)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index | a whole number from 0 to 18446744073709551615. |
  | `base` | integer | none (whole number) | a prime base. It must be one of the first 54 primes (2 to 251) | none beyond the type |
  | `seed` | integer | none (whole number) | the key of the shuffle | a whole number from 0 to 18446744073709551615. |

- **Result:** Scalar number. A float from 0 up to, but not including, 1. The leading zero digits of the index are shuffled too.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `base` is not one of the first 54 primes. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(permuted_radical_inverse);
  printf "%.6f\n", permuted_radical_inverse( 5, 3, 42 );
  ```

  ```text
  0.420355
  ```

- **Method:** It shuffles the digit values at each digit place with a permutation made from the seed, and then sums the digits over powers of the base.

### `permuted_halton_point`

**In plain words:** Fills one Halton point where each number has its own full digit shuffle. Use it when you want a strongly scrambled Halton point.

- **Call:** `permuted_halton_point(n, seed, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `permuted_halton_point_f32`. Call it as `permuted_halton_point_f32(n, seed, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | integer | none (whole number) | the key of the shuffle | a whole number from 0 to 18446744073709551615. |
  | `out` | array reference | none | the list that receives the point. Its length is from 1 to 54 | none beyond the type |

- **Result:** No value; updates `out`. One float for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `out` is empty or longer than 54. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(permuted_halton_point);
  my $out = [ (0) x 2 ];
  permuted_halton_point( 5, 42, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.940538 0.143137
  ```

- **Method:** Number `j` is the permuted radical inverse in the base of the prime number `j`, with the seed made by `dimension_seed`.

### `sobol_point_u64`

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

- **Call:** `sobol_point_u64(n, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | array reference of whole numbers | 2^-64 | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** No value; updates `out`. One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(sobol_point_u64);
  my $out = [ (0) x 3 ];
  sobol_point_u64( 5, $out );
  print join( q{ }, @{$out} ), "\n";
  ```

  ```text
  11529215046068469760 2305843009213693952 6917529027641081856
  ```

- **Method:** It combines the direction numbers of the set bits of the index, in natural order, with the exclusive-or operation.

### `sobol_point`

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

- **Call:** `sobol_point(n, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `sobol_point_f32`. Call it as `sobol_point_f32(n, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | array reference | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** No value; updates `out`. One float for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(sobol_point);
  my $out = [ (0) x 3 ];
  sobol_point( 5, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.625000 0.125000 0.375000
  ```

- **Method:** It makes the fixed-point point and cuts it to the float type.

### `interlaced_sobol_point_u64`

**In plain words:** Fills one interlaced Sobol point as fixed-point whole numbers. Use it for higher-order integration rules.

- **Call:** `interlaced_sobol_point_u64(n, alpha, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `alpha` | integer | none (whole number) | the interlacing factor | a whole number from 1 to 4. |
  | `out` | array reference of whole numbers | 2^-64 | the list that receives the point. It is not empty | and its length times `alpha` is at most 1000. |

- **Result:** No value; updates `out`. One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64. With `alpha` 1 the result is the same as `sobol_point_u64`.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `alpha` is not from 1 to 4, or `out` is empty, or its length times `alpha` is above 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(interlaced_sobol_point_u64);
  my $out = [ (0) x 2 ];
  interlaced_sobol_point_u64( 5, 2, $out );
  print join( q{ }, @{$out} ), "\n";
  ```

  ```text
  10088063165309911040 4323455642275676160
  ```

- **Method:** It takes `alpha` Sobol numbers for each place and interleaves their top bits.

### `interlaced_sobol_point`

**In plain words:** Fills one interlaced Sobol point as floats. Use it for higher-order integration rules.

- **Call:** `interlaced_sobol_point(n, alpha, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `interlaced_sobol_point_f32`. Call it as `interlaced_sobol_point_f32(n, alpha, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `alpha` | integer | none (whole number) | the interlacing factor | a whole number from 1 to 4. |
  | `out` | array reference | none | the list that receives the point. It is not empty | and its length times `alpha` is at most 1000. |

- **Result:** No value; updates `out`. One float for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `alpha` is not from 1 to 4, or `out` is empty, or its length times `alpha` is above 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(interlaced_sobol_point);
  my $out = [ (0) x 2 ];
  interlaced_sobol_point( 5, 2, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.546875 0.234375
  ```

- **Method:** It makes the interlaced fixed-point point and cuts it to the float type.

### `SobolTable::new`

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

- **Call:** `sobol_table_init(dim)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | integer | none (whole number) | the count of active dimensions | a whole number from 1 to 64. |

- **Result:** Owned Table record. A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0, or above 64. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(sobol_point_u64_with sobol_table_init);
  my $table = sobol_table_init(3);
  my $out = [ 0, 0, 0 ];
  sobol_point_u64_with( $table, 5, $out );
  print "@{$out}\n";
  ```

  ```text
  11529215046068469760 2305843009213693952 6917529027641081856
  ```

- **Method:** It computes the direction numbers once and stores them in an array.

### `sobol_point_u64_with`

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

- **Call:** `sobol_point_u64_with(table, n, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | Table object | none | a table from `sobol_table_init` | none beyond the type |
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | array reference of whole numbers | 2^-64 | the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point | none beyond the type |

- **Result:** No value; updates `out`. One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `out` is empty or longer than the active dimension of the table. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(sobol_point_u64_with sobol_table_init);
  my $table = sobol_table_init(3);
  my $out = [ (0) x 2 ];
  sobol_point_u64_with( $table, 6, $out );
  print join( q{ }, @{$out} ), "\n";
  ```

  ```text
  6917529027641081856 6917529027641081856
  ```

- **Method:** It combines the stored direction numbers with the exclusive-or operation.

### `sobol_point_with`

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

- **Call:** `sobol_point_with(table, n, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `sobol_point_with_f32`. Call it as `sobol_point_with_f32(table, n, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | Table object | none | a table from `sobol_table_init` | none beyond the type |
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | array reference | none | the list that receives the point. Its length is from 1 to the active dimension of the table | none beyond the type |

- **Result:** No value; updates `out`. One float for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `out` is empty or longer than the active dimension of the table. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(sobol_point_with sobol_table_init);
  my $table = sobol_table_init(3);
  my $out = [ (0) x 3 ];
  sobol_point_with( $table, 5, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.625000 0.125000 0.375000
  ```

- **Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### `sobol_points_with`

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

- **Call:** `sobol_points_with(table, start, count, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `sobol_points_with_f32`. Call it as `sobol_points_with_f32(table, start, count, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | Table object | none | a table from `sobol_table_init` | none beyond the type |
  | `start` | integer | none (whole number) | index of the first point | a whole number. The index of the last point must not pass 18446744073709551615. |
  | `count` | integer | none (whole number) | how many points to make | a whole number. |
  | `out` | array reference | none | the list that receives the points | one point after another. Its length must be `count` times the active dimension of the table. |

- **Result:** No value; updates `out`. The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(sobol_points_with sobol_table_init);
  my $table = sobol_table_init(3);
  my $out = [ (0) x 6 ];
  sobol_points_with( $table, 0, 2, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.000000 0.000000 0.000000 0.500000 0.500000 0.500000
  ```

- **Method:** It makes each point from the stored numbers and cuts it to the float type.

### `lattice_point`

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

- **Call:** `lattice_point(n, n_points, generator, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `lattice_point_f32`. Call it as `lattice_point_f32(n, n_points, generator, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points. |
  | `n_points` | integer | none (whole number) | the count of points in the rule | a whole number from 1 to 18446744073709551615. |
  | `generator` | array reference | none (whole number) | the generating vector | a list of whole numbers. Its length must equal the length of `out`. |
  | `out` | array reference | none | the list that receives the point. It must not be empty | none beyond the type |

- **Result:** No value; updates `out`. One number for each dimension, each from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `n_points` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(lattice_point);
  my $out = [ (0) x 2 ];
  lattice_point( 3, 8, [ 1, 3 ], $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.375000 0.125000
  ```

- **Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### `korobov_generator`

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

- **Call:** `korobov_generator(a, n_points, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | integer | none (whole number) | the base number | a whole number from 0 to 18446744073709551615. |
  | `n_points` | integer | none (whole number) | the count of points in the rule | a whole number from 1 to 18446744073709551615. |
  | `out` | array reference of whole numbers | none (whole numbers) | the list that receives the vector. Its length is the dimension | none beyond the type |

- **Result:** No value; updates `out`. The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `n_points` is 0. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(korobov_generator);
  my $out = [ (0) x 4 ];
  korobov_generator( 3, 8, $out );
  print join( q{ }, @{$out} ), "\n";
  ```

  ```text
  1 3 1 3
  ```

- **Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### `shifted_lattice_point`

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

- **Call:** `shifted_lattice_point(n, n_points, generator, shift, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `shifted_lattice_point_f32`. Call it as `shifted_lattice_point_f32(n, n_points, generator, shift, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | any whole number from 0 to 18446744073709551615. |
  | `n_points` | integer | none (whole number) | the count of points in the rule | a whole number from 1 to 18446744073709551615. |
  | `generator` | array reference | none (whole number) | the generating vector | a list of whole numbers. Its length must equal the length of `out`. |
  | `shift` | array reference | none | the shifts | a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out`. |
  | `out` | array reference | none | the list that receives the point. It must not be empty | none beyond the type |

- **Result:** No value; updates `out`. One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `n_points` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(shifted_lattice_point);
  my $out = [ (0) x 2 ];
  shifted_lattice_point( 3, 8, [ 1, 3 ], [ 0.5, 0.25 ], $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.875000 0.375000
  ```

- **Method:** It takes the lattice point, adds the shift and drops the whole part.

### `cbc_generator`

**In plain words:** Finds a good generating vector for a lattice rule, one number at a time. Use it when you need a lattice rule that fits your weights.

- **Call:** `cbc_generator(n_points, weights, out, work)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `cbc_generator_f32`. Call it as `cbc_generator_f32(n_points, weights, out, work)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_points` | integer | none (whole number) | the count of points of the lattice | a whole number from 2 to 1048576 (2 to the power 20). |
  | `weights` | array reference | none | one number for each dimension | from 1 to 1000 numbers. Each is finite and not below 0. A larger weight makes that dimension more important. |
  | `out` | array reference of whole numbers | none (whole numbers) | the list that receives the generating vector. It has the same length as `weights` | none beyond the type |
  | `work` | array reference | none | a scratch list of floats. Its length is `n_points` | none beyond the type |

- **Result:** Scalar criterion; updates `out` and `work`. `out` holds the generating vector. The first number is 1. The function also gives the error measure of the lattice (a number without a unit). A smaller value is better.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `n_points` is below 2 or above 1048576, or there are no weights, or more than 1000, or a weight is below 0 or not finite, or `out` and `work` have a wrong length. The lists stay as they were. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(cbc_generator);
  my $out  = [ 0, 0 ];
  my $work = [ (0) x 16 ];
  my $criterion = cbc_generator( 16, [ 1, 1 ], $out, $work );
  print "@{$out} ", sprintf( q{%.6f}, $criterion ), "\n";
  ```

  ```text
  1 7 0.039825
  ```

- **Method:** It is the component-by-component search: for each new number it keeps the smallest candidate that gives the lowest squared error measure.

### `lattice_criterion`

**In plain words:** Tells how good a generating vector is for a lattice rule. Use it to compare two vectors.

- **Call:** `lattice_criterion(n_points, generator, weights)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `lattice_criterion_f32`. Call it as `lattice_criterion_f32(n_points, generator, weights)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_points` | integer | none (whole number) | the count of points of the lattice | a whole number from 2 to 1048576. |
  | `generator` | array reference | none (whole number) | the generating vector | from 1 to 1000 whole numbers from 0 to 18446744073709551615. |
  | `weights` | array reference | none | one number for each dimension. Each is finite and not below 0. Its length is the length of `generator` | none beyond the type |

- **Result:** Scalar number. The squared error measure of the lattice, a number without a unit. A smaller value is better.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `n_points` is below 2 or above 1048576, or `generator` is empty or longer than 1000, or a weight is below 0 or not finite, or the lengths differ. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(lattice_criterion);
  printf "%.6f\n", lattice_criterion( 16, [ 1, 7 ], [ 1, 1 ] );
  ```

  ```text
  0.039825
  ```

- **Method:** It sums, over all points, the product over the dimensions of one plus the weight times a polynomial of the point, then divides by the count of points and subtracts 1.

### `embedded_lattice_point`

**In plain words:** Fills one point of a lattice sequence that you can extend by doubling the count of points. Use it when you do not know the final count of points.

- **Call:** `embedded_lattice_point(i, m_max, generator, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `embedded_lattice_point_f32`. Call it as `embedded_lattice_point_f32(i, m_max, generator, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `m_max` | integer | none (whole number) | the power of 2 that sets the largest count of points | a whole number from 1 to 63. |
  | `generator` | array reference | none (whole number) | the generating vector | one whole number for each place of `out`. |
  | `out` | array reference | none | the list that receives the point. It is not empty and has the same length as `generator` | none beyond the type |

- **Result:** No value; updates `out`. One float for each place of `out`, each from 0 up to, but not including, 1. The points repeat after 2 to the power `m_max`.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `m_max` is not from 1 to 63, or `out` is empty, or `generator` and `out` have different lengths. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(embedded_lattice_point);
  my $out = [ (0) x 2 ];
  embedded_lattice_point( 3, 4, [ 1, 7 ], $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.750000 0.250000
  ```

- **Method:** It reverses the lowest `m_max` bits of the index, multiplies by each generator number modulo 2 to the power `m_max`, and divides.

### `embedded_lattice_point_u64`

**In plain words:** Fills one point of the extensible lattice sequence as whole numbers. Use it when you want the exact numerators.

- **Call:** `embedded_lattice_point_u64(i, m_max, generator, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `m_max` | integer | none (whole number) | the power of 2 that sets the largest count of points | a whole number from 1 to 63. |
  | `generator` | array reference | none (whole number) | the generating vector | one whole number for each place of `out`. |
  | `out` | array reference of whole numbers | 2^-m_max | the list that receives the point. It is not empty and has the same length as `generator` | none beyond the type |

- **Result:** No value; updates `out`. One whole number for each place of `out`. Each stands for `x` divided by 2 to the power `m_max`.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `m_max` is not from 1 to 63, or `out` is empty, or `generator` and `out` have different lengths. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(embedded_lattice_point_u64);
  my $out = [ (0) x 2 ];
  embedded_lattice_point_u64( 3, 4, [ 1, 7 ], $out );
  print join( q{ }, @{$out} ), "\n";
  ```

  ```text
  12 4
  ```

- **Method:** It gives the numerators of the points of `embedded_lattice_point`, with whole numbers only.

### `mix64`

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

- **Call:** `mix64(x)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | integer | none (whole number) | any whole number from 0 to 18446744073709551615 | none beyond the type |

- **Result:** Unsigned integer. A whole number from 0 to 18446744073709551615. The same input always gives the same result.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(mix64);
  print mix64(1), "\n";
  ```

  ```text
  10451216379200822465
  ```

- **Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### `dimension_seed`

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

- **Call:** `dimension_seed(seed, j)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `seed` | integer | none (whole number) | the main key | any whole number from 0 to 18446744073709551615. |
  | `j` | integer | none (whole number) | the place of the dimension | counted from 0. Any whole number that fits the type `usize`. |

- **Result:** Unsigned integer. A whole number from 0 to 18446744073709551615.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(dimension_seed);
  print dimension_seed( 42, 3 ), "\n";
  ```

  ```text
  10247000711120590919
  ```

- **Method:** It mixes the main key with the mixed place number.

### `owen_scramble_u64`

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

- **Call:** `owen_scramble_u64(x, seed)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | integer | none (whole number) | a fixed-point number | any whole number from 0 to 18446744073709551615. |
  | `seed` | integer | none (whole number) | the key | any whole number from 0 to 18446744073709551615. |

- **Result:** Unsigned integer. A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(owen_scramble_u64);
  print owen_scramble_u64( 2**63, 42 ), "\n";
  ```

  ```text
  9460108544052354054
  ```

- **Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### `owen_van_der_corput`

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

- **Call:** `owen_van_der_corput(n, seed)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `owen_van_der_corput_f32`. Call it as `owen_van_der_corput_f32(n, seed)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index | a whole number from 0 to 18446744073709551615. |
  | `seed` | integer | none (whole number) | the key | any whole number from 0 to 18446744073709551615. |

- **Result:** Scalar number. A float from 0 up to, but not including, 1.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(owen_van_der_corput);
  printf "%.6f\n", owen_van_der_corput( 5, 42 );
  ```

  ```text
  0.647769
  ```

- **Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### `owen_sobol_point`

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

- **Call:** `owen_sobol_point(n, seed, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `owen_sobol_point_f32`. Call it as `owen_sobol_point_f32(n, seed, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | integer | none (whole number) | the key | any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set. |
  | `out` | array reference | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** No value; updates `out`. One float for each dimension, each from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(owen_sobol_point);
  my $out = [ (0) x 3 ];
  owen_sobol_point( 5, 42, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.261137 0.479962 0.935006
  ```

- **Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

### `digital_shift_sobol_point`

**In plain words:** Fills one Sobol point with a random digital shift. Use it to make many different but equally even Sobol sets.

- **Call:** `digital_shift_sobol_point(n, seed, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `digital_shift_sobol_point_f32`. Call it as `digital_shift_sobol_point_f32(n, seed, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | integer | none (whole number) | the key of the shift | a whole number from 0 to 18446744073709551615. |
  | `out` | array reference | none | the list that receives the point. Its length is from 1 to 1000 | none beyond the type |

- **Result:** No value; updates `out`. One float for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `out` is empty or longer than 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(digital_shift_sobol_point);
  my $out = [ (0) x 3 ];
  digital_shift_sobol_point( 5, 42, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.529564 0.948487 0.695620
  ```

- **Method:** It combines each Sobol number with a mixed key of the seed by the exclusive-or operation.

### `lms_sobol_point_u64`

**In plain words:** Fills one scrambled Sobol point as fixed-point whole numbers. Use it for a linear matrix scramble with exact bits.

- **Call:** `lms_sobol_point_u64(n, seed, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** None. This function has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | integer | none (whole number) | the key of the scramble | a whole number from 0 to 18446744073709551615. |
  | `out` | array reference of whole numbers | 2^-64 | the list that receives the point. Its length is from 1 to 1000 | none beyond the type |

- **Result:** No value; updates `out`. One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `out` is empty or longer than 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(lms_sobol_point_u64);
  my $out = [ (0) x 3 ];
  lms_sobol_point_u64( 5, 42, $out );
  print join( q{ }, @{$out} ), "\n";
  ```

  ```text
  13384033559307240174 16235933655682346099 10214552960507066015
  ```

- **Method:** It multiplies the bits of each Sobol number by a lower-triangular bit matrix made from the seed, and then applies a digital shift.

### `lms_sobol_point`

**In plain words:** Fills one scrambled Sobol point as floats. Use it for a linear matrix scramble.

- **Call:** `lms_sobol_point(n, seed, out)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `lms_sobol_point_f32`. Call it as `lms_sobol_point_f32(n, seed, out)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | integer | none (whole number) | the key of the scramble | a whole number from 0 to 18446744073709551615. |
  | `out` | array reference | none | the list that receives the point. Its length is from 1 to 1000 | none beyond the type |

- **Result:** No value; updates `out`. One float for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `out` is empty or longer than 1000. The list stays as it was. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(lms_sobol_point);
  my $out = [ (0) x 3 ];
  lms_sobol_point( 5, 42, $out );
  print join( q{ }, map { sprintf q{%.6f}, $_ } @{$out} ), "\n";
  ```

  ```text
  0.725550 0.880152 0.553732
  ```

- **Method:** It makes the fixed-point point of `lms_sobol_point_u64` and cuts it to the float type.

### `l2_star_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

- **Call:** `l2_star_discrepancy_squared(points, dim)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `l2_star_discrepancy_squared_f32`. Call it as `l2_star_discrepancy_squared_f32(points, dim)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | a list of floats | one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`. |
  | `dim` | integer | none (whole number) | the count of numbers in one point | a whole number of 1 or more. |

- **Result:** Scalar number. A float that is 0 or more. It is the square of the discrepancy.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(l2_star_discrepancy_squared);
  my $points = [ 0.25, 0.75, 0.75, 0.25 ];
  printf "%.6f\n", l2_star_discrepancy_squared( $points, 2 );
  ```

  ```text
  0.031033
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `weighted_l2_star_discrepancy_squared`

**In plain words:** Tells how uneven a set of points is, with a weight for each dimension, from the corner at 0. Use it when some dimensions matter more than others.

- **Call:** `weighted_l2_star_discrepancy_squared(points, dim, weights)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `weighted_l2_star_discrepancy_squared_f32`. Call it as `weighted_l2_star_discrepancy_squared_f32(points, dim, weights)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | the points | one point after another. Its length is a multiple of `dim`. Each number is from 0 to 1. |
  | `dim` | integer | none (whole number) | the count of numbers in one point | from 1 to 1000. |
  | `weights` | array reference | none | one number for each dimension. Each is finite and not below 0 | none beyond the type |

- **Result:** Scalar number. The squared weighted discrepancy, a number without a unit. A small negative value can occur because of rounding.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0, or `points` is empty or has a wrong length, or a coordinate is not from 0 to 1, or `weights` has a length other than `dim`, or a weight is below 0 or not finite. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(weighted_l2_star_discrepancy_squared);
  my $points = [ 0.25, 0.75, 0.75, 0.25 ];
  printf "%.6f\n", weighted_l2_star_discrepancy_squared( $points, 2, [ 1, 0.5 ] );
  ```

  ```text
  0.046766
  ```

- **Method:** It uses the closed formula of Warnock with a product weight for each dimension.

### `centered_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

- **Call:** `centered_discrepancy_squared(points, dim)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `centered_discrepancy_squared_f32`. Call it as `centered_discrepancy_squared_f32(points, dim)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | a list of floats | one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`. |
  | `dim` | integer | none (whole number) | the count of numbers in one point | a whole number of 1 or more. |

- **Result:** Scalar number. A float that is 0 or more. It is the square of the discrepancy.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(centered_discrepancy_squared);
  my $points = [ 0.25, 0.75, 0.75, 0.25 ];
  printf "%.6f\n", centered_discrepancy_squared( $points, 2 );
  ```

  ```text
  0.062283
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `weighted_centered_discrepancy_squared`

**In plain words:** Tells how uneven a set of points is, with a weight for each dimension, from the centre of the cube. Use it when some dimensions matter more than others.

- **Call:** `weighted_centered_discrepancy_squared(points, dim, weights)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `weighted_centered_discrepancy_squared_f32`. Call it as `weighted_centered_discrepancy_squared_f32(points, dim, weights)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | the points | one point after another. Its length is a multiple of `dim`. Each number is from 0 to 1. |
  | `dim` | integer | none (whole number) | the count of numbers in one point | from 1 to 1000. |
  | `weights` | array reference | none | one number for each dimension. Each is finite and not below 0 | none beyond the type |

- **Result:** Scalar number. The squared weighted centered discrepancy, a number without a unit. A small negative value can occur because of rounding.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0, or `points` is empty or has a wrong length, or a coordinate is not from 0 to 1, or `weights` has a length other than `dim`, or a weight is below 0 or not finite. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(weighted_centered_discrepancy_squared);
  my $points = [ 0.25, 0.75, 0.75, 0.25 ];
  printf "%.6f\n", weighted_centered_discrepancy_squared( $points, 2, [ 1, 0.5 ] );
  ```

  ```text
  0.041558
  ```

- **Method:** It uses the closed formula of the centered L2 discrepancy with a product weight for each dimension.

### `symmetric_discrepancy_squared`

**In plain words:** Tells how uneven a set of points is, when the cube is treated as symmetric. Use it as a second opinion next to the other discrepancies.

- **Call:** `symmetric_discrepancy_squared(points, dim)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `symmetric_discrepancy_squared_f32`. Call it as `symmetric_discrepancy_squared_f32(points, dim)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | the points | one point after another. Its length is a multiple of `dim`. Each number is from 0 to 1. |
  | `dim` | integer | none (whole number) | the count of numbers in one point | from 1 to 1000. |

- **Result:** Scalar number. The squared symmetric discrepancy, a number without a unit. A small negative value can occur because of rounding.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0, or `points` is empty or has a wrong length, or a coordinate is not from 0 to 1. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(symmetric_discrepancy_squared);
  my $points = [ 0.25, 0.75, 0.75, 0.25 ];
  printf "%.6f\n", symmetric_discrepancy_squared( $points, 2 );
  ```

  ```text
  0.496528
  ```

- **Method:** It uses the closed formula of the symmetric L2 discrepancy, a double sum over all pairs of points.

### `unanchored_discrepancy_squared`

**In plain words:** Tells how uneven a set of points is, with boxes that need not touch a corner. Use it as a second opinion next to the other discrepancies.

- **Call:** `unanchored_discrepancy_squared(points, dim)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `unanchored_discrepancy_squared_f32`. Call it as `unanchored_discrepancy_squared_f32(points, dim)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | the points | one point after another. Its length is a multiple of `dim`. Each number is from 0 to 1. |
  | `dim` | integer | none (whole number) | the count of numbers in one point | from 1 to 1000. |

- **Result:** Scalar number. The squared unanchored discrepancy, a number without a unit. A small negative value can occur because of rounding.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0, or `points` is empty or has a wrong length, or a coordinate is not from 0 to 1. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(unanchored_discrepancy_squared);
  my $points = [ 0.25, 0.75, 0.75, 0.25 ];
  printf "%.6f\n", unanchored_discrepancy_squared( $points, 2 );
  ```

  ```text
  0.008898
  ```

- **Method:** It uses the closed formula of the unanchored L2 discrepancy, a double sum over all pairs of points.

### `wrap_around_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

- **Call:** `wrap_around_discrepancy_squared(points, dim)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `wrap_around_discrepancy_squared_f32`. Call it as `wrap_around_discrepancy_squared_f32(points, dim)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | a list of floats | one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`. |
  | `dim` | integer | none (whole number) | the count of numbers in one point | a whole number of 1 or more. |

- **Result:** Scalar number. A float that is 0 or more. It is the square of the discrepancy.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(wrap_around_discrepancy_squared);
  my $points = [ 0.25, 0.75, 0.75, 0.25 ];
  printf "%.6f\n", wrap_around_discrepancy_squared( $points, 2 );
  ```

  ```text
  0.128472
  ```

- **Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### `mixture_discrepancy_squared`

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

- **Call:** `mixture_discrepancy_squared(points, dim)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `mixture_discrepancy_squared_f32`. Call it as `mixture_discrepancy_squared_f32(points, dim)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | a list of floats | one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`. |
  | `dim` | integer | none (whole number) | the count of numbers in one point | a whole number of 1 or more. |

- **Result:** Scalar number. A float that is 0 or more. It is the square of the discrepancy.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(mixture_discrepancy_squared);
  my $points = [ 0.25, 0.75, 0.75, 0.25 ];
  printf "%.6f\n", mixture_discrepancy_squared( $points, 2 );
  ```

  ```text
  0.116265
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `star_discrepancy_1d`

**In plain words:** Gives the star discrepancy of points on a line. This is the discrepancy itself, not its square. Use it for a quick check of one-dimensional points.

- **Call:** `star_discrepancy_1d(points, work)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `star_discrepancy_1d_f32`. Call it as `star_discrepancy_1d_f32(points, work)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | the points on a line | from 1 up. Each number is from 0 to 1. |
  | `work` | array reference | none | a scratch list of floats. It has at least as many places as `points` | none beyond the type |

- **Result:** Scalar number; updates `work`. The star discrepancy, a number without a unit, from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `points` is empty, or a coordinate is not from 0 to 1, or `work` is too short. The lists stay as they were. Correct the input that `field` names. `reason` tells what is wrong.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(star_discrepancy_1d);
  my $points = [ 0.2, 0.5, 0.9 ];
  printf "%.6f\n", star_discrepancy_1d( $points, [ 0, 0, 0 ] );
  ```

  ```text
  0.233333
  ```

- **Method:** It sorts a copy of the points and takes the largest gap from the ideal places `(2i - 1) / (2n)`, plus `1 / (2n)`.

### `star_discrepancy_2d`

**In plain words:** Gives the star discrepancy of points on a plane. This is the discrepancy itself, not its square. Use it for a check of two-dimensional points.

- **Call:** `star_discrepancy_2d(points, work)` (module `Math::RiceMath::Qmc`)
- **Single precision:** `star_discrepancy_2d_f32`. Call it as `star_discrepancy_2d_f32(points, work)`. It computes in single precision and returns a Perl number that holds that value.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | array reference | none | the points as pairs `x | y`, one pair after another. Its length is even and not 0. Each number is from 0 to 1. |
  | `work` | array reference | none | a scratch list of floats. Its length is at least the length of `points` | none beyond the type |

- **Result:** Scalar number; updates `work`. The star discrepancy, a number without a unit, from 0 to 1.
- **Errors:**
  - `Math::RiceMath::Qmc::Error::InvalidInput`: `points` is empty or has an odd length, or a coordinate is not from 0 to 1, or `work` is too short. The lists stay as they were. Correct the input that `field` names. `reason` tells what is wrong.
  - `Math::RiceMath::Qmc::Error::LengthMismatch`: an array has the wrong length. Use `expected` and `found` to correct it.
  - Catch it with `eval` and test `$@->isa('Math::RiceMath::Qmc::Error::InvalidInput')`.
- **Example:**

  ```perl
  use Math::RiceMath::Qmc qw(star_discrepancy_2d);
  my $points = [ 0.25, 0.75, 0.75, 0.25 ];
  printf "%.6f\n", star_discrepancy_2d( $points, [ 0, 0, 0, 0 ] );
  ```

  ```text
  0.562500
  ```

- **Method:** It tests every box that the coordinates of the points define, and takes the largest difference between the box volume and the share of points in it.

## Errors

When the C library reports an error, the module throws an object of the class `Math::RiceMath::Qmc::Error` or of a subclass. The subclasses are `InvalidInput`, `LengthMismatch`, `NullPointer`, `Panic` and `UnknownError`, all in the namespace `Math::RiceMath::Qmc::Error`.

Catch the error with `eval`. Save `$@` at once, because the next call can change it. Then test the object with `->isa`:

```perl
use Math::RiceMath::Qmc qw(radical_inverse);
my $ok    = eval { radical_inverse( 5, 0 ); 1 };
my $error = $@;
if ( !$ok ) {
    if ( ref $error && $error->isa('Math::RiceMath::Qmc::Error::InvalidInput') ) {
        print $error->kind_name, ' ', $error->field, "\n";
    }
    else {
        die $error;    # not ours: throw it again
    }
}
```

```text
invalid_input base
```

- `status`, `kind`, `kind_name`, `field`, `reason` and `position` tell what failed. `field` is the name of the input. `position` is the place of the argument, counted from 0, or undefined.
- `expected`, `found`, `index`, `expected_value` and `found_value` are undefined unless the error sets them.
- The object turns into a message when you print it.
- A wrong count of arguments, or an argument that is not an array reference, is a normal Perl error. It happens before the C library is called.
- A missing library throws `Math::RiceMath::Qmc::Error::LibraryNotFound`. Its message names `RICEMATH_QMC_LIB`.
- When a function fails, it does not change its output arrays.

## Number types

- **Numbers:** Plain Perl numbers. A function without `_f32` computes in double precision. A function with `_f32` computes in single precision and returns a Perl number that holds that value.
- **Whole numbers:** indexes, seeds and generating vectors need a Perl with 64-bit integers for the full range up to 18446744073709551615. Do not turn a large integer into a float before you pass it.
- **Arrays:** `points`, `generator`, `weights`, `shift`, `out` and `work` are array references. Make `out` and `work` as long as the function needs. A successful call replaces their elements.
- **Point arrays** are flat, one point after another. `dim` is the count of numbers in one point.
- **Fixed-point whole numbers:** the `_u64` functions give `x`, which stands for `x` divided by 2 to the power 64. `embedded_lattice_point_u64` divides by 2 to the power `m_max`.
- **Fraction record:** `radical_inverse_exact` gives an object with the methods `num_lo`, `num_hi`, `den_lo` and `den_hi`. Each whole number is `lo + 2^64 * hi`.
- **Table object:** `sobol_table_init` gives an object that you pass unchanged to the `_with` functions. Reuse it.
- **Units:** all quantities have no unit. Coordinates are in 0 up to, but not including, 1. Discrepancy functions accept coordinates in 0 to 1. A name that ends in `_squared` returns the square. The index of `nth_prime` starts at 0.

## Accuracy

The Rust code was compared with reference values from separate programs. Point and integer results come from exact whole-number fractions, and they agree bit for bit. Discrepancy results were compared with decimal values with 50 digits. The report has 27980 rows for 43 function-and-type pairs. The largest error is 147.8 units of the machine epsilon times the scale of the value. It is the `wrap_around_discrepancy_squared` discrepancy in `f64`. These numbers describe the tested rows only. They are not a bound for other inputs.

The Perl module calls the same C library, which wraps the Rust code. The Perl tests replay the rows and compare each result with the Rust result. Single-precision functions return the single-precision value.

Not in this language: `batch_kernel`, `l2_star_discrepancy_squared_batch`, `centered_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`.

The discrepancy batch functions and `batch_kernel` are in the Rust library only.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-qmc/blob/main/CHANGELOG.md).

- **0.1.2:** The Perl module `Math::RiceMath::Qmc` 0.1.2 is on CPAN. Install it with `cpanm Math::RiceMath::Qmc`. You can also build it from a checkout (see Install). It has the same functions as the Rust crate `ricemath-qmc` 0.1.1, and more.

## Help

If a function fails or a page is wrong, open an issue at [the issues page](https://github.com/ricemath/ricemath-qmc/issues).

## Technical notes

FFI::Platypus calls the existing C library, so Perl uses the Rust numerical
methods without a second implementation or an XS extension. FFI::Platypus
2.00 or later is the only runtime dependency beyond Perl 5.20 and its core
modules. Perl owns packed input copies, output buffers and a separate error
detail for each call. The Rust core allocates no memory; the Perl wrapper does.

The Sobol directions are the own numbers of this library, in natural index order. They are not the numbers of Joe and Kuo. Permuted Halton supports the first 54 prime bases. Interlacing accepts `alpha` from 1 to 4. The table of `sobol_table_init` has 1 to 64 dimensions. A single point accepts a nonempty coordinate prefix of the table. `sobol_points_with` needs exactly `count` times the table dimension outputs, and a count of 0 is allowed.

### Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -Iperl/lib -c` on each module, test, example and `Makefile.PL`, plus
  `podchecker -warnings -warnings` on modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3. A justified exception
  must use `## no critic (Policy::Name) -- reason`, naming the specific policy.
- `perltidy --profile=perl/.perltidyrc -st` with output compared to each source.
- Build the C shared library and Rust fixture results, then run
  `prove -I perl/lib -r perl/t` with `RICEMATH_QMC_LIB` and
  `RICEMATH_QMC_RESULTS` pointing to those builds.

The gate skips optional Perl lint or test tools with a reason if unavailable.
With FFI::Platypus and Test2::V0 installed, the documentation test runs the
example, compares each output line with this guide, checks the script block
and checks every export name. The distribution test copies `perl/` to a
temporary directory outside the checkout, runs `perl Makefile.PL`,
`make distcheck` and `make dist`, and checks the compressed tarball members.
It skips with a reason when make is missing. Temporary build files are cleaned
up; distribution commands never run in the checkout. Nothing is uploaded.

For a focused check after building the C library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
