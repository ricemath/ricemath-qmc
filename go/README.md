# qmc, for Go

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> d52e36ee00c0f0ba36cfdec48bbeb2f7622c17ec

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly than random points. These points are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. For example, a builder wants to test a roof design. The builder picks 1000 combinations of span, slope and load. The points cover the range of combinations without big gaps. A person who writes software uses the library, for example an engineer, a scientist or a data analyst. The library gives the same points on every computer. It needs no other library.

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/qmc.svg)](https://pkg.go.dev/ricemath.com/qmc)

## Install

The Go module is not released yet. `go get` does not work today. Build it from a checkout of this repository:

```sh
git clone https://github.com/ricemath/ricemath-qmc.git
cd ricemath-qmc/go
go build ./...
```

To use it in your own program, point your module at the checkout. Run this in the folder of your program:

```sh
go mod init myprogram
go mod edit -require=ricemath.com/qmc@v0.0.0 -replace=ricemath.com/qmc=../ricemath-qmc/go
```

- **Go version:** 1.24 or later.
- **Platforms:** The package has no cgo and uses the standard library only. The checks build it for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x. Tests run on linux.
- **Import line:** `import qmc "ricemath.com/qmc"`

## Quick start

This program makes one Halton point and computes its squared discrepancy (how uneven the point is):

```go
package main

import (
	"fmt"

	qmc "ricemath.com/qmc"
)

func main() {
	points := make([]float64, 1)
	if err := qmc.HaltonPoint(0, points); err != nil {
		panic(err)
	}
	squared, err := qmc.WeightedL2StarDiscrepancySquared(points, 1, []float64{1})
	if err != nil {
		panic(err)
	}
	fmt.Printf("weighted L2-star squared: %.10g\n", squared)
}
```

```text
weighted L2-star squared: 0.3333333333
```

This program shows an error. Radical inverse needs a base of at least 2, and the program gives base 0:

```go
package main

import (
	"errors"
	"fmt"

	qmc "ricemath.com/qmc"
)

func main() {
	_, err := qmc.RadicalInverse[float64](5, 0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, qmc.ErrInvalidInput))
	var detail *qmc.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("%s: %s\n", detail.Name, detail.Reason)
	}
}
```

```text
invalid input: true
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
| [`RadicalInverse`](#radicalinverse) | Gives the mirrored-digit number of an index in any base that you pick. |
| [`RadicalInverseExact`](#radicalinverseexact) | Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. |
| [`VanDerCorput`](#vandercorput) | Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. |
| [`UnitFromU64`](#unitfromu64) | Turns a fixed-point whole number into a float below 1. |
| [`NthPrime`](#nthprime) | Tells you which prime number is at a given place in the list of primes. |
| [`HaltonPoint`](#haltonpoint) | Fills one point of a Halton sequence. |
| [`ScrambledRadicalInverse`](#scrambledradicalinverse) | Gives a mirrored-digit number whose digits you scrambled with a seed. |
| [`ScrambledHaltonPoint`](#scrambledhaltonpoint) | Fills one Halton point with scrambled digits. |
| [`LeapedHaltonPoint`](#leapedhaltonpoint) | Fills one Halton point, but it skips ahead by a fixed step. |
| [`PermutedRadicalInverse`](#permutedradicalinverse) | Gives the mirrored-digit number of an index in a prime base, after a full shuffle of the digits by a seed. |
| [`PermutedHaltonPoint`](#permutedhaltonpoint) | Fills one Halton point where each number has its own full digit shuffle. |
| [`SobolPointU64`](#sobolpointu64) | Fills one Sobol point as fixed-point whole numbers. |
| [`SobolPoint`](#sobolpoint) | Fills one Sobol point as floats. |
| [`InterlacedSobolPointU64`](#interlacedsobolpointu64) | Fills one interlaced Sobol point as fixed-point whole numbers. |
| [`InterlacedSobolPoint`](#interlacedsobolpoint) | Fills one interlaced Sobol point as floats. |
| [`NewSobolTable`](#newsoboltable) | Makes a table of direction numbers that you keep and reuse. |
| [`SobolPointU64With`](#sobolpointu64with) | Fills one Sobol point as fixed-point whole numbers, with a table that you made before. |
| [`SobolPointWith`](#sobolpointwith) | Fills one Sobol point as floats, with a table that you made before. |
| [`SobolPointsWith`](#sobolpointswith) | Fills a block of Sobol points in a row, with a table that you made before. |
| [`LatticePoint`](#latticepoint) | Gives one point of a lattice rule. |
| [`KorobovGenerator`](#korobovgenerator) | Makes a generating vector from one whole number. |
| [`ShiftedLatticePoint`](#shiftedlatticepoint) | Gives one point of a lattice rule that you moved by a fixed shift. |
| [`CbcGenerator`](#cbcgenerator) | Finds a good generating vector for a lattice rule, one number at a time. |
| [`LatticeCriterion`](#latticecriterion) | Tells how good a generating vector is for a lattice rule. |
| [`EmbeddedLatticePoint`](#embeddedlatticepoint) | Fills one point of a lattice sequence that you can extend by doubling the count of points. |
| [`EmbeddedLatticePointU64`](#embeddedlatticepointu64) | Fills one point of the extensible lattice sequence as whole numbers. |
| [`Mix64`](#mix64) | Turns a whole number into a very different whole number. |
| [`DimensionSeed`](#dimensionseed) | Makes a separate key for each dimension from one main key. |
| [`OwenScrambleU64`](#owenscrambleu64) | Scrambles a fixed-point number with Owen scrambling. |
| [`OwenVanDerCorput`](#owenvandercorput) | Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. |
| [`OwenSobolPoint`](#owensobolpoint) | Fills one Sobol point with Owen scrambling. |
| [`DigitalShiftSobolPoint`](#digitalshiftsobolpoint) | Fills one Sobol point with a random digital shift. |
| [`LmsSobolPointU64`](#lmssobolpointu64) | Fills one scrambled Sobol point as fixed-point whole numbers. |
| [`LmsSobolPoint`](#lmssobolpoint) | Fills one scrambled Sobol point as floats. |
| [`L2StarDiscrepancySquared`](#l2stardiscrepancysquared) | Tells you how uneven a set of points is, with the star measure. |
| [`WeightedL2StarDiscrepancySquared`](#weightedl2stardiscrepancysquared) | Tells how uneven a set of points is, with a weight for each dimension, from the corner at 0. |
| [`CenteredDiscrepancySquared`](#centereddiscrepancysquared) | Tells you how uneven a set of points is, with the centered measure. |
| [`WeightedCenteredDiscrepancySquared`](#weightedcentereddiscrepancysquared) | Tells how uneven a set of points is, with a weight for each dimension, from the centre of the cube. |
| [`SymmetricDiscrepancySquared`](#symmetricdiscrepancysquared) | Tells how uneven a set of points is, when the cube is treated as symmetric. |
| [`UnanchoredDiscrepancySquared`](#unanchoreddiscrepancysquared) | Tells how uneven a set of points is, with boxes that need not touch a corner. |
| [`WrapAroundDiscrepancySquared`](#wraparounddiscrepancysquared) | Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. |
| [`MixtureDiscrepancySquared`](#mixturediscrepancysquared) | Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. |
| [`StarDiscrepancy1d`](#stardiscrepancy1d) | Gives the star discrepancy of points on a line. |
| [`StarDiscrepancy2d`](#stardiscrepancy2d) | Gives the star discrepancy of points on a plane. |

Not in this language: `halton_points`, `hammersley_point`

These functions have no Go port yet. Use the Rust crate or the C library for them.

### `RadicalInverse`

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

- **Call:** `func RadicalInverse[T Float](n uint64, base uint32) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.RadicalInverse[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index | a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1). |
  | `base` | `uint32` | none (whole number) | the base of the digits | a whole number from 2 to 4294967295. |

- **Result:** Type: `(T, error)`. A float (`float32` or `float64`) from 0 up to, but not including, 1. Index 0 gives 0.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `base` is below 2. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  value, err := qmc.RadicalInverse[float64](6, 2)
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.375
  ```

- **Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### `RadicalInverseExact`

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

- **Call:** `func RadicalInverseExact(n uint64, base uint32) (num, den *big.Int, err error)`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index | a whole number from 0 to 18446744073709551615. |
  | `base` | `uint32` | none (whole number) | the base of the digits | a whole number from 2 to 4294967295. |

- **Result:** Type: `(num, den *big.Int, err error)`. A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `base` is below 2. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  num, den, err := qmc.RadicalInverseExact(6, 3)
  if err != nil {
  	panic(err)
  }
  fmt.Println(num, den)
  ```

  ```text
  2 9
  ```

- **Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### `VanDerCorput`

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

- **Call:** `func VanDerCorput[T Float](n uint64) T`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.VanDerCorput[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index | a whole number from 0 to 18446744073709551615. |

- **Result:** Type: `T`. A float (`float32` or `float64`) from 0 up to, but not including, 1.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```go
  fmt.Println(qmc.VanDerCorput[float64](6))
  ```

  ```text
  0.375
  ```

- **Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### `UnitFromU64`

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

- **Call:** `func UnitFromU64[T Float](x uint64) T`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.UnitFromU64[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `uint64` | none (whole number) | a fixed-point number | a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64. |

- **Result:** Type: `T`. A float (`float32` or `float64`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```go
  fmt.Println(qmc.UnitFromU64[float64](1 << 63))
  ```

  ```text
  0.5
  ```

- **Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

### `NthPrime`

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

- **Call:** `func NthPrime(j int) (uint32, error)`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `j` | `int` | none (whole number) | place in the list | counted from 0, a whole number from 0 to 999. |

- **Result:** Type: `(uint32, error)`. A prime number. Place 0 gives 2 and place 999 gives 7919.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `j` is 1000 or more. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  prime, err := qmc.NthPrime(3)
  if err != nil {
  	panic(err)
  }
  fmt.Println(prime)
  ```

  ```text
  7
  ```

- **Method:** It reads the number from a fixed table of the first 1000 primes.

### `HaltonPoint`

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

- **Call:** `func HaltonPoint[T Float](n uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.HaltonPoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | `[]T` | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** Type: `error`. The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 3)
  if err := qmc.HaltonPoint(5, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.625 0.7777777777777777 0.039999999999999994]
  ```

- **Method:** It takes the radical inverse of the index in the prime base of each place.

### `ScrambledRadicalInverse`

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

- **Call:** `func ScrambledRadicalInverse[T Float](n uint64, base uint32, seed uint64) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.ScrambledRadicalInverse[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index | a whole number from 0 to 18446744073709551615. |
  | `base` | `uint32` | none (whole number) | a prime number from 2 to 7919. It must be one of the first 1000 primes | none beyond the type |
  | `seed` | `uint64` | none (whole number) | the key | any whole number from 0 to 18446744073709551615. |

- **Result:** Type: `(T, error)`. A float (`float32` or `float64`) from 0 up to, but not including, 1. Index 0 does not always give 0.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `base` is not one of the first 1000 primes. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  value, err := qmc.ScrambledRadicalInverse[float64](5, 3, 42)
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.8261569444167128
  ```

- **Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### `ScrambledHaltonPoint`

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

- **Call:** `func ScrambledHaltonPoint[T Float](n, seed uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.ScrambledHaltonPoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | `uint64` | none (whole number) | the key | any whole number from 0 to 18446744073709551615. |
  | `out` | `[]T` | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** Type: `error`. One float (`float32` or `float64`) for each dimension, each from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 2)
  if err := qmc.ScrambledHaltonPoint(5, 42, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.6725459585211794 0.8466541897583731]
  ```

- **Method:** It scrambles each number with its own key from `DimensionSeed`.

### `LeapedHaltonPoint`

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

- **Call:** `func LeapedHaltonPoint[T Float](n, leap uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.LeapedHaltonPoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number. The product of `n` and `leap` must not pass 18446744073709551615. |
  | `leap` | `uint64` | none (whole number) | the step | a whole number from 1 to 18446744073709551615. |
  | `out` | `[]T` | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** Type: `error`. The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 2)
  if err := qmc.LeapedHaltonPoint(5, 3, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.9375 0.25925925925925924]
  ```

- **Method:** It multiplies the index by the step and takes the Halton point at that index.

### `PermutedRadicalInverse`

**In plain words:** Gives the mirrored-digit number of an index in a prime base, after a full shuffle of the digits by a seed. Use it when a simple scramble is not enough.

- **Call:** `func PermutedRadicalInverse[T Float](n uint64, base uint32, seed uint64) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.PermutedRadicalInverse[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index | a whole number from 0 to 18446744073709551615. |
  | `base` | `uint32` | none (whole number) | a prime base. It must be one of the first 54 primes (2 to 251) | none beyond the type |
  | `seed` | `uint64` | none (whole number) | the key of the shuffle | a whole number from 0 to 18446744073709551615. |

- **Result:** Type: `(T, error)`. A float from 0 up to, but not including, 1. The leading zero digits of the index are shuffled too.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `base` is not one of the first 54 primes. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  value, err := qmc.PermutedRadicalInverse[float64](5, 3, 42)
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.4203549168667342
  ```

- **Method:** It shuffles the digit values at each digit place with a permutation made from the seed, and then sums the digits over powers of the base.

### `PermutedHaltonPoint`

**In plain words:** Fills one Halton point where each number has its own full digit shuffle. Use it when you want a strongly scrambled Halton point.

- **Call:** `func PermutedHaltonPoint[T Float](n, seed uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.PermutedHaltonPoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | `uint64` | none (whole number) | the key of the shuffle | a whole number from 0 to 18446744073709551615. |
  | `out` | `[]T` | none | the list that receives the point. Its length is from 1 to 54 | none beyond the type |

- **Result:** Type: `error`. One float for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `out` is empty or longer than 54. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 2)
  if err := qmc.PermutedHaltonPoint(5, 42, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.9405376324566481 0.14313704987179057]
  ```

- **Method:** Number `j` is the permuted radical inverse in the base of the prime number `j`, with the seed made by `DimensionSeed`.

### `SobolPointU64`

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

- **Call:** `func SobolPointU64(n uint64, out []uint64) error`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | `[]uint64` | 2^-64 | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** Type: `error`. One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]uint64, 3)
  if err := qmc.SobolPointU64(5, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [11529215046068469760 2305843009213693952 6917529027641081856]
  ```

- **Method:** It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.

### `SobolPoint`

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

- **Call:** `func SobolPoint[T Float](n uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.SobolPoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | `[]T` | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** Type: `error`. One float (`float32` or `float64`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 3)
  if err := qmc.SobolPoint(5, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.625 0.125 0.375]
  ```

- **Method:** It makes the fixed-point point and cuts it to the float type.

### `InterlacedSobolPointU64`

**In plain words:** Fills one interlaced Sobol point as fixed-point whole numbers. Use it for higher-order integration rules.

- **Call:** `func InterlacedSobolPointU64(n uint64, alpha uint32, out []uint64) error`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `alpha` | `uint32` | none (whole number) | the interlacing factor | a whole number from 1 to 4. |
  | `out` | `[]uint64` | 2^-64 | the list that receives the point. It is not empty | and its length times `alpha` is at most 1000. |

- **Result:** Type: `error`. One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64. With `alpha` 1 the result is the same as `SobolPointU64`.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `alpha` is not from 1 to 4, or `out` is empty, or its length times `alpha` is above 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]uint64, 2)
  if err := qmc.InterlacedSobolPointU64(5, 2, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [10088063165309911040 4323455642275676160]
  ```

- **Method:** It takes `alpha` Sobol numbers for each place and interleaves their top bits.

### `InterlacedSobolPoint`

**In plain words:** Fills one interlaced Sobol point as floats. Use it for higher-order integration rules.

- **Call:** `func InterlacedSobolPoint[T Float](n uint64, alpha uint32, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.InterlacedSobolPoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `alpha` | `uint32` | none (whole number) | the interlacing factor | a whole number from 1 to 4. |
  | `out` | `[]T` | none | the list that receives the point. It is not empty | and its length times `alpha` is at most 1000. |

- **Result:** Type: `error`. One float for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `alpha` is not from 1 to 4, or `out` is empty, or its length times `alpha` is above 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 2)
  if err := qmc.InterlacedSobolPoint(5, 2, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.546875 0.234375]
  ```

- **Method:** It makes the interlaced fixed-point point and cuts it to the float type.

### `NewSobolTable`

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

- **Call:** `func NewSobolTable[T Float](dim int) (*SobolTable[T], error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.NewSobolTable[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `int` | none (whole number) | the count of active dimensions | a whole number from 1 to 1000. |

- **Result:** Type: `(*SobolTable[T], error)`. A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `dim` is 0, or above 1000. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  table, err := qmc.NewSobolTable[float64](3)
  if err != nil {
  	panic(err)
  }
  out := make([]uint64, 3)
  if err := qmc.SobolPointU64With(table, 5, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [11529215046068469760 2305843009213693952 6917529027641081856]
  ```

- **Method:** It computes the direction numbers once and stores them in an array.

### `SobolPointU64With`

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

- **Call:** `func SobolPointU64With[T Float](table *SobolTable[T], n uint64, out []uint64) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.SobolPointU64With[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `*SobolTable[T]` | none | a table from `NewSobolTable` | none beyond the type |
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | `[]uint64` | 2^-64 | the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point | none beyond the type |

- **Result:** Type: `error`. One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `out` is empty or longer than the active dimension of the table. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  table, err := qmc.NewSobolTable[float64](3)
  if err != nil {
  	panic(err)
  }
  out := make([]uint64, 2)
  if err := qmc.SobolPointU64With(table, 6, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [6917529027641081856 6917529027641081856]
  ```

- **Method:** It combines the stored direction numbers with the exclusive-or operation.

### `SobolPointWith`

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

- **Call:** `func SobolPointWith[T Float](table *SobolTable[T], n uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.SobolPointWith[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `*SobolTable[T]` | none | a table from `NewSobolTable` | none beyond the type |
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `out` | `[]T` | none | the list that receives the point. Its length is from 1 to the active dimension of the table | none beyond the type |

- **Result:** Type: `error`. One float (`float32` or `float64`) for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `out` is empty or longer than the active dimension of the table. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  table, err := qmc.NewSobolTable[float64](3)
  if err != nil {
  	panic(err)
  }
  out := make([]float64, 3)
  if err := qmc.SobolPointWith(table, 5, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.625 0.125 0.375]
  ```

- **Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### `SobolPointsWith`

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

- **Call:** `func SobolPointsWith[T Float](table *SobolTable[T], start uint64, count int, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.SobolPointsWith[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `*SobolTable[T]` | none | a table from `NewSobolTable` | none beyond the type |
  | `start` | `uint64` | none (whole number) | index of the first point | a whole number. The index of the last point must not pass 18446744073709551615. |
  | `count` | `int` | none (whole number) | how many points to make | a whole number. |
  | `out` | `[]T` | none | the list that receives the points | one point after another. Its length must be `count` times the active dimension of the table. |

- **Result:** Type: `error`. The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  table, err := qmc.NewSobolTable[float64](3)
  if err != nil {
  	panic(err)
  }
  out := make([]float64, 6)
  if err := qmc.SobolPointsWith(table, 0, 2, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0 0 0 0.5 0.5 0.5]
  ```

- **Method:** It makes each point from the stored numbers and cuts it to the float type.

### `LatticePoint`

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

- **Call:** `func LatticePoint[T Float](n, nPoints uint64, generator []uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.LatticePoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points. |
  | `nPoints` | `uint64` | none (whole number) | the count of points in the rule | a whole number from 1 to 18446744073709551615. |
  | `generator` | `[]uint64` | none (whole number) | the generating vector | a list of whole numbers. Its length must equal the length of `out`. |
  | `out` | `[]T` | none | the list that receives the point. It must not be empty | none beyond the type |

- **Result:** Type: `error`. One number for each dimension, each from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `n_points` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 2)
  if err := qmc.LatticePoint(3, 8, []uint64{1, 3}, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.375 0.125]
  ```

- **Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### `KorobovGenerator`

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

- **Call:** `func KorobovGenerator(a, nPoints uint64, out []uint64) error`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `uint64` | none (whole number) | the base number | a whole number from 0 to 18446744073709551615. |
  | `nPoints` | `uint64` | none (whole number) | the count of points in the rule | a whole number from 1 to 18446744073709551615. |
  | `out` | `[]uint64` | none (whole numbers) | the list that receives the vector. Its length is the dimension | none beyond the type |

- **Result:** Type: `error`. The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `n_points` is 0. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]uint64, 4)
  if err := qmc.KorobovGenerator(3, 8, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [1 3 1 3]
  ```

- **Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### `ShiftedLatticePoint`

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

- **Call:** `func ShiftedLatticePoint[T Float](n, nPoints uint64, generator []uint64, shift, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.ShiftedLatticePoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | any whole number from 0 to 18446744073709551615. |
  | `nPoints` | `uint64` | none (whole number) | the count of points in the rule | a whole number from 1 to 18446744073709551615. |
  | `generator` | `[]uint64` | none (whole number) | the generating vector | a list of whole numbers. Its length must equal the length of `out`. |
  | `shift` | `[]T` | none | the shifts | a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out`. |
  | `out` | `[]T` | none | the list that receives the point. It must not be empty | none beyond the type |

- **Result:** Type: `error`. One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `n_points` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 2)
  if err := qmc.ShiftedLatticePoint(3, 8, []uint64{1, 3}, []float64{0.5, 0.25}, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.875 0.375]
  ```

- **Method:** It takes the lattice point, adds the shift and drops the whole part.

### `CbcGenerator`

**In plain words:** Finds a good generating vector for a lattice rule, one number at a time. Use it when you need a lattice rule that fits your weights.

- **Call:** `func CbcGenerator[T Float](nPoints uint64, weights []T, out []uint64, work []T) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.CbcGenerator[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nPoints` | `uint64` | none (whole number) | the count of points of the lattice | a whole number from 2 to 1048576 (2 to the power 20). |
  | `weights` | `[]T` | none | one number for each dimension | from 1 to 1000 numbers. Each is finite and not below 0. A larger weight makes that dimension more important. |
  | `out` | `[]uint64` | none (whole numbers) | the list that receives the generating vector. It has the same length as `weights` | none beyond the type |
  | `work` | `[]T` | none | a scratch list of floats. Its length is `n_points` | none beyond the type |

- **Result:** Type: `(T, error)`. `out` holds the generating vector. The first number is 1. The function also gives the error measure of the lattice (a number without a unit). A smaller value is better.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `n_points` is below 2 or above 1048576, or there are no weights, or more than 1000, or a weight is below 0 or not finite, or `out` and `work` have a wrong length. The lists stay as they were. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]uint64, 2)
  work := make([]float64, 16)
  criterion, err := qmc.CbcGenerator(16, []float64{1, 1}, out, work)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out, criterion)
  ```

  ```text
  [1 7] 0.039825439453125
  ```

- **Method:** It is the component-by-component search: for each new number it keeps the smallest candidate that gives the lowest squared error measure.

### `LatticeCriterion`

**In plain words:** Tells how good a generating vector is for a lattice rule. Use it to compare two vectors.

- **Call:** `func LatticeCriterion[T Float](nPoints uint64, generator []uint64, weights []T) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.LatticeCriterion[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nPoints` | `uint64` | none (whole number) | the count of points of the lattice | a whole number from 2 to 1048576. |
  | `generator` | `[]uint64` | none (whole number) | the generating vector | from 1 to 1000 whole numbers from 0 to 18446744073709551615. |
  | `weights` | `[]T` | none | one number for each dimension. Each is finite and not below 0. Its length is the length of `generator` | none beyond the type |

- **Result:** Type: `(T, error)`. The squared error measure of the lattice, a number without a unit. A smaller value is better.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `n_points` is below 2 or above 1048576, or `generator` is empty or longer than 1000, or a weight is below 0 or not finite, or the lengths differ. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  value, err := qmc.LatticeCriterion(16, []uint64{1, 7}, []float64{1, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.039825439453125
  ```

- **Method:** It sums, over all points, the product over the dimensions of one plus the weight times a polynomial of the point, then divides by the count of points and subtracts 1.

### `EmbeddedLatticePoint`

**In plain words:** Fills one point of a lattice sequence that you can extend by doubling the count of points. Use it when you do not know the final count of points.

- **Call:** `func EmbeddedLatticePoint[T Float](i uint64, mMax uint32, generator []uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.EmbeddedLatticePoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `mMax` | `uint32` | none (whole number) | the power of 2 that sets the largest count of points | a whole number from 1 to 63. |
  | `generator` | `[]uint64` | none (whole number) | the generating vector | one whole number for each place of `out`. |
  | `out` | `[]T` | none | the list that receives the point. It is not empty and has the same length as `generator` | none beyond the type |

- **Result:** Type: `error`. One float for each place of `out`, each from 0 up to, but not including, 1. The points repeat after 2 to the power `m_max`.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `m_max` is not from 1 to 63, or `out` is empty, or `generator` and `out` have different lengths. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 2)
  if err := qmc.EmbeddedLatticePoint(3, 4, []uint64{1, 7}, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.75 0.25]
  ```

- **Method:** It reverses the lowest `m_max` bits of the index, multiplies by each generator number modulo 2 to the power `m_max`, and divides.

### `EmbeddedLatticePointU64`

**In plain words:** Fills one point of the extensible lattice sequence as whole numbers. Use it when you want the exact numerators.

- **Call:** `func EmbeddedLatticePointU64(i uint64, mMax uint32, generator, out []uint64) error`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `mMax` | `uint32` | none (whole number) | the power of 2 that sets the largest count of points | a whole number from 1 to 63. |
  | `generator` | `[]uint64` | none (whole number) | the generating vector | one whole number for each place of `out`. |
  | `out` | `[]uint64` | 2^-m_max | the list that receives the point. It is not empty and has the same length as `generator` | none beyond the type |

- **Result:** Type: `error`. One whole number for each place of `out`. Each stands for `x` divided by 2 to the power `m_max`.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `m_max` is not from 1 to 63, or `out` is empty, or `generator` and `out` have different lengths. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]uint64, 2)
  if err := qmc.EmbeddedLatticePointU64(3, 4, []uint64{1, 7}, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [12 4]
  ```

- **Method:** It gives the numerators of the points of `EmbeddedLatticePoint`, with whole numbers only.

### `Mix64`

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

- **Call:** `func Mix64(x uint64) uint64`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `uint64` | none (whole number) | any whole number from 0 to 18446744073709551615 | none beyond the type |

- **Result:** Type: `uint64`. A whole number from 0 to 18446744073709551615. The same input always gives the same result.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```go
  fmt.Println(qmc.Mix64(1))
  ```

  ```text
  10451216379200822465
  ```

- **Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### `DimensionSeed`

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

- **Call:** `func DimensionSeed(seed uint64, j int) uint64`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `seed` | `uint64` | none (whole number) | the main key | any whole number from 0 to 18446744073709551615. |
  | `j` | `int` | none (whole number) | the place of the dimension | counted from 0. Any whole number that fits the type `usize`. |

- **Result:** Type: `uint64`. A whole number from 0 to 18446744073709551615.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```go
  fmt.Println(qmc.DimensionSeed(42, 3))
  ```

  ```text
  10247000711120590919
  ```

- **Method:** It mixes the main key with the mixed place number.

### `OwenScrambleU64`

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

- **Call:** `func OwenScrambleU64(x, seed uint64) uint64`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `uint64` | none (whole number) | a fixed-point number | any whole number from 0 to 18446744073709551615. |
  | `seed` | `uint64` | none (whole number) | the key | any whole number from 0 to 18446744073709551615. |

- **Result:** Type: `uint64`. A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```go
  fmt.Println(qmc.OwenScrambleU64(1<<63, 42))
  ```

  ```text
  9460108544052354054
  ```

- **Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### `OwenVanDerCorput`

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

- **Call:** `func OwenVanDerCorput[T Float](n, seed uint64) T`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.OwenVanDerCorput[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index | a whole number from 0 to 18446744073709551615. |
  | `seed` | `uint64` | none (whole number) | the key | any whole number from 0 to 18446744073709551615. |

- **Result:** Type: `T`. A float (`float32` or `float64`) from 0 up to, but not including, 1.
- **Errors:**
  - None. This function cannot fail.
- **Example:**

  ```go
  fmt.Println(qmc.OwenVanDerCorput[float64](5, 42))
  ```

  ```text
  0.647769116199957
  ```

- **Method:** It mirrors the bits of the index, scrambles them with `OwenScrambleU64` and cuts the result.

### `OwenSobolPoint`

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

- **Call:** `func OwenSobolPoint[T Float](n, seed uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.OwenSobolPoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | `uint64` | none (whole number) | the key | any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set. |
  | `out` | `[]T` | none | the list that receives the point. Its length is the dimension | from 1 to 1000. |

- **Result:** Type: `error`. One float (`float32` or `float64`) for each dimension, each from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): The length of `out` is 0 or above 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 3)
  if err := qmc.OwenSobolPoint(5, 42, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.2611369196839805 0.4799621676976476 0.935005526001998]
  ```

- **Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `DimensionSeed`.

### `DigitalShiftSobolPoint`

**In plain words:** Fills one Sobol point with a random digital shift. Use it to make many different but equally even Sobol sets.

- **Call:** `func DigitalShiftSobolPoint[T Float](n, seed uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.DigitalShiftSobolPoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | `uint64` | none (whole number) | the key of the shift | a whole number from 0 to 18446744073709551615. |
  | `out` | `[]T` | none | the list that receives the point. Its length is from 1 to 1000 | none beyond the type |

- **Result:** Type: `error`. One float for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `out` is empty or longer than 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 3)
  if err := qmc.DigitalShiftSobolPoint(5, 42, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.5295641188100598 0.9484871179702334 0.6956197887973423]
  ```

- **Method:** It combines each Sobol number with a mixed key of the seed by the exclusive-or operation.

### `LmsSobolPointU64`

**In plain words:** Fills one scrambled Sobol point as fixed-point whole numbers. Use it for a linear matrix scramble with exact bits.

- **Call:** `func LmsSobolPointU64(n, seed uint64, out []uint64) error`
- **Single precision:** None. This function uses whole numbers, so it has one form.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | `uint64` | none (whole number) | the key of the scramble | a whole number from 0 to 18446744073709551615. |
  | `out` | `[]uint64` | 2^-64 | the list that receives the point. Its length is from 1 to 1000 | none beyond the type |

- **Result:** Type: `error`. One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `out` is empty or longer than 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]uint64, 3)
  if err := qmc.LmsSobolPointU64(5, 42, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [13384033559307240174 16235933655682346099 10214552960507066015]
  ```

- **Method:** It multiplies the bits of each Sobol number by a lower-triangular bit matrix made from the seed, and then applies a digital shift.

### `LmsSobolPoint`

**In plain words:** Fills one scrambled Sobol point as floats. Use it for a linear matrix scramble.

- **Call:** `func LmsSobolPoint[T Float](n, seed uint64, out []T) error`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.LmsSobolPoint[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint64` | none (whole number) | index of the point | a whole number from 0 to 18446744073709551615. |
  | `seed` | `uint64` | none (whole number) | the key of the scramble | a whole number from 0 to 18446744073709551615. |
  | `out` | `[]T` | none | the list that receives the point. Its length is from 1 to 1000 | none beyond the type |

- **Result:** Type: `error`. One float for each place of `out`, each from 0 up to, but not including, 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `out` is empty or longer than 1000. The list stays as it was. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  out := make([]float64, 3)
  if err := qmc.LmsSobolPoint(5, 42, out); err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0.7255499130809904 0.8801517270910658 0.5537320255375]
  ```

- **Method:** It makes the fixed-point point of `LmsSobolPointU64` and cuts it to the float type.

### `L2StarDiscrepancySquared`

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

- **Call:** `func L2StarDiscrepancySquared[T Float](points []T, dim int) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.L2StarDiscrepancySquared[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | a list of floats | one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`. |
  | `dim` | `int` | none (whole number) | the count of numbers in one point | a whole number of 1 or more. |

- **Result:** Type: `(T, error)`. A float that is 0 or more. It is the square of the discrepancy.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.25, 0.75, 0.75, 0.25}
  value, err := qmc.L2StarDiscrepancySquared(points, 2)
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.031032986111111105
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `WeightedL2StarDiscrepancySquared`

**In plain words:** Tells how uneven a set of points is, with a weight for each dimension, from the corner at 0. Use it when some dimensions matter more than others.

- **Call:** `func WeightedL2StarDiscrepancySquared[T Float](points []T, dim int, weights []T) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.WeightedL2StarDiscrepancySquared[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | the points | one point after another. Its length is a multiple of `dim`. Each number is from 0 to 1. |
  | `dim` | `int` | none (whole number) | the count of numbers in one point | from 1 to 1000. |
  | `weights` | `[]T` | none | one number for each dimension. Each is finite and not below 0 | none beyond the type |

- **Result:** Type: `(T, error)`. The squared weighted discrepancy, a number without a unit. A small negative value can occur because of rounding.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `dim` is 0, or `points` is empty or has a wrong length, or a coordinate is not from 0 to 1, or `weights` has a length other than `dim`, or a weight is below 0 or not finite. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.25, 0.75, 0.75, 0.25}
  value, err := qmc.WeightedL2StarDiscrepancySquared(points, 2, []float64{1, 0.5})
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.04676649305555558
  ```

- **Method:** It uses the closed formula of Warnock with a product weight for each dimension.

### `CenteredDiscrepancySquared`

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

- **Call:** `func CenteredDiscrepancySquared[T Float](points []T, dim int) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.CenteredDiscrepancySquared[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | a list of floats | one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`. |
  | `dim` | `int` | none (whole number) | the count of numbers in one point | a whole number of 1 or more. |

- **Result:** Type: `(T, error)`. A float that is 0 or more. It is the square of the discrepancy.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.25, 0.75, 0.75, 0.25}
  value, err := qmc.CenteredDiscrepancySquared(points, 2)
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.06228298611111094
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `WeightedCenteredDiscrepancySquared`

**In plain words:** Tells how uneven a set of points is, with a weight for each dimension, from the centre of the cube. Use it when some dimensions matter more than others.

- **Call:** `func WeightedCenteredDiscrepancySquared[T Float](points []T, dim int, weights []T) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.WeightedCenteredDiscrepancySquared[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | the points | one point after another. Its length is a multiple of `dim`. Each number is from 0 to 1. |
  | `dim` | `int` | none (whole number) | the count of numbers in one point | from 1 to 1000. |
  | `weights` | `[]T` | none | one number for each dimension. Each is finite and not below 0 | none beyond the type |

- **Result:** Type: `(T, error)`. The squared weighted centered discrepancy, a number without a unit. A small negative value can occur because of rounding.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `dim` is 0, or `points` is empty or has a wrong length, or a coordinate is not from 0 to 1, or `weights` has a length other than `dim`, or a weight is below 0 or not finite. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.25, 0.75, 0.75, 0.25}
  value, err := qmc.WeightedCenteredDiscrepancySquared(points, 2, []float64{1, 0.5})
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.04155815972222232
  ```

- **Method:** It uses the closed formula of the centered L2 discrepancy with a product weight for each dimension.

### `SymmetricDiscrepancySquared`

**In plain words:** Tells how uneven a set of points is, when the cube is treated as symmetric. Use it as a second opinion next to the other discrepancies.

- **Call:** `func SymmetricDiscrepancySquared[T Float](points []T, dim int) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.SymmetricDiscrepancySquared[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | the points | one point after another. Its length is a multiple of `dim`. Each number is from 0 to 1. |
  | `dim` | `int` | none (whole number) | the count of numbers in one point | from 1 to 1000. |

- **Result:** Type: `(T, error)`. The squared symmetric discrepancy, a number without a unit. A small negative value can occur because of rounding.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `dim` is 0, or `points` is empty or has a wrong length, or a coordinate is not from 0 to 1. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.25, 0.75, 0.75, 0.25}
  value, err := qmc.SymmetricDiscrepancySquared(points, 2)
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.4965277777777777
  ```

- **Method:** It uses the closed formula of the symmetric L2 discrepancy, a double sum over all pairs of points.

### `UnanchoredDiscrepancySquared`

**In plain words:** Tells how uneven a set of points is, with boxes that need not touch a corner. Use it as a second opinion next to the other discrepancies.

- **Call:** `func UnanchoredDiscrepancySquared[T Float](points []T, dim int) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.UnanchoredDiscrepancySquared[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | the points | one point after another. Its length is a multiple of `dim`. Each number is from 0 to 1. |
  | `dim` | `int` | none (whole number) | the count of numbers in one point | from 1 to 1000. |

- **Result:** Type: `(T, error)`. The squared unanchored discrepancy, a number without a unit. A small negative value can occur because of rounding.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `dim` is 0, or `points` is empty or has a wrong length, or a coordinate is not from 0 to 1. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.25, 0.75, 0.75, 0.25}
  value, err := qmc.UnanchoredDiscrepancySquared(points, 2)
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.008897569444444444
  ```

- **Method:** It uses the closed formula of the unanchored L2 discrepancy, a double sum over all pairs of points.

### `WrapAroundDiscrepancySquared`

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

- **Call:** `func WrapAroundDiscrepancySquared[T Float](points []T, dim int) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.WrapAroundDiscrepancySquared[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | a list of floats | one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`. |
  | `dim` | `int` | none (whole number) | the count of numbers in one point | a whole number of 1 or more. |

- **Result:** Type: `(T, error)`. A float that is 0 or more. It is the square of the discrepancy.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.25, 0.75, 0.75, 0.25}
  value, err := qmc.WrapAroundDiscrepancySquared(points, 2)
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.12847222222222232
  ```

- **Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### `MixtureDiscrepancySquared`

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

- **Call:** `func MixtureDiscrepancySquared[T Float](points []T, dim int) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.MixtureDiscrepancySquared[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | a list of floats | one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`. |
  | `dim` | `int` | none (whole number) | the count of numbers in one point | a whole number of 1 or more. |

- **Result:** Type: `(T, error)`. A float that is 0 or more. It is the square of the discrepancy.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.25, 0.75, 0.75, 0.25}
  value, err := qmc.MixtureDiscrepancySquared(points, 2)
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.11626519097222188
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `StarDiscrepancy1d`

**In plain words:** Gives the star discrepancy of points on a line. This is the discrepancy itself, not its square. Use it for a quick check of one-dimensional points.

- **Call:** `func StarDiscrepancy1d[T Float](points, work []T) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.StarDiscrepancy1d[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | the points on a line | from 1 up. Each number is from 0 to 1. |
  | `work` | `[]T` | none | a scratch list of floats. It has at least as many places as `points` | none beyond the type |

- **Result:** Type: `(T, error)`. The star discrepancy, a number without a unit, from 0 to 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `points` is empty, or a coordinate is not from 0 to 1, or `work` is too short. The lists stay as they were. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.2, 0.5, 0.9}
  value, err := qmc.StarDiscrepancy1d(points, make([]float64, 3))
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.2333333333333333
  ```

- **Method:** It sorts a copy of the points and takes the largest gap from the ideal places `(2i - 1) / (2n)`, plus `1 / (2n)`.

### `StarDiscrepancy2d`

**In plain words:** Gives the star discrepancy of points on a plane. This is the discrepancy itself, not its square. Use it for a check of two-dimensional points.

- **Call:** `func StarDiscrepancy2d[T Float](points, work []T) (T, error)`
- **Single precision:** The type `T` can be `float32` or `float64`. Pass `float32` slices, or write `qmc.StarDiscrepancy2d[float32](...)`. The result then has the type `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `[]T` | none | the points as pairs `x | y`, one pair after another. Its length is even and not 0. Each number is from 0 to 1. |
  | `work` | `[]T` | none | a scratch list of floats. Its length is at least the length of `points` | none beyond the type |

- **Result:** Type: `(T, error)`. The star discrepancy, a number without a unit, from 0 to 1.
- **Errors:**
  - `ErrInvalidInput` (type `*InvalidInputError`): `points` is empty or has an odd length, or a coordinate is not from 0 to 1, or `work` is too short. The lists stay as they were. Correct the input that the field `Name` gives. The field `Reason` tells what is wrong.
  - `ErrLengthMismatch` (type `*LengthMismatchError`): a slice has the wrong length. Make the slice as long as `Expected` says. `Got` is the length that you gave. Test with `errors.Is(err, qmc.ErrLengthMismatch)` or `errors.As`.
  - Test with `errors.Is(err, qmc.ErrInvalidInput)`, or read the fields with `errors.As(err, &detail)` where `detail` is a `*qmc.InvalidInputError`.
- **Example:**

  ```go
  points := []float64{0.25, 0.75, 0.75, 0.25}
  value, err := qmc.StarDiscrepancy2d(points, make([]float64, 4))
  if err != nil {
  	panic(err)
  }
  fmt.Println(value)
  ```

  ```text
  0.5625
  ```

- **Method:** It tests every box that the coordinates of the points define, and takes the largest difference between the box volume and the share of points in it.

## Errors

A function that can fail returns an `error` as its last value. Always test it before you use the other results.

- `ErrInvalidInput` is the sentinel value for an input outside its domain. Test it with `errors.Is(err, qmc.ErrInvalidInput)`.
- `ErrLengthMismatch` is the sentinel value for a slice with a wrong length. Test it with `errors.Is(err, qmc.ErrLengthMismatch)`.
- `*InvalidInputError` has the fields `Name` (the input) and `Reason` (what is wrong). Read them with `errors.As`.
- `*LengthMismatchError` has the fields `Name`, `Expected` and `Got`. Read them with `errors.As`.
- The text of an error is `invalid input {name}: {reason}` or `length of {name} is {got}, it must be {expected}`.
- When a function fails, it does not change its output slices.

## Number types

- **`float32` and `float64`:** The generic functions take the type set `Float` (`~float32 | ~float64`), which includes named types. Pick the type with a typed slice, or write `qmc.VanDerCorput[float32](n)`.
- **`uint64`:** indexes, seeds, counts of points and generating vectors.
- **`uint32`:** bases, the interlacing factor `alpha` and `mMax`.
- **`int`:** dimensions and lengths. `MaxDimension` is 1000.
- **Fixed-point `uint64`:** a whole number `x` stands for `x` divided by 2 to the power 64.
- **`*big.Int`:** the numerator and denominator that `RadicalInverseExact` returns. The caller owns them.
- **Point arrays** are row-major: point `i` is `points[i*dim:(i+1)*dim]`.
- **Units:** all quantities have no unit. Coordinates are in 0 up to, but not including, 1. Discrepancy functions accept coordinates in 0 to 1. A function whose name ends in `Squared` returns the square. `Version` holds the version of the Rust crate that the package ports.

## Accuracy

The Rust code was compared with reference values from separate programs. Point and integer results come from exact whole-number fractions, and they agree bit for bit. Discrepancy results were compared with decimal values with 50 digits. The report has 27980 rows for 43 function-and-type pairs. The largest error is 147.8 units of the machine epsilon times the scale of the value. It is the `wrap_around_discrepancy_squared` discrepancy in `f64`. These numbers describe the tested rows only. They are not a bound for other inputs.

The Go tests replay the same rows. Points with zero tolerance agree bit for bit. Other results stay inside the tolerance of each row. Go arithmetic can differ from Rust in the last bits.

Not in this language: `batch_kernel`, `l2_star_discrepancy_squared_batch`, `centered_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`.

The discrepancy batch functions and `batch_kernel` are in the Rust library only.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-qmc/blob/main/CHANGELOG.md).

- **Unreleased:** The Go module is in this repository. It is in no package registry, and `go get` does not work yet. Build it from a checkout (see Install).
- **0.1.1 (module version, no release tag yet):** Halton, Sobol, lattice and Owen-scrambled point functions. Radical inverses. Squared discrepancies and star discrepancies. The error types `InvalidInputError` and `LengthMismatchError`. The functions have the same names and results as the Rust crate `ricemath-qmc` 0.1.1.

## Help

If a function fails or a page is wrong, open an issue at [the issues page](https://github.com/ricemath/ricemath-qmc/issues).

## Technical notes

The module path is `ricemath.com/qmc`. A release tag will have the form `go/vX.Y.Z`. Version v0 makes no promise of stability. The Sobol directions are the own numbers of this library, in natural index order. They are not the numbers of Joe and Kuo, and the quality in high dimensions is not tuned. Affine Halton scrambling supports the first 1000 primes. The full digit permutations support the first 54 primes.

### Rust and Go names

| Rust function | Go function |
|---|---|
| `weighted_l2_star_discrepancy_squared` | `WeightedL2StarDiscrepancySquared` |
| `weighted_centered_discrepancy_squared` | `WeightedCenteredDiscrepancySquared` |
| `symmetric_discrepancy_squared` | `SymmetricDiscrepancySquared` |
| `unanchored_discrepancy_squared` | `UnanchoredDiscrepancySquared` |
| `l2_star_discrepancy_squared` | `L2StarDiscrepancySquared` |
| `centered_discrepancy_squared` | `CenteredDiscrepancySquared` |
| `star_discrepancy_1d` | `StarDiscrepancy1d` |
| `star_discrepancy_2d` | `StarDiscrepancy2d` |
| `wrap_around_discrepancy_squared` | `WrapAroundDiscrepancySquared` |
| `mixture_discrepancy_squared` | `MixtureDiscrepancySquared` |
| `nth_prime` | `NthPrime` |
| `halton_point` | `HaltonPoint` |
| `mix64` | `Mix64` |
| `dimension_seed` | `DimensionSeed` |
| `lattice_point` | `LatticePoint` |
| `korobov_generator` | `KorobovGenerator` |
| `shifted_lattice_point` | `ShiftedLatticePoint` |
| `cbc_generator` | `CbcGenerator` |
| `lattice_criterion` | `LatticeCriterion` |
| `embedded_lattice_point` | `EmbeddedLatticePoint` |
| `embedded_lattice_point_u64` | `EmbeddedLatticePointU64` |
| `owen_scramble_u64` | `OwenScrambleU64` |
| `owen_van_der_corput` | `OwenVanDerCorput` |
| `owen_sobol_point` | `OwenSobolPoint` |
| `digital_shift_sobol_point` | `DigitalShiftSobolPoint` |
| `lms_sobol_point_u64` | `LmsSobolPointU64` |
| `lms_sobol_point` | `LmsSobolPoint` |
| `scrambled_radical_inverse` | `ScrambledRadicalInverse` |
| `scrambled_halton_point` | `ScrambledHaltonPoint` |
| `leaped_halton_point` | `LeapedHaltonPoint` |
| `permuted_radical_inverse` | `PermutedRadicalInverse` |
| `permuted_halton_point` | `PermutedHaltonPoint` |
| `radical_inverse_exact` | `RadicalInverseExact` |
| `radical_inverse` | `RadicalInverse` |
| `van_der_corput` | `VanDerCorput` |
| `unit_from_u64` | `UnitFromU64` |
| `sobol_point_u64` | `SobolPointU64` |
| `sobol_point` | `SobolPoint` |
| `interlaced_sobol_point_u64` | `InterlacedSobolPointU64` |
| `interlaced_sobol_point` | `InterlacedSobolPoint` |
| `sobol_point_u64_with` | `SobolPointU64With` |
| `sobol_point_with` | `SobolPointWith` |
| `sobol_points_with` | `SobolPointsWith` |

### More

Go functions follow the steps of the Rust code. Do not assume every Go result
is bit-identical to Rust: arithmetic results can differ in their last bits.
The Go tests keep tested results within each fixture row's tolerance, using the
same bounds as the Rust tests. Point fixtures with zero ULP tolerance require
bit-for-bit agreement: exact fractions are truncated downward into the chosen
float type, and stay below 1 even at the largest index.

Go's `math` transcendental functions are not the libm algorithms; float32 calls
through that API would compute in float64 and convert back. This package
currently needs no transcendental functions. Its math wrappers such as absolute
value use float64 and convert back; ordinary float32 arithmetic runs in float32.
Products that feed a sum are written `T(x*y) + z`: the explicit conversion
rounds the product so no architecture fuses it into an FMA.

### The tests

The fixture replays use `tests/fixtures/points.tsv`, `points_f32.tsv`,
`integers.tsv`, `discrepancy.tsv`, `discrepancy_f32.tsv`, with `cases.tsv` for
vectors and `sets.tsv` for represented coordinates. Additional tables in
`tests/data/` are `weighted_discrepancy`, `symmetric_unanchored`, `star`, `cbc`,
`embedded_lattice`, `lattice_criterion`, `permuted_halton`, `lms_sobol` and
`interlaced`, each with `.tsv` and `_f32.tsv` forms. Replay tests report any
skipped point-set families; the weighted and star replays currently skip the
Halton/Sobol families they do not construct. Separate point replays test those
functions. Properties supplement reference values and error cases.

Run the repository gate from the clone root:

```sh
nice -n 10 tools/gate.sh
```

Its Go steps use the following commands (Go commands run in `go/`); formatters
must list no files. The gate also checks no `go.sum` or `require` in this module.
Tools are separate executables and add no library dependencies.

```sh
# From the clone root:
gofumpt -l go
goimports -l go

# From go/:
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./... # reads go/.golangci.yml from this directory
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate sets `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`. It reports
missing optional tools as skipped. Without a C compiler it runs tests without
the race detector. Cross builds include big-endian linux/s390x; these build
the package and do not execute target tests.

For just the five examples and two document checks, run from the clone root:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

### The cgo package

Import `ricemath.com/qmc/cgo` as `qmccgo` to call the
Rust implementation through the C library. First build its static library from
the repository root:

```sh
cargo build --release -p ricemath-qmc-capi
```

This optional package needs cgo, a C compiler, and the static library at
`target/release/libricemath_qmc_capi.a`. Float64 functions use the pure Go
names with concrete float64 arguments; float32 functions add `F32`.
`SobolTable[T]` owns C directions, with capacity 64, and must be constructed
with `NewSobolTable[T]`. Errors support `errors.Is` and `errors.As` with the
pure Go package's error types. Calls carry separate error records and can run
concurrently; initialized tables can be shared.

The header also exposes Hammersley points and Halton batches, which have no
pure Go port yet. Their agreement replays are deferred to their porting row.
The package comment lists the functions available only in pure Go.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`, on
Intel Xeon E5-2650 v4 @ 2.20GHz:

| Benchmark | ns/op |
|---|---:|
| WeightedL2StarDiscrepancySquaredGo | 2459 |
| WeightedL2StarDiscrepancySquaredCgo | 41070 |
| SobolPointU64Go | 1188 |
| SobolPointU64Cgo | 21146 |

The weighted benchmark uses the first valid row in
`tests/data/weighted_discrepancy.tsv`; the fixed-point Sobol benchmark uses
`tests/fixtures/integers.tsv`. Neither function has a row in `points.tsv`.
These single-iteration measurements include cold-call overhead and do not
estimate sustained throughput. Choose pure Go by default for simpler builds
and these small calls. Choose cgo when the Rust implementation's exact
floating-point results are required. Both precisions matched all 23,622
replayed coordinate rows bit for bit, with 44 matching error rows; the
fixtures do not establish bit identity for every possible arithmetic input.
With `CGO_ENABLED=0`, only the package documentation builds.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
