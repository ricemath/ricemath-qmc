# ricemath-qmc for MATLAB and Octave

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> d52e36ee00c0f0ba36cfdec48bbeb2f7622c17ec

Not in this language: `batch_kernel`, `l2_star_discrepancy_squared_batch`, `centered_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`, and `mixture_discrepancy_squared_batch` are in the Rust library only.

`ricemath-qmc` makes quasi-random points. Quasi-random points spread out more evenly than random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. A point is a list of numbers. Each number is at least 0 and below 1. The MATLAB and Octave package gives you the same points as the Rust library. Every result comes from the C library of `ricemath-qmc`.

## Install

The package works with Octave 8.0.0 or later on Linux. It also works with MATLAB, but you must build it with your own MATLAB licence. The package is not on a public package list yet. You build it from the source checkout.

You need Rust, Python 3, Octave development headers and `mkoctfile`. Run these commands from the checkout root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-qmc-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_qmc_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_qmc_mex.mex
```

To use the functions in Octave without an install, add the paths (this is the import line):

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install the Octave package, run this in Octave:

```matlab
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_qmc_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-qmc');
```

`build_pkg` needs an output directory outside the checkout. It returns the path of `ricemath-qmc-<version>.tar.gz`. The package is for the Octave version and platform that built the MEX file. Build it again for another platform. To remove the package, run `pkg uninstall -local ricemath-qmc`.

In MATLAB, build the same C library, then run this on Linux from the checkout root. A C compiler must be set up for `mex`.

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_qmc_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_qmc_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

On other systems, use the Rust static library and the linker flags of that system. The tests run only with Octave. The MATLAB build is not tested here.

## Quick start

This program makes points and measures how even they are. It prints the result.

```matlab
% EXAMPLE Generate points and calculate a discrepancy through the C library.
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.qmc.radical_inverse(uint64(5), 3);
fprintf('radical inverse: %.12g\n', x);
p = ricemath.qmc.halton_point(uint64(5), 2);
fprintf('Halton point: %.12g %.12g\n', p);
s = ricemath.qmc.sobol_point(uint64(5), 2, 'single');
fprintf('Sobol point (single): %.12g %.12g\n', s);
l = ricemath.qmc.lattice_point(uint64(5), uint64(8), uint64([1, 3]));
fprintf('lattice point: %.12g %.12g\n', l);
d = ricemath.qmc.centered_discrepancy_squared(p, 2);
fprintf('centered discrepancy squared: %.12g\n', d);
[result, err] = ricemath.qmc.radical_inverse(uint64(5), 1);
assert(isempty(result));
fprintf('error (%s, %.12g): %s\n', err.kind_name, err.status, err.message);
```

The program prints this:

<!-- expected output of matlab/examples/example.m -->
```text
radical inverse: 0.777777777778
Halton point: 0.625 0.777777777778
Sobol point (single): 0.625 0.125
lattice point: 0.625 0.875
centered discrepancy squared: 0.290147569444
error (invalid_input, 513): invalid input base: must be at least 2
```

This short program catches an error. Base 1 is not allowed, so the call fails and `catch` runs:

```matlab
try
    ricemath.qmc.radical_inverse(uint64(5), 1);
catch err
    disp(err.identifier);
end
```

It prints `ricemath:qmc:invalid_input`.

## Functions

All calls are in `ricemath.qmc`. Arguments are positional. Add `'single'` as the last argument to get a `single` result from a function with a float result. If an input is `single`, the result is `single` too. Without these, float results are `double`. Use `uint64` for whole numbers above 2^53, because a `double` loses bits. All numbers have no unit. Octave and MATLAB give the same results from these functions.

A function with a vector result gives a column. A scalar function broadcasts size-1 dimensions and gives that shape.


| Function | Result |
|---|---|
| [`cbc_generator`](#cbc_generator) | Structure: `generator` (uint64 column), `criterion` (float scalar) |
| [`centered_discrepancy_squared`](#centered_discrepancy_squared) | Float scalar; `_squared` returns the square |
| [`digital_shift_sobol_point`](#digital_shift_sobol_point) | Float column of coordinates |
| [`dimension_seed`](#dimension_seed) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`embedded_lattice_point`](#embedded_lattice_point) | Float column of coordinates |
| [`embedded_lattice_point_u64`](#embedded_lattice_point_u64) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`halton_point`](#halton_point) | Float column of coordinates |
| [`halton_points`](#halton_points) | Float column of coordinates |
| [`hammersley_point`](#hammersley_point) | Float column of coordinates |
| [`interlaced_sobol_point`](#interlaced_sobol_point) | Float column of coordinates |
| [`interlaced_sobol_point_u64`](#interlaced_sobol_point_u64) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`korobov_generator`](#korobov_generator) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`l2_star_discrepancy_squared`](#l2_star_discrepancy_squared) | Float scalar; `_squared` returns the square |
| [`lattice_criterion`](#lattice_criterion) | Float scalar; `_squared` returns the square |
| [`lattice_point`](#lattice_point) | Float column of coordinates |
| [`leaped_halton_point`](#leaped_halton_point) | Float column of coordinates |
| [`lms_sobol_point`](#lms_sobol_point) | Float column of coordinates |
| [`lms_sobol_point_u64`](#lms_sobol_point_u64) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`mix64`](#mix64) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`mixture_discrepancy_squared`](#mixture_discrepancy_squared) | Float scalar; `_squared` returns the square |
| [`nth_prime`](#nth_prime) | uint32 prime, broadcast shape |
| [`owen_scramble_u64`](#owen_scramble_u64) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`owen_sobol_point`](#owen_sobol_point) | Float column of coordinates |
| [`owen_van_der_corput`](#owen_van_der_corput) | Float, broadcast shape |
| [`permuted_halton_point`](#permuted_halton_point) | Float column of coordinates |
| [`permuted_radical_inverse`](#permuted_radical_inverse) | Float, broadcast shape |
| [`radical_inverse`](#radical_inverse) | Float, broadcast shape |
| [`radical_inverse_exact`](#radical_inverse_exact) | Structure: `num_lo`, `num_hi`, `den_lo`, `den_hi` (uint64 halves) |
| [`scrambled_halton_point`](#scrambled_halton_point) | Float column of coordinates |
| [`scrambled_radical_inverse`](#scrambled_radical_inverse) | Float, broadcast shape |
| [`shifted_lattice_point`](#shifted_lattice_point) | Float column of coordinates |
| [`sobol_point`](#sobol_point) | Float column of coordinates |
| [`sobol_point_u64`](#sobol_point_u64) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`sobol_point_u64_with`](#sobol_point_u64_with) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`sobol_point_with`](#sobol_point_with) | Float column of coordinates |
| [`sobol_points_with`](#sobol_points_with) | Float column of coordinates |
| [`sobol_table_init`](#sobol_table_init) | Table structure: `dim`, `storage` (uint64); pass unchanged to `_with` calls |
| [`star_discrepancy_1d`](#star_discrepancy_1d) | Float scalar; `_squared` returns the square |
| [`star_discrepancy_2d`](#star_discrepancy_2d) | Float scalar; `_squared` returns the square |
| [`symmetric_discrepancy_squared`](#symmetric_discrepancy_squared) | Float scalar; `_squared` returns the square |
| [`unanchored_discrepancy_squared`](#unanchored_discrepancy_squared) | Float scalar; `_squared` returns the square |
| [`unit_from_u64`](#unit_from_u64) | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| [`van_der_corput`](#van_der_corput) | Float, broadcast shape |
| [`version`](#version) | Version character vector |
| [`weighted_centered_discrepancy_squared`](#weighted_centered_discrepancy_squared) | Float scalar; `_squared` returns the square |
| [`weighted_l2_star_discrepancy_squared`](#weighted_l2_star_discrepancy_squared) | Float scalar; `_squared` returns the square |
| [`wrap_around_discrepancy_squared`](#wrap_around_discrepancy_squared) | Float scalar; `_squared` returns the square |

### `cbc_generator`
**In plain words:** Finds a generating vector for a lattice rule, one dimension at a time, so that the error measure stays small. Use it when you need a good vector for your own count of points and your own weights.

**Call:** `ricemath.qmc.cbc_generator(n_points, weights)`. Use `[result, err] = ricemath.qmc.cbc_generator(n_points, weights)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_points` | uint64 | none | Total count of points of the rule. | 1 or more |
| `weights` | double vector | none | Weight of each dimension. | Each 0 or more |

**Result:** Structure: `generator` (uint64 column), `criterion` (float scalar). No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.cbc_generator(n_points, weights);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `centered_discrepancy_squared`
**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Call:** `ricemath.qmc.centered_discrepancy_squared(points, dim)`. Use `[result, err] = ricemath.qmc.centered_discrepancy_squared(points, dim)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
p = ricemath.qmc.halton_point(uint64(5), 2);
d = ricemath.qmc.centered_discrepancy_squared(p, 2);
fprintf('%.12g\n', d);
```
It prints:
```text
0.290147569444
```
**Method:** It sums closed-form terms over all points and all pairs of points.

### `digital_shift_sobol_point`
**In plain words:** Gives one Sobol point with a random digital shift from a seed. Use it to make many different but equally good sets.

**Call:** `ricemath.qmc.digital_shift_sobol_point(n, seed, out_len)`. Use `[result, err] = ricemath.qmc.digital_shift_sobol_point(n, seed, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.digital_shift_sobol_point(n, seed, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `dimension_seed`
**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Call:** `ricemath.qmc.dimension_seed(seed, j)`. Use `[result, err] = ricemath.qmc.dimension_seed(seed, j)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |
| `j` | uint64 | none | Place in a list, counted from 0. | 0 to 999 (dimension_seed: 0 to 2^32-1) |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.dimension_seed(seed, j);
```

The printed output of this call is not recorded here yet.

**Method:** It mixes the main key with the mixed place number.

### `embedded_lattice_point`
**In plain words:** Gives one point of an embedded lattice rule. The first 2^k points of the rule are also a good rule for each k. Use it when you want to add points in steps of doubling.

**Call:** `ricemath.qmc.embedded_lattice_point(i, m_max, generator)`. Use `[result, err] = ricemath.qmc.embedded_lattice_point(i, m_max, generator)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `i` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `m_max` | uint64 | none | Power of 2: the rule has 2^m_max points. | 1 to 63 |
| `generator` | uint64 vector | none | Generating vector, one whole number per dimension. | Each from 1 to n_points-1 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.embedded_lattice_point(i, m_max, generator);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `embedded_lattice_point_u64`
**In plain words:** Gives the same point as `embedded_lattice_point`, but as whole numbers. Each number is the coordinate times 2^m_max.

**Call:** `ricemath.qmc.embedded_lattice_point_u64(i, m_max, generator)`. Use `[result, err] = ricemath.qmc.embedded_lattice_point_u64(i, m_max, generator)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `i` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `m_max` | uint64 | none | Power of 2: the rule has 2^m_max points. | 1 to 63 |
| `generator` | uint64 vector | none | Generating vector, one whole number per dimension. | Each from 1 to n_points-1 |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.embedded_lattice_point_u64(i, m_max, generator);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `halton_point`
**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Call:** `ricemath.qmc.halton_point(n, out_len)`. Use `[result, err] = ricemath.qmc.halton_point(n, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
p = ricemath.qmc.halton_point(uint64(5), 2);
fprintf('%.12g %.12g\n', p);
```
It prints:
```text
0.625 0.777777777778
```
**Method:** It takes the radical inverse of the index in the prime base of each place.

### `halton_points`
**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Call:** `ricemath.qmc.halton_points(start, dim, out_len)`. Use `[result, err] = ricemath.qmc.halton_points(start, dim, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `start` | uint64 | none | Index of the first point. | 0 to 2^64-1 |
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.halton_points(start, dim, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the single-point rule for each row.

### `hammersley_point`
**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Call:** `ricemath.qmc.hammersley_point(i, n_points, out_len)`. Use `[result, err] = ricemath.qmc.hammersley_point(i, n_points, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `i` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `n_points` | uint64 | none | Total count of points of the rule. | 1 or more |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.hammersley_point(i, n_points, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### `interlaced_sobol_point`
**In plain words:** Gives one point of an interlaced Sobol sequence. Use it when your function is smooth and you want a faster drop of the error.

**Call:** `ricemath.qmc.interlaced_sobol_point(n, alpha, out_len)`. Use `[result, err] = ricemath.qmc.interlaced_sobol_point(n, alpha, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `alpha` | uint64 | none | Interlacing factor. | 1 or more |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.interlaced_sobol_point(n, alpha, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `interlaced_sobol_point_u64`
**In plain words:** Gives the same point as `interlaced_sobol_point`, but as fixed-point whole numbers.

**Call:** `ricemath.qmc.interlaced_sobol_point_u64(n, alpha, out_len)`. Use `[result, err] = ricemath.qmc.interlaced_sobol_point_u64(n, alpha, out_len)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `alpha` | uint64 | none | Interlacing factor. | 1 or more |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.interlaced_sobol_point_u64(n, alpha, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `korobov_generator`
**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Call:** `ricemath.qmc.korobov_generator(a, n_points, out_len)`. Use `[result, err] = ricemath.qmc.korobov_generator(a, n_points, out_len)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uint64 | none | Multiplier of the Korobov vector. | 1 to n_points-1 |
| `n_points` | uint64 | none | Total count of points of the rule. | 1 or more |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.korobov_generator(a, n_points, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### `l2_star_discrepancy_squared`
**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Call:** `ricemath.qmc.l2_star_discrepancy_squared(points, dim)`. Use `[result, err] = ricemath.qmc.l2_star_discrepancy_squared(points, dim)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.l2_star_discrepancy_squared(points, dim);
```

The printed output of this call is not recorded here yet.

**Method:** It sums closed-form terms over all points and all pairs of points.

### `lattice_criterion`
**In plain words:** Gives the error measure of a lattice rule. A smaller number means a better rule. Use it to compare generating vectors.

**Call:** `ricemath.qmc.lattice_criterion(n_points, generator, weights)`. Use `[result, err] = ricemath.qmc.lattice_criterion(n_points, generator, weights)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_points` | uint64 | none | Total count of points of the rule. | 1 or more |
| `generator` | uint64 vector | none | Generating vector, one whole number per dimension. | Each from 1 to n_points-1 |
| `weights` | double vector | none | Weight of each dimension. | Each 0 or more |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.lattice_criterion(n_points, generator, weights);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `lattice_point`
**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Call:** `ricemath.qmc.lattice_point(n, n_points, generator)`. Use `[result, err] = ricemath.qmc.lattice_point(n, n_points, generator)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `n_points` | uint64 | none | Total count of points of the rule. | 1 or more |
| `generator` | uint64 vector | none | Generating vector, one whole number per dimension. | Each from 1 to n_points-1 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
l = ricemath.qmc.lattice_point(uint64(5), uint64(8), uint64([1, 3]));
fprintf('%.12g %.12g\n', l);
```
It prints:
```text
0.625 0.875
```
**Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### `leaped_halton_point`
**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Call:** `ricemath.qmc.leaped_halton_point(n, leap, out_len)`. Use `[result, err] = ricemath.qmc.leaped_halton_point(n, leap, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `leap` | uint64 | none | Step between used indices. | 1 or more |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.leaped_halton_point(n, leap, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It multiplies the index by the step and takes the Halton point at that index.

### `lms_sobol_point`
**In plain words:** Gives one Sobol point after a linear matrix scramble from a seed. Use it to make many different but equally good sets.

**Call:** `ricemath.qmc.lms_sobol_point(n, seed, out_len)`. Use `[result, err] = ricemath.qmc.lms_sobol_point(n, seed, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.lms_sobol_point(n, seed, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `lms_sobol_point_u64`
**In plain words:** Gives the same point as `lms_sobol_point`, but as fixed-point whole numbers.

**Call:** `ricemath.qmc.lms_sobol_point_u64(n, seed, out_len)`. Use `[result, err] = ricemath.qmc.lms_sobol_point_u64(n, seed, out_len)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.lms_sobol_point_u64(n, seed, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `mix64`
**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Call:** `ricemath.qmc.mix64(x)`. Use `[result, err] = ricemath.qmc.mix64(x)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | uint64 | none | A whole number (fixed-point value). | 0 to 2^64-1 |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.mix64(x);
```

The printed output of this call is not recorded here yet.

**Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### `mixture_discrepancy_squared`
**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Call:** `ricemath.qmc.mixture_discrepancy_squared(points, dim)`. Use `[result, err] = ricemath.qmc.mixture_discrepancy_squared(points, dim)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.mixture_discrepancy_squared(points, dim);
```

The printed output of this call is not recorded here yet.

**Method:** It sums closed-form terms over all points and all pairs of points.

### `nth_prime`
**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Call:** `ricemath.qmc.nth_prime(j)`. Use `[result, err] = ricemath.qmc.nth_prime(j)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `j` | uint64 | none | Place in a list, counted from 0. | 0 to 999 (dimension_seed: 0 to 2^32-1) |

**Result:** uint32 prime, broadcast shape. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.nth_prime(j);
```

The printed output of this call is not recorded here yet.

**Method:** It reads the number from a fixed table of the first 1000 primes.

### `owen_scramble_u64`
**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Call:** `ricemath.qmc.owen_scramble_u64(x, seed)`. Use `[result, err] = ricemath.qmc.owen_scramble_u64(x, seed)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | uint64 | none | A whole number (fixed-point value). | 0 to 2^64-1 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.owen_scramble_u64(x, seed);
```

The printed output of this call is not recorded here yet.

**Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### `owen_sobol_point`
**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Call:** `ricemath.qmc.owen_sobol_point(n, seed, out_len)`. Use `[result, err] = ricemath.qmc.owen_sobol_point(n, seed, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.owen_sobol_point(n, seed, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

### `owen_van_der_corput`
**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Call:** `ricemath.qmc.owen_van_der_corput(n, seed)`. Use `[result, err] = ricemath.qmc.owen_van_der_corput(n, seed)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |

**Result:** Float, broadcast shape. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.owen_van_der_corput(n, seed);
```

The printed output of this call is not recorded here yet.

**Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### `permuted_halton_point`
**In plain words:** Gives one Halton point with the digits permuted by a seed. Use it to break patterns in high dimensions.

**Call:** `ricemath.qmc.permuted_halton_point(n, seed, out_len)`. Use `[result, err] = ricemath.qmc.permuted_halton_point(n, seed, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.permuted_halton_point(n, seed, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `permuted_radical_inverse`
**In plain words:** Gives the mirrored-digit number of an index, with the digits permuted by a seed. Use it to break patterns in one base.

**Call:** `ricemath.qmc.permuted_radical_inverse(n, base, seed)`. Use `[result, err] = ricemath.qmc.permuted_radical_inverse(n, base, seed)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `base` | uint64 | none | Base of the digits. | 2 to 4294967295 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |

**Result:** Float, broadcast shape. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.permuted_radical_inverse(n, base, seed);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `radical_inverse`
**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Call:** `ricemath.qmc.radical_inverse(n, base)`. Use `[result, err] = ricemath.qmc.radical_inverse(n, base)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `base` | uint64 | none | Base of the digits. | 2 to 4294967295 |

**Result:** Float, broadcast shape. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
x = ricemath.qmc.radical_inverse(uint64(5), 3);
fprintf('%.12g\n', x);
```
It prints:
```text
0.777777777778
```
**Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### `radical_inverse_exact`
**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Call:** `ricemath.qmc.radical_inverse_exact(n, base)`. Use `[result, err] = ricemath.qmc.radical_inverse_exact(n, base)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `base` | uint64 | none | Base of the digits. | 2 to 4294967295 |

**Result:** Structure: `num_lo`, `num_hi`, `den_lo`, `den_hi` (uint64 halves). No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.radical_inverse_exact(n, base);
```

The printed output of this call is not recorded here yet.

**Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### `scrambled_halton_point`
**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Call:** `ricemath.qmc.scrambled_halton_point(n, seed, out_len)`. Use `[result, err] = ricemath.qmc.scrambled_halton_point(n, seed, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.scrambled_halton_point(n, seed, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It scrambles each number with its own key from `dimension_seed`.

### `scrambled_radical_inverse`
**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Call:** `ricemath.qmc.scrambled_radical_inverse(n, base, seed)`. Use `[result, err] = ricemath.qmc.scrambled_radical_inverse(n, base, seed)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `base` | uint64 | none | Base of the digits. | 2 to 4294967295 |
| `seed` | uint64 | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64-1 |

**Result:** Float, broadcast shape. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.scrambled_radical_inverse(n, base, seed);
```

The printed output of this call is not recorded here yet.

**Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### `shifted_lattice_point`
**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Call:** `ricemath.qmc.shifted_lattice_point(n, n_points, generator, shift)`. Use `[result, err] = ricemath.qmc.shifted_lattice_point(n, n_points, generator, shift)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `n_points` | uint64 | none | Total count of points of the rule. | 1 or more |
| `generator` | uint64 vector | none | Generating vector, one whole number per dimension. | Each from 1 to n_points-1 |
| `shift` | double vector | none | Shift modulo one, one number per dimension. | Each from 0 up to, not including, 1 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.shifted_lattice_point(n, n_points, generator, shift);
```

The printed output of this call is not recorded here yet.

**Method:** It takes the lattice point, adds the shift and drops the whole part.

### `sobol_point`
**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Call:** `ricemath.qmc.sobol_point(n, out_len)`. Use `[result, err] = ricemath.qmc.sobol_point(n, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
s = ricemath.qmc.sobol_point(uint64(5), 2, 'single');
fprintf('%.12g %.12g\n', s);
```
It prints:
```text
0.625 0.125
```
**Method:** It makes the fixed-point point and cuts it to the float type.

### `sobol_point_u64`
**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Call:** `ricemath.qmc.sobol_point_u64(n, out_len)`. Use `[result, err] = ricemath.qmc.sobol_point_u64(n, out_len)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.sobol_point_u64(n, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.

### `sobol_point_u64_with`
**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Call:** `ricemath.qmc.sobol_point_u64_with(table, n, out_len)`. Use `[result, err] = ricemath.qmc.sobol_point_u64_with(table, n, out_len)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | struct | none | Table from sobol_table_init. Pass it unchanged. | Made by sobol_table_init |
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.sobol_point_u64_with(table, n, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It combines the stored direction numbers with the exclusive-or operation.

### `sobol_point_with`
**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Call:** `ricemath.qmc.sobol_point_with(table, n, out_len)`. Use `[result, err] = ricemath.qmc.sobol_point_with(table, n, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | struct | none | Table from sobol_table_init. Pass it unchanged. | Made by sobol_table_init |
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.sobol_point_with(table, n, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### `sobol_points_with`
**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Call:** `ricemath.qmc.sobol_points_with(table, start, count, out_len)`. Use `[result, err] = ricemath.qmc.sobol_points_with(table, start, count, out_len)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | struct | none | Table from sobol_table_init. Pass it unchanged. | Made by sobol_table_init |
| `start` | uint64 | none | Index of the first point. | 0 to 2^64-1 |
| `count` | uint64 | none | Count of points. | 0 or more |
| `out_len` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float column of coordinates. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.sobol_points_with(table, start, count, out_len);
```

The printed output of this call is not recorded here yet.

**Method:** It makes each point from the stored numbers and cuts it to the float type.

### `sobol_table_init`
**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Call:** `ricemath.qmc.sobol_table_init(dim)`. Use `[result, err] = ricemath.qmc.sobol_table_init(dim)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Table structure: `dim`, `storage` (uint64); pass unchanged to `_with` calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.sobol_table_init(dim);
```

The printed output of this call is not recorded here yet.

**Method:** It computes the direction numbers once and stores them in an array.

Not in this language: SobolTable::new (use `sobol_table_init`).

### `star_discrepancy_1d`
**In plain words:** Gives the star discrepancy of points on a line. Use it to check how even 1-dimension points are.

**Call:** `ricemath.qmc.star_discrepancy_1d(points)`. Use `[result, err] = ricemath.qmc.star_discrepancy_1d(points)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.star_discrepancy_1d(points);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `star_discrepancy_2d`
**In plain words:** Gives the star discrepancy of points in a square. Use it to check how even 2-dimension points are.

**Call:** `ricemath.qmc.star_discrepancy_2d(points)`. Use `[result, err] = ricemath.qmc.star_discrepancy_2d(points)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.star_discrepancy_2d(points);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `symmetric_discrepancy_squared`
**In plain words:** Gives the squared symmetric discrepancy of a point set. A smaller number means a more even set.

**Call:** `ricemath.qmc.symmetric_discrepancy_squared(points, dim)`. Use `[result, err] = ricemath.qmc.symmetric_discrepancy_squared(points, dim)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.symmetric_discrepancy_squared(points, dim);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `unanchored_discrepancy_squared`
**In plain words:** Gives the squared unanchored discrepancy of a point set. A smaller number means a more even set.

**Call:** `ricemath.qmc.unanchored_discrepancy_squared(points, dim)`. Use `[result, err] = ricemath.qmc.unanchored_discrepancy_squared(points, dim)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.unanchored_discrepancy_squared(points, dim);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `unit_from_u64`
**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Call:** `ricemath.qmc.unit_from_u64(x)`. Use `[result, err] = ricemath.qmc.unit_from_u64(x)` to get an error structure instead of an exception.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | uint64 | none | A whole number (fixed-point value). | 0 to 2^64-1 |

**Result:** uint64 values; column for buffer calls, broadcast shape for scalar calls. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.unit_from_u64(x);
```

The printed output of this call is not recorded here yet.

**Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

### `van_der_corput`
**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Call:** `ricemath.qmc.van_der_corput(n)`. Use `[result, err] = ricemath.qmc.van_der_corput(n)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | uint64 | none | Index of the point, counted from 0. | 0 to 2^64-1 |

**Result:** Float, broadcast shape. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.van_der_corput(n);
```

The printed output of this call is not recorded here yet.

**Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### `version`
**In plain words:** Gives the version of the library as text. Use it to see which build you run.

**Call:** `ricemath.qmc.version()`. Use `[result, err] = ricemath.qmc.version()` to get an error structure instead of an exception.

**Inputs:** none.

**Result:** Version character vector. No unit.

**Errors:** none. This function has one output and cannot fail.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.version();
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `weighted_centered_discrepancy_squared`
**In plain words:** Gives the squared centered discrepancy of a point set, with a weight for each dimension.

**Call:** `ricemath.qmc.weighted_centered_discrepancy_squared(points, dim, weights)`. Use `[result, err] = ricemath.qmc.weighted_centered_discrepancy_squared(points, dim, weights)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |
| `weights` | double vector | none | Weight of each dimension. | Each 0 or more |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.weighted_centered_discrepancy_squared(points, dim, weights);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `weighted_l2_star_discrepancy_squared`
**In plain words:** Gives the squared L2 star discrepancy of a point set, with a weight for each dimension. Use it when some dimensions matter more.

**Call:** `ricemath.qmc.weighted_l2_star_discrepancy_squared(points, dim, weights)`. Use `[result, err] = ricemath.qmc.weighted_l2_star_discrepancy_squared(points, dim, weights)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |
| `weights` | double vector | none | Weight of each dimension. | Each 0 or more |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.weighted_l2_star_discrepancy_squared(points, dim, weights);
```

The printed output of this call is not recorded here yet.

**Method:** It calls the C library function of the same name and returns its result.

### `wrap_around_discrepancy_squared`
**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Call:** `ricemath.qmc.wrap_around_discrepancy_squared(points, dim)`. Use `[result, err] = ricemath.qmc.wrap_around_discrepancy_squared(points, dim)` to get an error structure instead of an exception. Add `'single'` as the last argument for a `single` result.

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `points` | double column | none | Points, one point after another (flat column, N*dim numbers). | Each from 0 to 1; length is a multiple of dim |
| `dim` | uint64 | none | Dimension: the count of numbers in one point. | 1 to 1000 |

**Result:** Float scalar; `_squared` returns the square. No unit.

**Errors:** a value out of range gives the identifier `ricemath:qmc:invalid_input` (for example `base` below 2). A vector of the wrong length gives `ricemath:qmc:length_mismatch`. The identifiers `ricemath:qmc:null_pointer`, `ricemath:qmc:panic` and `ricemath:qmc:unknown_error` show a fault in the library: report them. To fix `invalid_input`, read the Limits column and the `reason` field of the error. Catch the error with `try` and `catch`, or use two outputs.

**Example:**
```matlab
% Replace each argument with your own value from the Inputs table.
result = ricemath.qmc.wrap_around_discrepancy_squared(points, dim);
```

The printed output of this call is not recorded here yet.

**Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

## Errors

A call with one output throws an error. The identifier is `ricemath:qmc:<kind>`. The kinds are `invalid_input`, `length_mismatch`, `null_pointer`, `panic` and `unknown_error`.

A call with two outputs gives `result = []` and an error structure. When the call works, `err = []`. The fields are `status`, `kind_name`, `field`, `reason` and `message`. The fields `expected`, `found`, `index`, `expected_value` and `found_value` are present only when the library sets them. A wrong argument type or shape always throws `ricemath:qmc:invalid_input`, even with two outputs.

```matlab
[result, err] = ricemath.qmc.radical_inverse(uint64(5), 1);
disp(err.kind_name);
```

## Number types

Indices, seeds, bases and counts are whole numbers from 0 up. Use `uint64` for a value above 2^53. A `double` cannot hold all 64 bits. A `single` input, or the last argument `'single'`, gives a `single` result. The `_u64` functions give `uint64` values. A fixed-point value `x` stands for `x` divided by 2^64. `radical_inverse_exact` gives numerator and denominator as `hi * 2^64 + lo`.

## Accuracy

A point function cuts an exact fraction down to the float type. It does not round. So a result never reaches 1, and the bits are the same on every platform. Integer results keep all 64 bits. Discrepancy functions use float arithmetic, so another compiler setting can change the last bits. The Sobol table is made by this library, and its quality in high dimensions is not tuned. Affine Halton digit scrambling does not pick a permutation evenly from all permutations.

## Release notes

The MATLAB and Octave package is new in this release. It is not on a public package list yet.

## Help

Read the [C page](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) for the integer bounds and the checks of each argument.

## Technical notes

The tests run every `matlab/tests/test_*.m` file with `matlab/tests/run_tests.m` in Octave. `test_docs.m` runs the Quick start program and compares its output to this page. It checks that every public function has a section with the seven fields. `test_pkg.m` builds and installs the package in a temporary prefix. MATLAB `checkcode` and the MATLAB build are owner steps and the gate does not run them.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
