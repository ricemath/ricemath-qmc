# ricemath-qmc for Excel

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> d52e36ee00c0f0ba36cfdec48bbeb2f7622c17ec

`ricemath-qmc` makes quasi-random points. Quasi-random points spread out more evenly than random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. A point is a list of numbers. Each number is at least 0 and below 1. The Excel add-in gives you the same points as the Rust library, as cells in a sheet. Each function is a custom function in the namespace `QMC`. You type `=QMC.<NAME>(...)` in a cell. The add-in calls the Rust code through a WebAssembly module. It does no number work of its own.

## Install

The add-in works in Excel for the web, in Excel for Mac and in Excel for Windows. It is an Office.js add-in: a web page that Excel loads and that runs the functions. Office.js is the Microsoft way to write add-ins in web code. An Office.js add-in runs on all three platforms.

There is also an XLL add-in for Excel for Windows. An XLL is a native file that Windows Excel loads like a program. It does not need a web page. See [docs/excel-xll.md](excel-xll.md). Both add-ins use the namespace `QMC`. Load only one of them.

The add-in is not on AppSource and not on npm. You build it from the source checkout and load it yourself. You need Rust (with the target `wasm32-unknown-unknown`) and Node.js. These steps are owner steps; the manifest URLs in the build are placeholders.

1. Build the add-in files from the repository root:

```sh
node excel/tools/addin.mjs build target/excel/dist
```

2. Serve `target/excel/dist` over HTTPS on `localhost:3000`. Use a local certificate that Excel trusts.
3. In Excel, choose Insert > Add-ins > Upload My Add-in and choose the manifest from the build.

There is no import line. After the add-in loads, every function is ready in every cell: type `=QMC.` and Excel shows the list of names.

## Quick start

This sheet makes points and measures how even they are. Type each formula in a cell. Excel shows the result after it.

| Cell | Formula | Result |
|---|---|---|
| A1 | `=QMC.VAN_DER_CORPUT(5)` | 0.625 |
| A2 | `=QMC.RADICAL_INVERSE(5, 3)` | 0.777777777778 |
| A3 | `=QMC.HALTON_POINT(5, 3)` | 0.625 0.777777777778 0.04 (three cells) |

The first 12 digits are shown. Excel can show more digits if you widen the cell.

This short sheet shows an error. Base 1 is not allowed, so the cell shows `#NUM!`. When you point at the cell, Excel shows the message `invalid input: base`.

```text
=QMC.RADICAL_INVERSE(5, 1)  ->  #NUM!  (invalid input: base)
```

## Functions

Every function is a custom function in the namespace `QMC`. A formula is `=QMC.<NAME>(...)`. All results are dimensionless. The add-in uses double precision only. A range argument is read in row order. A list result spills into the cells below or beside the formula cell. A whole number above 2^53 is given as digit text, for example `"9223372036854775808"`.

Not in this language: `batch_kernel`, `l2_star_discrepancy_squared_batch`, `centered_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch` and `SobolTable::new` are in the Rust library only. The functions `SOBOL_POINT_WITH`, `SOBOL_POINT_U64_WITH` and `SOBOL_POINTS_WITH` make a table for you.

| Function | What it does |
|---|---|
| [`WEIGHTED_L2_STAR_DISCREPANCY_SQUARED`](#weighted_l2_star_discrepancy_squared) | Weighted L2 star discrepancy, squared. |
| [`WEIGHTED_CENTERED_DISCREPANCY_SQUARED`](#weighted_centered_discrepancy_squared) | Weighted centered discrepancy, squared. |
| [`SYMMETRIC_DISCREPANCY_SQUARED`](#symmetric_discrepancy_squared) | Symmetric L2 discrepancy, squared. |
| [`UNANCHORED_DISCREPANCY_SQUARED`](#unanchored_discrepancy_squared) | Unanchored L2 discrepancy, squared. |
| [`L2_STAR_DISCREPANCY_SQUARED`](#l2_star_discrepancy_squared) | Squared L2 star discrepancy. |
| [`CENTERED_DISCREPANCY_SQUARED`](#centered_discrepancy_squared) | Squared centered discrepancy. |
| [`STAR_DISCREPANCY_1D`](#star_discrepancy_1d) | Star discrepancy of a one-dimensional point set. |
| [`STAR_DISCREPANCY_2D`](#star_discrepancy_2d) | Star discrepancy of a two-dimensional point set. |
| [`WRAP_AROUND_DISCREPANCY_SQUARED`](#wrap_around_discrepancy_squared) | Squared wrap-around discrepancy. |
| [`MIXTURE_DISCREPANCY_SQUARED`](#mixture_discrepancy_squared) | Squared mixture discrepancy. |
| [`MIX64`](#mix64) | Mix a 64-bit integer. |
| [`DIMENSION_SEED`](#dimension_seed) | Seed of one dimension. |
| [`LATTICE_POINT`](#lattice_point) | Lattice rule point. |
| [`KOROBOV_GENERATOR`](#korobov_generator) | Korobov generating vector. |
| [`SHIFTED_LATTICE_POINT`](#shifted_lattice_point) | Shifted lattice rule point. |
| [`CBC_GENERATOR`](#cbc_generator) | Component-by-component lattice construction. |
| [`LATTICE_CRITERION`](#lattice_criterion) | Lattice criterion of a generating vector. |
| [`EMBEDDED_LATTICE_POINT`](#embedded_lattice_point) | Point of an embedded lattice rule. |
| [`EMBEDDED_LATTICE_POINT_U64`](#embedded_lattice_point_u64) | Integer point of an embedded lattice rule. |
| [`OWEN_SCRAMBLE_U64`](#owen_scramble_u64) | Owen scramble of a 64-bit integer. |
| [`OWEN_VAN_DER_CORPUT`](#owen_van_der_corput) | Owen-scrambled van der Corput point. |
| [`RADICAL_INVERSE_EXACT`](#radical_inverse_exact) | Exact radical inverse as a fraction. |
| [`RADICAL_INVERSE`](#radical_inverse) | Radical inverse. |
| [`VAN_DER_CORPUT`](#van_der_corput) | Van der Corput point. |
| [`UNIT_FROM_U64`](#unit_from_u64) | Convert a fixed-point numerator to a unit coordinate. |
| [`NTH_PRIME`](#nth_prime) | Prime base of a Halton coordinate. |
| [`HALTON_POINT`](#halton_point) | Halton point in prime bases. |
| [`SOBOL_POINT`](#sobol_point) | Sobol point with this crate's own direction numbers. |
| [`SOBOL_POINT_U64`](#sobol_point_u64) | Sobol point with this crate's own direction numbers. |
| [`SCRAMBLED_RADICAL_INVERSE`](#scrambled_radical_inverse) | Digit-permuted radical inverse. |
| [`PERMUTED_RADICAL_INVERSE`](#permuted_radical_inverse) | Digit-permuted radical inverse. |
| [`SCRAMBLED_HALTON_POINT`](#scrambled_halton_point) | Halton point with affine digit scrambling. |
| [`PERMUTED_HALTON_POINT`](#permuted_halton_point) | Halton point with Fisher-Yates digit permutations. |
| [`LEAPED_HALTON_POINT`](#leaped_halton_point) | Halton point at index n times leap; each denominator is at most base times 2^64. |
| [`OWEN_SOBOL_POINT`](#owen_sobol_point) | Sobol point with nested uniform scrambling. |
| [`DIGITAL_SHIFT_SOBOL_POINT`](#digital_shift_sobol_point) | Sobol point with a digital shift. |
| [`LMS_SOBOL_POINT_U64`](#lms_sobol_point_u64) | Fixed-point Sobol point with matrix scrambling and a digital shift. |
| [`LMS_SOBOL_POINT`](#lms_sobol_point) | Sobol point with matrix scrambling and a digital shift. |
| [`INTERLACED_SOBOL_POINT_U64`](#interlaced_sobol_point_u64) | Interlace Sobol coordinates; out times alpha must be at most 1000. |
| [`INTERLACED_SOBOL_POINT`](#interlaced_sobol_point) | Interlace Sobol coordinates; out times alpha must be at most 1000. |
| [`SOBOL_POINT_U64_WITH`](#sobol_point_u64_with) | Compute with a fresh Sobol table of the supplied dimension. |
| [`SOBOL_POINT_WITH`](#sobol_point_with) | Compute with a fresh Sobol table of the supplied dimension. |
| [`SOBOL_POINTS_WITH`](#sobol_points_with) | Consecutive Sobol points; the last index must fit u64. |
| [`HAMMERSLEY_POINT`](#hammersley_point) | Compute one Hammersley point; i must be below n_points. |
| [`HALTON_POINTS`](#halton_points) | Consecutive Halton points; out is divisible by dim and the last index fits u64. |

### `WEIGHTED_L2_STAR_DISCREPANCY_SQUARED`

**In plain words:** Tells how uneven a set of points is, and lets you give each coordinate its own weight. It gives the square of the star discrepancy. Use it when some coordinates matter more than others. A smaller number means a more even set.

**Call:** The worksheet name is `QMC.WEIGHTED_L2_STAR_DISCREPANCY_SQUARED`. Formula: `=QMC.WEIGHTED_L2_STAR_DISCREPANCY_SQUARED(points, dim, weights)`. Weighted L2 star discrepancy, squared. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Point set, one point per row, coordinates in [0, 1]. | range, one point per row, in [0, 1] |
| `dim` | number | none | Dimension, a whole number of at least 1. | int, at least 1 |
| `weights` | range of numbers | none | Weight per coordinate, finite and not negative. | range, finite, not negative |

**Result:** The squared discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, one point per row, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: dim`. Cause: `dim` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: weights`. Cause: `weights` is outside its limit (range, finite, not negative). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:B3 holds the rows 0.25 0.75, 0.75 0.25 and 0.5 0.5. D1:E1 holds 1 and 1. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.WEIGHTED_L2_STAR_DISCREPANCY_SQUARED(A1:B3, 2, D1:E1) | 0.0473090277778
```

**Method:** It sums a closed formula over all point pairs, with the weight of each coordinate in every product.

### `WEIGHTED_CENTERED_DISCREPANCY_SQUARED`

**In plain words:** Tells how uneven a set of points is, with a weight for each coordinate. It gives the square of the centered discrepancy. Use it when some coordinates matter more than others. A smaller number means a more even set.

**Call:** The worksheet name is `QMC.WEIGHTED_CENTERED_DISCREPANCY_SQUARED`. Formula: `=QMC.WEIGHTED_CENTERED_DISCREPANCY_SQUARED(points, dim, weights)`. Weighted centered discrepancy, squared. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Point set, one point per row, coordinates in [0, 1]. | range, in [0, 1] |
| `dim` | number | none | Dimension, a whole number of at least 1. | int, at least 1 |
| `weights` | range of numbers | none | Weight per coordinate, finite and not negative. | range, finite, not negative |

**Result:** The squared discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: dim`. Cause: `dim` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: weights`. Cause: `weights` is outside its limit (range, finite, not negative). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:B3 holds the rows 0.25 0.75, 0.75 0.25 and 0.5 0.5. D1:E1 holds 1 and 1. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.WEIGHTED_CENTERED_DISCREPANCY_SQUARED(A1:B3, 2, D1:E1) | 0.0368923611111
```

**Method:** It sums a closed formula over all point pairs, with the weight of each coordinate in every product.

### `SYMMETRIC_DISCREPANCY_SQUARED`

**In plain words:** Tells how uneven a set of points is with the symmetric discrepancy. It gives the square of that number. A smaller number means a more even set.

**Call:** The worksheet name is `QMC.SYMMETRIC_DISCREPANCY_SQUARED`. Formula: `=QMC.SYMMETRIC_DISCREPANCY_SQUARED(points, dim)`. Symmetric L2 discrepancy, squared. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Point set, one point per row, coordinates in [0, 1]. | range, in [0, 1] |
| `dim` | number | none | Dimension, a whole number of at least 1. | int, at least 1 |

**Result:** The squared discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: dim`. Cause: `dim` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:B3 holds the rows 0.25 0.75, 0.75 0.25 and 0.5 0.5. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.SYMMETRIC_DISCREPANCY_SQUARED(A1:B3, 2) | 0.3125
```

**Method:** It sums a closed formula over all point pairs.

### `UNANCHORED_DISCREPANCY_SQUARED`

**In plain words:** Tells how uneven a set of points is with the unanchored discrepancy. It gives the square of that number. A smaller number means a more even set.

**Call:** The worksheet name is `QMC.UNANCHORED_DISCREPANCY_SQUARED`. Formula: `=QMC.UNANCHORED_DISCREPANCY_SQUARED(points, dim)`. Unanchored L2 discrepancy, squared. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Point set, one point per row, coordinates in [0, 1]. | range, in [0, 1] |
| `dim` | number | none | Dimension, a whole number of at least 1. | int, at least 1 |

**Result:** The squared discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: dim`. Cause: `dim` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:B3 holds the rows 0.25 0.75, 0.75 0.25 and 0.5 0.5. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.UNANCHORED_DISCREPANCY_SQUARED(A1:B3, 2) | 0.00737847222222
```

**Method:** It sums a closed formula over all point pairs.

### `L2_STAR_DISCREPANCY_SQUARED`

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Call:** The worksheet name is `QMC.L2_STAR_DISCREPANCY_SQUARED`. Formula: `=QMC.L2_STAR_DISCREPANCY_SQUARED(points, dim)`. Squared L2 star discrepancy. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Point set, one point per row, coordinates in [0, 1]. | range, in [0, 1] |
| `dim` | number | none | Dimension, a whole number of at least 1. | int, at least 1 |

**Result:** The squared discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: dim`. Cause: `dim` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:B3 holds the rows 0.25 0.75, 0.75 0.25 and 0.5 0.5. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.L2_STAR_DISCREPANCY_SQUARED(A1:B3, 2) | 0.01953125
```

**Method:** It sums closed-form terms over all points and all pairs of points.

### `CENTERED_DISCREPANCY_SQUARED`

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Call:** The worksheet name is `QMC.CENTERED_DISCREPANCY_SQUARED`. Formula: `=QMC.CENTERED_DISCREPANCY_SQUARED(points, dim)`. Squared centered discrepancy. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Point set, one point per row, coordinates in [0, 1]. | range, in [0, 1] |
| `dim` | number | none | Dimension, a whole number of at least 1. | int, at least 1 |

**Result:** The squared discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: dim`. Cause: `dim` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:B3 holds the rows 0.25 0.75, 0.75 0.25 and 0.5 0.5. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.CENTERED_DISCREPANCY_SQUARED(A1:B3, 2) | 0.0368923611111
```

**Method:** It sums closed-form terms over all points and all pairs of points.

### `STAR_DISCREPANCY_1D`

**In plain words:** Gives the star discrepancy of points on a line. It is the largest difference between the share of points in a range that starts at 0 and the length of that range. A smaller number means a more even set.

**Call:** The worksheet name is `QMC.STAR_DISCREPANCY_1D`. Formula: `=QMC.STAR_DISCREPANCY_1D(points, work)`. Star discrepancy of a one-dimensional point set. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Points, coordinates in [0, 1]. | range, in [0, 1] |
| `work` | number | none | Length of the work area, a whole number (count). | int, length of the work area |

**Result:** The star discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: work`. Cause: `work` is outside its limit (int, length of the work area). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:A3 holds 0.1, 0.4 and 0.7. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.STAR_DISCREPANCY_1D(A1:A3, 3) | 0.3
```

**Method:** It sorts the points and takes the largest gap to the ideal places (2i-1)/(2n), plus 1/(2n).

### `STAR_DISCREPANCY_2D`

**In plain words:** Gives the star discrepancy of points in a plane. It is the largest difference between the share of points in a box that starts at the corner 0, 0 and the area of that box. A smaller number means a more even set.

**Call:** The worksheet name is `QMC.STAR_DISCREPANCY_2D`. Formula: `=QMC.STAR_DISCREPANCY_2D(points, work)`. Star discrepancy of a two-dimensional point set. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Points, one pair per row, coordinates in [0, 1]. | range, one pair per row, in [0, 1] |
| `work` | number | none | Length of the work area, a whole number (count). | int, length of the work area |

**Result:** The star discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, one pair per row, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: work`. Cause: `work` is outside its limit (int, length of the work area). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:B3 holds the rows 0.25 0.75, 0.75 0.25 and 0.5 0.5. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.STAR_DISCREPANCY_2D(A1:B3, 12) | 0.4375
```

**Method:** It checks every box that the point coordinates make and takes the largest difference between the point share and the area.

### `WRAP_AROUND_DISCREPANCY_SQUARED`

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Call:** The worksheet name is `QMC.WRAP_AROUND_DISCREPANCY_SQUARED`. Formula: `=QMC.WRAP_AROUND_DISCREPANCY_SQUARED(points, dim)`. Squared wrap-around discrepancy. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Point set, one point per row, coordinates in [0, 1]. | range, in [0, 1] |
| `dim` | number | none | Dimension, a whole number of at least 1. | int, at least 1 |

**Result:** The squared discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: dim`. Cause: `dim` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:B3 holds the rows 0.25 0.75, 0.75 0.25 and 0.5 0.5. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.WRAP_AROUND_DISCREPANCY_SQUARED(A1:B3, 2) | 0.0850694444444
```

**Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### `MIXTURE_DISCREPANCY_SQUARED`

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Call:** The worksheet name is `QMC.MIXTURE_DISCREPANCY_SQUARED`. Formula: `=QMC.MIXTURE_DISCREPANCY_SQUARED(points, dim)`. Squared mixture discrepancy. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | range of numbers | none | Point set, one point per row, coordinates in [0, 1]. | range, in [0, 1] |
| `dim` | number | none | Dimension, a whole number of at least 1. | int, at least 1 |

**Result:** The squared discrepancy (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: points`. Cause: `points` is outside its limit (range, in [0, 1]). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: dim`. Cause: `dim` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:B3 holds the rows 0.25 0.75, 0.75 0.25 and 0.5 0.5. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.MIXTURE_DISCREPANCY_SQUARED(A1:B3, 2) | 0.0808376736111
```

**Method:** It sums closed-form terms over all points and all pairs of points.

### `MIX64`

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Call:** The worksheet name is `QMC.MIX64`. Formula: `=QMC.MIX64(x)`. Mix a 64-bit integer. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | whole number, or digit text above 2^53 | none | Input, a whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |

**Result:** The mixed value; digit text above 2^53 (unitless). One cell. A whole number above 2^53 is digit text, so that Excel keeps every digit. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: x`. Cause: `x` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.MIX64(1) | 10451216379200822465
```

**Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### `DIMENSION_SEED`

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Call:** The worksheet name is `QMC.DIMENSION_SEED`. Formula: `=QMC.DIMENSION_SEED(seed, j)`. Seed of one dimension. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seed` | whole number, or digit text above 2^53 | none | Seed, a whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `j` | number | none | Dimension index, a whole number. | int |

**Result:** The seed of the dimension; digit text above 2^53 (unitless). One cell. A whole number above 2^53 is digit text, so that Excel keeps every digit. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: j`. Cause: `j` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.DIMENSION_SEED(42, 3) | 10247000711120590919
```

**Method:** It mixes the main key with the mixed place number.

### `LATTICE_POINT`

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Call:** The worksheet name is `QMC.LATTICE_POINT`. Formula: `=QMC.LATTICE_POINT(n, n_points, generator, out)`. Lattice rule point. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Point index, a whole number. | int |
| `n_points` | whole number, or digit text above 2^53 | none | Number of points, a whole number of at least 1 (count). | int, at least 1 |
| `generator` | range of whole numbers (digit text allowed) | none | Generating vector, whole numbers. | range of whole numbers |
| `out` | number | none | Dimension of the point, a whole number (count). | int, dimension |

**Result:** The point, a column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: n_points`. Cause: `n_points` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: generator`. Cause: `generator` is outside its limit (range of whole numbers). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, dimension). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:A2 holds 1 and 55. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.LATTICE_POINT(3, 89, A1:A2, 2) | 0.0337078651685 0.85393258427
```

**Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### `KOROBOV_GENERATOR`

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Call:** The worksheet name is `QMC.KOROBOV_GENERATOR`. Formula: `=QMC.KOROBOV_GENERATOR(a, n_points, out)`. Korobov generating vector. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | whole number, or digit text above 2^53 | none | Korobov multiplier, a whole number. | int |
| `n_points` | whole number, or digit text above 2^53 | none | Number of points, a whole number of at least 1 (count). | int, at least 1 |
| `out` | number | none | Length of the vector, a whole number (count). | int, length |

**Result:** The generating vector, a column of whole numbers (unitless). A list that spills into several cells. A whole number above 2^53 is digit text, so that Excel keeps every digit. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: a`. Cause: `a` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: n_points`. Cause: `n_points` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, length). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.KOROBOV_GENERATOR(55, 89, 3) | 1 55 88
```

**Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### `SHIFTED_LATTICE_POINT`

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Call:** The worksheet name is `QMC.SHIFTED_LATTICE_POINT`. Formula: `=QMC.SHIFTED_LATTICE_POINT(n, n_points, generator, shift, out)`. Shifted lattice rule point. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Point index, a whole number. | int |
| `n_points` | whole number, or digit text above 2^53 | none | Number of points, a whole number of at least 1 (count). | int, at least 1 |
| `generator` | range of whole numbers (digit text allowed) | none | Generating vector, whole numbers. | range of whole numbers |
| `shift` | range of numbers | none | Shift per coordinate, in [0, 1). |  |
| `out` | number | none | Dimension of the point, a whole number (count). |  |

**Result:** The point, a column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: n_points`. Cause: `n_points` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: generator`. Cause: `generator` is outside its limit (range of whole numbers). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: shift`. Cause: `shift` is outside its limit (). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:A2 holds 1 and 55. B1:B2 holds 0.5 and 0.25. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.SHIFTED_LATTICE_POINT(3, 89, A1:A2, B1:B2, 2) | 0.533707865169 0.10393258427
```

**Method:** It takes the lattice point, adds the shift and drops the whole part.

### `CBC_GENERATOR`

**In plain words:** Builds a generating vector for a lattice rule, one number at a time. At each step it keeps the number that gives the lowest criterion. Use it when you have no ready vector. It also gives the criterion of the vector.

**Call:** The worksheet name is `QMC.CBC_GENERATOR`. Formula: `=QMC.CBC_GENERATOR(n_points, weights, out, work)`. Component-by-component lattice construction. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_points` | whole number, or digit text above 2^53 | none | Number of points, a whole number of at least 1 (count). | int, at least 1 |
| `weights` | range of numbers | none | Weight per coordinate, finite and not negative. | range, finite, not negative |
| `out` | number | none | Length of the vector, a whole number (count). | int, length |
| `work` | number | none | Length of the work area, a whole number (count). | int, length |

**Result:** One row: the generating vector, then the criterion (unitless). A list that spills into several cells. A whole number above 2^53 is digit text, so that Excel keeps every digit. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n_points`. Cause: `n_points` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: weights`. Cause: `weights` is outside its limit (range, finite, not negative). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, length). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: work`. Cause: `work` is outside its limit (int, length). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:A3 holds 1, 1 and 1. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.CBC_GENERATOR(31, A1:A3, 3, 31) | 1 12 9 0.0717501643804
```

**Method:** It adds one component at a time and keeps the one with the lowest criterion (component-by-component construction).

### `LATTICE_CRITERION`

**In plain words:** Gives one number that tells how good a generating vector is for a lattice rule. A smaller number is better. Use it to compare vectors.

**Call:** The worksheet name is `QMC.LATTICE_CRITERION`. Formula: `=QMC.LATTICE_CRITERION(n_points, generator, weights)`. Lattice criterion of a generating vector. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_points` | whole number, or digit text above 2^53 | none | Number of points, a whole number of at least 1 (count). | int, at least 1 |
| `generator` | range of whole numbers (digit text allowed) | none | Generating vector, whole numbers. | range of whole numbers |
| `weights` | range of numbers | none | Weight per coordinate, finite and not negative. | range, finite, not negative |

**Result:** The criterion (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n_points`. Cause: `n_points` is outside its limit (int, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: generator`. Cause: `generator` is outside its limit (range of whole numbers). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: weights`. Cause: `weights` is outside its limit (range, finite, not negative). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:A2 holds 1 and 55. B1:B2 holds 1 and 1. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.LATTICE_CRITERION(89, A1:A2, B1:B2) | 0.0016571132676
```

**Method:** It sums the weighted squared L2 criterion of the lattice over all its points.

### `EMBEDDED_LATTICE_POINT`

**In plain words:** Gives one point of a lattice rule that you can extend. The point count can double and the earlier points stay in the set. The coordinates are fractions from 0 up to, but not including, 1.

**Call:** The worksheet name is `QMC.EMBEDDED_LATTICE_POINT`. Formula: `=QMC.EMBEDDED_LATTICE_POINT(i, m_max, generator, out)`. Point of an embedded lattice rule. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `i` | whole number, or digit text above 2^53 | none | Point index, a whole number. | int |
| `m_max` | number | none | Largest level, a whole number. | int, largest level |
| `generator` | range of whole numbers (digit text allowed) | none | Generating vector, whole numbers. | range of whole numbers |
| `out` | number | none | Dimension of the point, a whole number (count). | int, dimension |

**Result:** The point, a column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: i`. Cause: `i` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: m_max`. Cause: `m_max` is outside its limit (int, largest level). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: generator`. Cause: `generator` is outside its limit (range of whole numbers). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, dimension). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:A2 holds 1 and 7. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.EMBEDDED_LATTICE_POINT(5, 4, A1:A2, 2) | 0.625 0.375
```

**Method:** It reverses the low m_max bits of the index and multiplies by each generator number, modulo 2 to the power m_max.

### `EMBEDDED_LATTICE_POINT_U64`

**In plain words:** Gives the same point as `EMBEDDED_LATTICE_POINT`, but as whole numbers. Divide each number by 2 to the power m_max to get the fraction. Use it when you need exact values.

**Call:** The worksheet name is `QMC.EMBEDDED_LATTICE_POINT_U64`. Formula: `=QMC.EMBEDDED_LATTICE_POINT_U64(i, m_max, generator, out)`. Integer point of an embedded lattice rule. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `i` | whole number, or digit text above 2^53 | none | Point index, a whole number. | int |
| `m_max` | number | none | Largest level, a whole number. | int, largest level |
| `generator` | range of whole numbers (digit text allowed) | none | Generating vector, whole numbers. | range of whole numbers |
| `out` | number | none | Dimension of the point, a whole number (count). | int, dimension |

**Result:** The point, a column of whole numbers; digit text above 2^53 (unitless). A list that spills into several cells. A whole number above 2^53 is digit text, so that Excel keeps every digit. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: i`. Cause: `i` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: m_max`. Cause: `m_max` is outside its limit (int, largest level). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: generator`. Cause: `generator` is outside its limit (range of whole numbers). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, dimension). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** A1:A2 holds 1 and 7. Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.EMBEDDED_LATTICE_POINT_U64(5, 4, A1:A2, 2) | 10 6
```

**Method:** It reverses the low m_max bits of the index and multiplies by each generator number, modulo 2 to the power m_max.

### `OWEN_SCRAMBLE_U64`

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Call:** The worksheet name is `QMC.OWEN_SCRAMBLE_U64`. Formula: `=QMC.OWEN_SCRAMBLE_U64(x, seed)`. Owen scramble of a 64-bit integer. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | whole number, or digit text above 2^53 | none | Input, a whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `seed` | whole number, or digit text above 2^53 | none | Seed, a whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |

**Result:** The scrambled value; digit text above 2^53 (unitless). One cell. A whole number above 2^53 is digit text, so that Excel keeps every digit. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: x`. Cause: `x` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.OWEN_SCRAMBLE_U64(1, 42) | 4291600078519012585
```

**Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### `OWEN_VAN_DER_CORPUT`

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Call:** The worksheet name is `QMC.OWEN_VAN_DER_CORPUT`. Formula: `=QMC.OWEN_VAN_DER_CORPUT(n, seed)`. Owen-scrambled van der Corput point. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Point index, a whole number. | int |
| `seed` | whole number, or digit text above 2^53 | none | Seed, a whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |

**Result:** The point in [0, 1) (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.OWEN_VAN_DER_CORPUT(5, 42) | 0.6477691162
```

**Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### `RADICAL_INVERSE_EXACT`

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Call:** The worksheet name is `QMC.RADICAL_INVERSE_EXACT`. Formula: `=QMC.RADICAL_INVERSE_EXACT(n, base)`. Exact radical inverse as a fraction. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Index, a whole number. | int |
| `base` | number | none | Base, a whole number of at least 2. | int, at least 2 |

**Result:** One row: numerator low, numerator high, denominator low, denominator high (64-bit halves). A list that spills into several cells. A whole number above 2^53 is digit text, so that Excel keeps every digit. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: base`. Cause: `base` is outside its limit (int, at least 2). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.RADICAL_INVERSE_EXACT(5, 3) | 7 0 9 0
```

**Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### `RADICAL_INVERSE`

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Call:** The worksheet name is `QMC.RADICAL_INVERSE`. Formula: `=QMC.RADICAL_INVERSE(n, base)`. Radical inverse. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Index, a whole number. | int |
| `base` | number | none | Base, a whole number of at least 2. | int, at least 2 |

**Result:** The radical inverse in [0, 1) (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: base`. Cause: `base` is outside its limit (int, at least 2). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.RADICAL_INVERSE(5, 3) | 0.777777777778
```

**Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### `VAN_DER_CORPUT`

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Call:** The worksheet name is `QMC.VAN_DER_CORPUT`. Formula: `=QMC.VAN_DER_CORPUT(n)`. Van der Corput point. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Index, a whole number. | int |

**Result:** The point in [0, 1) (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (int). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.VAN_DER_CORPUT(6) | 0.375
```

**Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### `UNIT_FROM_U64`

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Call:** The worksheet name is `QMC.UNIT_FROM_U64`. Formula: `=QMC.UNIT_FROM_U64(x)`. Convert a fixed-point numerator to a unit coordinate. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | whole number, or digit text above 2^53 | none | Fixed-point numerator in 2^-64 units, 0 to 2^64 - 1; digit text above 2^53. | u64, fixed-point numerator in 2^-64 units |

**Result:** The coordinate in [0, 1) (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: x`. Cause: `x` is outside its limit (u64, fixed-point numerator in 2^-64 units). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.UNIT_FROM_U64("9223372036854775808") | 0.5
```

**Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

### `NTH_PRIME`

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Call:** The worksheet name is `QMC.NTH_PRIME`. Formula: `=QMC.NTH_PRIME(j)`. Prime base of a Halton coordinate. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `j` | number | none | Coordinate index from 0 to 999. | int, 0 to 999 |

**Result:** The prime base from 2 to 7919 (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: j`. Cause: `j` is outside its limit (int, 0 to 999). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.NTH_PRIME(4) | 11
```

**Method:** It reads the number from a fixed table of the first 1000 primes.

### `HALTON_POINT`

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Call:** The worksheet name is `QMC.HALTON_POINT`. Formula: `=QMC.HALTON_POINT(n, out)`. Halton point in prime bases. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.HALTON_POINT(5, 3) | 0.625 0.777777777778 0.04
```

**Method:** It takes the radical inverse of the index in the prime base of each place.

### `SOBOL_POINT`

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Call:** The worksheet name is `QMC.SOBOL_POINT`. Formula: `=QMC.SOBOL_POINT(n, out)`. Sobol point with this crate's own direction numbers. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.SOBOL_POINT(5, 3) | 0.625 0.125 0.375
```

**Method:** It makes the fixed-point point and cuts it to the float type.

### `SOBOL_POINT_U64`

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Call:** The worksheet name is `QMC.SOBOL_POINT_U64`. Formula: `=QMC.SOBOL_POINT_U64(n, out)`. Sobol point with this crate's own direction numbers. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of fixed-point numerators in 2^-64 units; digit text above 2^53. A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.SOBOL_POINT_U64(5, 2) | 11529215046068469760 2305843009213693952
```

**Method:** It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.

### `SCRAMBLED_RADICAL_INVERSE`

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Call:** The worksheet name is `QMC.SCRAMBLED_RADICAL_INVERSE`. Formula: `=QMC.SCRAMBLED_RADICAL_INVERSE(n, base, seed)`. Digit-permuted radical inverse. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `base` | number | none | One of the first 1000 primes, 2 through 7919. | one of the first 1000 primes, 2 to 7919 |
| `seed` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |

**Result:** The coordinate in [0, 1) (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: base`. Cause: `base` is outside its limit (one of the first 1000 primes, 2 to 7919). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.SCRAMBLED_RADICAL_INVERSE(5, 3, 42) | 0.826156944417
```

**Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### `PERMUTED_RADICAL_INVERSE`

**In plain words:** Gives the mirrored-digit number of an index in a prime base, after the digit values are shuffled by a seed. The same seed always gives the same result. Use it to get many different but equally even sets.

**Call:** The worksheet name is `QMC.PERMUTED_RADICAL_INVERSE`. Formula: `=QMC.PERMUTED_RADICAL_INVERSE(n, base, seed)`. Digit-permuted radical inverse. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `base` | number | none | One of the first 54 primes, 2 through 251. | one of the first 54 primes, 2 to 251 |
| `seed` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |

**Result:** The coordinate in [0, 1) (unitless). One cell. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: base`. Cause: `base` is outside its limit (one of the first 54 primes, 2 to 251). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.PERMUTED_RADICAL_INVERSE(5, 3, 42) | 0.420354916867
```

**Method:** It shuffles the digit values with a Fisher-Yates shuffle that the seed sets, and then builds the exact fraction.

### `SCRAMBLED_HALTON_POINT`

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Call:** The worksheet name is `QMC.SCRAMBLED_HALTON_POINT`. Formula: `=QMC.SCRAMBLED_HALTON_POINT(n, seed, out)`. Halton point with affine digit scrambling. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `seed` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.SCRAMBLED_HALTON_POINT(5, 42, 3) | 0.672545958521 0.846654189758 0.553356024548
```

**Method:** It scrambles each number with its own key from `dimension_seed`.

### `PERMUTED_HALTON_POINT`

**In plain words:** Gives one point of a Halton sequence after the digit values of each coordinate are shuffled by a seed. The same seed always gives the same point. Use it to get many different but equally even sets.

**Call:** The worksheet name is `QMC.PERMUTED_HALTON_POINT`. Formula: `=QMC.PERMUTED_HALTON_POINT(n, seed, out)`. Halton point with Fisher-Yates digit permutations. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `seed` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Dimension from 1 to 54 (count). | int, 1 to 54 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 54). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.PERMUTED_HALTON_POINT(5, 42, 3) | 0.940537632457 0.143137049872 0.847178214316
```

**Method:** It uses the permuted radical inverse in each prime base, with one seed for each coordinate.

### `LEAPED_HALTON_POINT`

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Call:** The worksheet name is `QMC.LEAPED_HALTON_POINT`. Formula: `=QMC.LEAPED_HALTON_POINT(n, leap, out)`. Halton point at index n times leap; each denominator is at most base times 2^64. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `leap` | whole number, or digit text above 2^53 | none | Integer stride from 1 to 2^64 - 1; digit text above 2^53. | u64, at least 1 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: leap`. Cause: `leap` is outside its limit (u64, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.LEAPED_HALTON_POINT(5, 3, 2) | 0.9375 0.259259259259
```

**Method:** It multiplies the index by the step and takes the Halton point at that index.

### `OWEN_SOBOL_POINT`

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Call:** The worksheet name is `QMC.OWEN_SOBOL_POINT`. Formula: `=QMC.OWEN_SOBOL_POINT(n, seed, out)`. Sobol point with nested uniform scrambling. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `seed` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.OWEN_SOBOL_POINT(5, 42, 3) | 0.261136919684 0.479962167698 0.935005526002
```

**Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

### `DIGITAL_SHIFT_SOBOL_POINT`

**In plain words:** Gives a Sobol point after its bits are flipped by a key that comes from the seed. The points stay even. The same seed always gives the same point.

**Call:** The worksheet name is `QMC.DIGITAL_SHIFT_SOBOL_POINT`. Formula: `=QMC.DIGITAL_SHIFT_SOBOL_POINT(n, seed, out)`. Sobol point with a digital shift. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `seed` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.DIGITAL_SHIFT_SOBOL_POINT(5, 42, 3) | 0.52956411881 0.94848711797 0.695619788797
```

**Method:** It takes the Sobol point and flips its bits with a mask that comes from the seed (exclusive or).

### `LMS_SOBOL_POINT_U64`

**In plain words:** Gives a Sobol point as whole numbers after a random bit mix and a digital shift. Divide each number by 2 to the power 64 to get the fraction. The same seed always gives the same point.

**Call:** The worksheet name is `QMC.LMS_SOBOL_POINT_U64`. Formula: `=QMC.LMS_SOBOL_POINT_U64(n, seed, out)`. Fixed-point Sobol point with matrix scrambling and a digital shift. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `seed` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of fixed-point numerators in 2^-64 units; digit text above 2^53. A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.LMS_SOBOL_POINT_U64(5, 42, 2) | 13384033559307240174 16235933655682346099
```

**Method:** It mixes the bits of the Sobol point with a random binary matrix and then applies a digital shift.

### `LMS_SOBOL_POINT`

**In plain words:** Gives a Sobol point after a random bit mix and a digital shift. The points stay even. The same seed always gives the same point.

**Call:** The worksheet name is `QMC.LMS_SOBOL_POINT`. Formula: `=QMC.LMS_SOBOL_POINT(n, seed, out)`. Sobol point with matrix scrambling and a digital shift. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `seed` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: seed`. Cause: `seed` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.LMS_SOBOL_POINT(5, 42, 3) | 0.725549913081 0.880151727091 0.553732025538
```

**Method:** It mixes the bits of the Sobol point with a random binary matrix and then applies a digital shift.

### `INTERLACED_SOBOL_POINT_U64`

**In plain words:** Gives a point of a higher-order Sobol net as whole numbers. It weaves the bits of alpha Sobol coordinates into one coordinate. Divide each number by 2 to the power 64 to get the fraction.

**Call:** The worksheet name is `QMC.INTERLACED_SOBOL_POINT_U64`. Formula: `=QMC.INTERLACED_SOBOL_POINT_U64(n, alpha, out)`. Interlace Sobol coordinates; out times alpha must be at most 1000. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `alpha` | number | none | Interlacing factor from 1 to 4. | int, 1 to 4 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of fixed-point numerators in 2^-64 units; digit text above 2^53. A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: alpha`. Cause: `alpha` is outside its limit (int, 1 to 4). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.INTERLACED_SOBOL_POINT_U64(5, 2, 2) | 10088063165309911040 4323455642275676160
```

**Method:** It takes the bits of alpha Sobol coordinates in turn and keeps the top 64 bits of the result.

### `INTERLACED_SOBOL_POINT`

**In plain words:** Gives a point of a higher-order Sobol net. It weaves the bits of alpha Sobol coordinates into one coordinate. Use alpha 1 to 4.

**Call:** The worksheet name is `QMC.INTERLACED_SOBOL_POINT`. Formula: `=QMC.INTERLACED_SOBOL_POINT(n, alpha, out)`. Interlace Sobol coordinates; out times alpha must be at most 1000. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `alpha` | number | none | Interlacing factor from 1 to 4. | int, 1 to 4 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: alpha`. Cause: `alpha` is outside its limit (int, 1 to 4). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.INTERLACED_SOBOL_POINT(5, 2, 2) | 0.546875 0.234375
```

**Method:** It takes the bits of alpha Sobol coordinates in turn and keeps the top 64 bits of the result.

### `SOBOL_POINT_U64_WITH`

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Call:** The worksheet name is `QMC.SOBOL_POINT_U64_WITH`. Formula: `=QMC.SOBOL_POINT_U64_WITH(table, n, out)`. Compute with a fresh Sobol table of the supplied dimension. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | number | none | Table dimension from 1 to 64 (count). | int, 1 to 64 |
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Output dimension from 1 through table (count). | int, 1 to table |

**Result:** A column of fixed-point numerators in 2^-64 units; digit text above 2^53. A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: table`. Cause: `table` is outside its limit (int, 1 to 64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to table). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.SOBOL_POINT_U64_WITH(4, 5, 2) | 11529215046068469760 2305843009213693952
```

**Method:** It combines the stored direction numbers with the exclusive-or operation.

### `SOBOL_POINT_WITH`

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Call:** The worksheet name is `QMC.SOBOL_POINT_WITH`. Formula: `=QMC.SOBOL_POINT_WITH(table, n, out)`. Compute with a fresh Sobol table of the supplied dimension. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | number | none | Table dimension from 1 to 64 (count). | int, 1 to 64 |
| `n` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `out` | number | none | Output dimension from 1 through table (count). | int, 1 to table |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: table`. Cause: `table` is outside its limit (int, 1 to 64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: n`. Cause: `n` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to table). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.SOBOL_POINT_WITH(4, 5, 3) | 0.625 0.125 0.375
```

**Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### `SOBOL_POINTS_WITH`

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Call:** The worksheet name is `QMC.SOBOL_POINTS_WITH`. Formula: `=QMC.SOBOL_POINTS_WITH(table, start, count, out)`. Consecutive Sobol points; the last index must fit u64. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | number | none | Table dimension from 1 to 64 (count). | int, 1 to 64 |
| `start` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `count` | number | none | Number of points, a whole number from 0 to 16777216 (count). | int, 0 to 16777216 |
| `out` | number | none | Coordinate count, equal to count times table, from 0 to 16777216 (count). | int, count times table, at most 16777216 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: table`. Cause: `table` is outside its limit (int, 1 to 64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: start`. Cause: `start` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: count`. Cause: `count` is outside its limit (int, 0 to 16777216). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, count times table, at most 16777216). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.SOBOL_POINTS_WITH(3, 0, 4, 12) | 0 0 0 0.5 0.5 0.5 0.25 0.75 0.25 0.75 0.25 0.75
```

**Method:** It makes each point from the stored numbers and cuts it to the float type.

### `HAMMERSLEY_POINT`

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Call:** The worksheet name is `QMC.HAMMERSLEY_POINT`. Formula: `=QMC.HAMMERSLEY_POINT(i, n_points, out)`. Compute one Hammersley point; i must be below n_points. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `i` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `n_points` | whole number, or digit text above 2^53 | none | Set size from 1 to 2^64 - 1; digit text above 2^53 (count). | u64, at least 1 |
| `out` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: i`. Cause: `i` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: n_points`. Cause: `n_points` is outside its limit (u64, at least 1). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.HAMMERSLEY_POINT(3, 8, 3) | 0.375 0.75 0.111111111111
```

**Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### `HALTON_POINTS`

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Call:** The worksheet name is `QMC.HALTON_POINTS`. Formula: `=QMC.HALTON_POINTS(start, dim, out)`. Consecutive Halton points; out is divisible by dim and the last index fits u64. Type it in a cell. A range argument is read in row order.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `start` | whole number, or digit text above 2^53 | none | Whole number from 0 to 2^64 - 1; digit text above 2^53. | u64 |
| `dim` | number | none | Dimension from 1 to 1000 (count). | int, 1 to 1000 |
| `out` | number | none | Output length or point count, a whole number from 0 to 16777216 (count). | int, 0 to 16777216, divisible by dim |

**Result:** A column of coordinates in [0, 1) (unitless). A list that spills into several cells. Unit: none (dimensionless).

**Errors:**

- `#NUM!`, message `invalid input: start`. Cause: `start` is outside its limit (u64). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: dim`. Cause: `dim` is outside its limit (int, 1 to 1000). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: out`. Cause: `out` is outside its limit (int, 0 to 16777216, divisible by dim). Fix: give a value inside the limit.
- `#NUM!`, message `invalid input: <argument>`. Cause: the lengths of the lists do not match, or a number is not a whole number where a whole number is needed. Fix: check the lists and the whole numbers.
- `#VALUE!`, message `<status name>: <reason>`. Cause: any other status of the core, for example `bad_call` for a list longer than 16777216 values. Fix: make the list shorter.

**Example:** Type this formula in a cell. A list result shows its cells left to right, then top to bottom.

```text
=QMC.HALTON_POINTS(0, 2, 6) | 0 0 0.5 0.333333333333 0.25 0.666666666667
```

**Method:** It calls the single-point rule for each row.

## Errors

| Cause | Excel error | Hover message |
|---|---|---|
| The core rejects an input (status `invalid_input` or `length_mismatch`), or an argument is not a valid whole number | `#NUM!` | `invalid input: <argument name>` |
| Any other status, for example `bad_call` for a list longer than 16777216 values | `#VALUE!` | `<status name>: <reason>` |

The message names the argument. Excel shows the message when you point at the cell. A call before the module loads gives a plain error with the text `the QMC engine is not loaded`. Reload the add-in to fix it.

## Number types

- **Floating-point results:** the add-in uses double precision only. There is no single-precision function.
- **Whole numbers (`u64`):** a whole number from 0 to 2^64 - 1. Give a number up to 2^53, or digit text above 2^53.
- **Whole-number results:** a result above 2^53 is digit text, so that Excel keeps every digit.
- **Ranges:** a range is read in row order.
- **Units:** all arguments and results have no unit.

## Accuracy

Each point function builds an exact fraction and cuts it to a double. The result is the same on every platform. The add-in tests compare the result of every function with the result of the Rust library, bit for bit. Excel shows about 15 digits, but the cell holds the whole double. The discrepancy functions sum many terms, so their results can differ in the last digits from other programs that sum in another order.

## Release notes

- **0.1.1:** the Excel add-in has 45 custom functions in the namespace `QMC`. It is not yet on AppSource.

## Help

To report a problem or ask a question, open an issue at [github.com/ricemath/ricemath-qmc/issues](https://github.com/ricemath/ricemath-qmc/issues). Say which function you called, the arguments and the Excel version. For the other languages, use the Languages line at the top of this page.

## Technical notes

**How it works.** One shared runtime page (`excel/src/functions.html`) loads the WebAssembly module of the [JavaScript wrapper](wasm.md) once. It then registers every function with `CustomFunctions.associate`. The file `excel/generated/functions.json` comes from the JSDoc of `excel/src/functions.ts` (`@customfunction`, `@param`, `@returns`). Do not edit it by hand; the gate checks it. The numbers come from the Rust library through the module. The add-in only checks the arguments, calls the wrapper and maps errors.

**Lint and tests.** Run `tools/gate.sh`. The Excel steps are: the `functions.json` check, `tsc --strict`, eslint with typescript-eslint and `prettier --check`, the manifest check, `node --test` over every `excel/tests/*.test.ts` (no Excel needed) and the add-in build. A missing tool fails the step. Install the host tools once:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

An eslint exception needs the rule and a reason on the same line: `// eslint-disable-next-line <rule> -- <reason>`. The gate rejects any other `eslint-disable`. The online `office-addin-manifest validate` is an owner check; the gate does not run it.

**Checked example.** [excel/examples/example.ts](../excel/examples/example.ts) loads the module, calls five functions of different modules and two that fail. Values have 12 significant digits. After a build, from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_qmc_wasm.wasm
```

`excel/tests/docs.test.ts` runs the example and compares the output with the block below.

<!-- expected output of excel/examples/example.ts -->
```text
=QMC.VAN_DER_CORPUT(5) | 0.625
=QMC.RADICAL_INVERSE(5, 3) | 0.777777777778
=QMC.MIX64(0) | 16294208416658607535
=QMC.CENTERED_DISCREPANCY_SQUARED(A1:A2, 1) | 0.0208333333333
=QMC.LATTICE_POINT(3, 89, B1:B2, 2) | 0.0337078651685 0.85393258427
=QMC.RADICAL_INVERSE(5, 1) | #NUM! invalid input: base
=QMC.LATTICE_POINT(0, 7, <16777217 cells>, 1) | #VALUE! bad_call: list too long
```

The source of the example:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/qmc.js";
import { setEngine } from "../src/engine.ts";
import {
  CENTERED_DISCREPANCY_SQUARED,
  LATTICE_POINT,
  MIX64,
  RADICAL_INVERSE,
  VAN_DER_CORPUT,
} from "../src/functions.ts";

/** A cell value with 12 significant digits, as an Excel user sees it. */
function show(value: unknown): string {
  if (typeof value === "number") {
    return String(Number(value.toPrecision(12)));
  }
  if (typeof value === "string") {
    return value;
  }
  throw new Error("unexpected cell value");
}

/** A result as one line: a spill row or column is shown cell by cell. */
function cells(result: unknown): string {
  if (Array.isArray(result)) {
    return result.map((row: unknown) => cells(row)).join(" ");
  }
  return show(result);
}

/** Print one formula and its value, or the error cell and its hover message. */
function row(formula: string, run: () => unknown): void {
  try {
    console.log(`${formula} | ${cells(run())}`);
  } catch (error) {
    if (!(error instanceof Error) || typeof error.cause !== "string") {
      throw error;
    }
    console.log(`${formula} | ${error.cause} ${error.message.slice(error.cause.length + 1)}`);
  }
}

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: example.ts <path of the wasm module>");
}
setEngine(await load(readFileSync(path)));

row("=QMC.VAN_DER_CORPUT(5)", () => VAN_DER_CORPUT(5));
row("=QMC.RADICAL_INVERSE(5, 3)", () => RADICAL_INVERSE(5, 3));
row("=QMC.MIX64(0)", () => MIX64(0));
row("=QMC.CENTERED_DISCREPANCY_SQUARED(A1:A2, 1)", () =>
  CENTERED_DISCREPANCY_SQUARED([[0.25], [0.75]], 1),
);
row("=QMC.LATTICE_POINT(3, 89, B1:B2, 2)", () => LATTICE_POINT(3, 89, [[1], [55]], 2));
row("=QMC.RADICAL_INVERSE(5, 1)", () => RADICAL_INVERSE(5, 1));
row("=QMC.LATTICE_POINT(0, 7, <16777217 cells>, 1)", () =>
  LATTICE_POINT(0, 7, [new Array<number>(16777217).fill(1)], 1),
);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
