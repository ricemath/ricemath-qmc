# pyrmathqmc

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly than random points. These points are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. For example, a builder wants to test a roof design. The builder picks 1000 combinations of span, slope and load. The points cover the range of combinations without big gaps. A person who writes software uses the library, for example an engineer, a scientist or a data analyst. The library gives the same points on every computer. It needs no other library.

`pyrmathqmc` is the Python package of this library. It is for people who write Python. You do not need to know Rust.

## Install

```sh
pip install pyrmathqmc
```

The package needs Python 3.11 or later.
The wheels are for these platforms:

- Linux: x86_64 and aarch64.
- macOS: x86_64 and arm64.
- Windows: x86_64.

A wheel has no runtime dependency.
Then use this line in your program:

```python
import pyrmathqmc as q
```

For more, read the [install guide](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python-notes.md).
The [Python document](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python.md) says how the package works inside.

## Quick start

This program gets a result. It makes one Halton point, one Sobol point and eight Halton points in two dimensions. Then it calculates the squared L2-star discrepancy of the eight points.

```python
import pyrmathqmc as q

print(q.halton_point(5, 3))
print(q.sobol_point(3, 3))
points = [x for n in range(8) for x in q.halton_point(n, 2)]
print(q.l2_star_discrepancy_squared(points, 2))
```

It prints this:

```text
[0.625, 0.7777777777777777, 0.039999999999999994]
[0.75, 0.25, 0.75]
0.0162278163580247
```

This program shows an error. The base of a radical inverse must be 2 or more, so the call fails.

```python
import pyrmathqmc as q

try:
    q.radical_inverse(5, 1)
except q.InvalidInputError as error:
    print(error.kind_name)
    print(error.name)
    print(error.reason)
    print(error.status)
    print(isinstance(error, ValueError))
```

It prints this:

```text
invalid_input
base
must be at least 2
513
True
```

## Functions

Pass arguments by position or by name. Most functions with a `float` result also have an `_f32` form. An `_f32` function calculates in `f32` and returns the exact `f32` values as Python floats. Click a name to read its section.

- Radical inverses and van der Corput: [`radical_inverse`](#radical_inverse), [`radical_inverse_exact`](#radical_inverse_exact), [`van_der_corput`](#van_der_corput), [`nth_prime`](#nth_prime).
- Halton: [`halton_point`](#halton_point), [`leaped_halton_point`](#leaped_halton_point).
- Scrambled and permuted Halton: [`scrambled_radical_inverse`](#scrambled_radical_inverse), [`scrambled_halton_point`](#scrambled_halton_point), [`permuted_radical_inverse`](#permuted_radical_inverse), [`permuted_halton_point`](#permuted_halton_point).
- Sobol: [`sobol_point`](#sobol_point), [`sobol_point_u64`](#sobol_point_u64), [`interlaced_sobol_point`](#interlaced_sobol_point), [`interlaced_sobol_point_u64`](#interlaced_sobol_point_u64).
- Sobol with a table: [`sobol_table_init`](#sobol_table_init), [`sobol_point_with`](#sobol_point_with), [`sobol_point_u64_with`](#sobol_point_u64_with), [`sobol_points_with`](#sobol_points_with).
- Scrambled Sobol: [`owen_sobol_point`](#owen_sobol_point), [`digital_shift_sobol_point`](#digital_shift_sobol_point), [`lms_sobol_point`](#lms_sobol_point), [`lms_sobol_point_u64`](#lms_sobol_point_u64).
- Owen scrambling of values: [`owen_scramble_u64`](#owen_scramble_u64), [`owen_van_der_corput`](#owen_van_der_corput).
- Rank-1 lattice points: [`lattice_point`](#lattice_point), [`shifted_lattice_point`](#shifted_lattice_point), [`embedded_lattice_point`](#embedded_lattice_point), [`embedded_lattice_point_u64`](#embedded_lattice_point_u64).
- Lattice generators: [`korobov_generator`](#korobov_generator), [`cbc_generator`](#cbc_generator), [`lattice_criterion`](#lattice_criterion).
- Squared discrepancies: [`l2_star_discrepancy_squared`](#l2_star_discrepancy_squared), [`centered_discrepancy_squared`](#centered_discrepancy_squared), [`wrap_around_discrepancy_squared`](#wrap_around_discrepancy_squared), [`mixture_discrepancy_squared`](#mixture_discrepancy_squared), [`symmetric_discrepancy_squared`](#symmetric_discrepancy_squared), [`unanchored_discrepancy_squared`](#unanchored_discrepancy_squared).
- Weighted squared discrepancies: [`weighted_l2_star_discrepancy_squared`](#weighted_l2_star_discrepancy_squared), [`weighted_centered_discrepancy_squared`](#weighted_centered_discrepancy_squared).
- Star discrepancy in one or two dimensions: [`star_discrepancy_1d`](#star_discrepancy_1d), [`star_discrepancy_2d`](#star_discrepancy_2d).
- Seeds and conversion: [`mix64`](#mix64), [`dimension_seed`](#dimension_seed), [`unit_from_u64`](#unit_from_u64).

Not in this language: `halton_points`, `hammersley_point`, `SobolTable::new`. Use `halton_point` in a loop and `sobol_table_init`.

The result class `CbcGenerator` is described in [`cbc_generator`](#cbc_generator). The result class `SobolTable` is described in [`sobol_table_init`](#sobol_table_init).

### `radical_inverse`

- **In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

- **Call:** `radical_inverse(n: int, base: int) -> float`. The `_f32` form is `radical_inverse_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `base` | `int` | digit base | The base in which the digits of the index are written. | 2 to 4294967295 |

- **Result:** A `float` from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `base` is below 2. | Use `base` of 2 or more. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.radical_inverse(5, 3))
  ```

  This prints:

  ```text
  0.7777777777777777
  ```

- **Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### `radical_inverse_exact`

- **In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

- **Call:** `radical_inverse_exact(n: int, base: int) -> tuple[int, int]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `base` | `int` | digit base | The base in which the digits of the index are written. | 2 to 4294967295 |

- **Result:** A `tuple[int, int]`: numerator and denominator of an exact fraction from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `base` is below 2. | Use `base` of 2 or more. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.radical_inverse_exact(6, 2))
  ```

  This prints:

  ```text
  (3, 8)
  ```

- **Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### `van_der_corput`

- **In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

- **Call:** `van_der_corput(n: int) -> float`. The `_f32` form is `van_der_corput_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |

- **Result:** A `float` from 0 up to, but not including, 1.
- **Errors:** None for an integer in the stated limits.
- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.van_der_corput(6))
  ```

  This prints:

  ```text
  0.375
  ```

- **Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### `nth_prime`

- **In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

- **Call:** `nth_prime(j: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `j` | `int` | place | Place in the list of primes. Place 0 is the prime 2. | 0 to 999 |

- **Result:** An `int`: the prime at place `j`. Place 0 gives 2.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `j` is 1000 or more. | Use `j` from 0 to 999. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.nth_prime(10))
  ```

  This prints:

  ```text
  31
  ```

- **Method:** It reads the number from a fixed table of the first 1000 primes.

### `halton_point`

- **In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

- **Call:** `halton_point(n: int, out: int) -> list[float]`. The `_f32` form is `halton_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.halton_point(5, 3))
  ```

  This prints:

  ```text
  [0.625, 0.7777777777777777, 0.039999999999999994]
  ```

- **Method:** It takes the radical inverse of the index in the prime base of each place.

### `leaped_halton_point`

- **In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

- **Call:** `leaped_halton_point(n: int, leap: int, out: int) -> list[float]`. The `_f32` form is `leaped_halton_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `leap` | `int` | index step | The index is multiplied by this number before the point is made. | 1 or more |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `leap` is 0. | Use `leap` of 1 or more. |
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.leaped_halton_point(5, 3, 2))
  ```

  This prints:

  ```text
  [0.9375, 0.25925925925925924]
  ```

- **Method:** It multiplies the index by the step and takes the Halton point at that index.

### `scrambled_radical_inverse`

- **In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

- **Call:** `scrambled_radical_inverse(n: int, base: int, seed: int) -> float`. The `_f32` form is `scrambled_radical_inverse_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `base` | `int` | digit base | The base in which the digits of the index are written. | 2 to 4294967295 |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |

- **Result:** A `float` from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `base` is below 2. | Use `base` of 2 or more. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.scrambled_radical_inverse(5, 3, 7))
  ```

  This prints:

  ```text
  0.019873530897295242
  ```

- **Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### `scrambled_halton_point`

- **In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

- **Call:** `scrambled_halton_point(n: int, seed: int, out: int) -> list[float]`. The `_f32` form is `scrambled_halton_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.scrambled_halton_point(5, 7, 3))
  ```

  This prints:

  ```text
  [0.9948996415087387, 0.5540725379887089, 0.045874924271234574]
  ```

- **Method:** It scrambles each number with its own key from `dimension_seed`.

### `permuted_radical_inverse`

- **In plain words:** Gives the mirrored-digit number of an index in a prime base, with the digits shuffled by a seed. Use it to break the patterns of a plain radical inverse.

- **Call:** `permuted_radical_inverse(n: int, base: int, seed: int) -> float`. The `_f32` form is `permuted_radical_inverse_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `base` | `int` | digit base | The base in which the digits of the index are written. | One of the first 54 primes (2 to 251) |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |

- **Result:** A `float` from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `base` is not one of the first 54 primes. | Use a prime from 2 to 251. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.permuted_radical_inverse(5, 3, 42))
  ```

  This prints:

  ```text
  0.4203549168667342
  ```

- **Method:** It applies a Fisher–Yates permutation to every digit of the index, also to the zero digits above the last digit.

### `permuted_halton_point`

- **In plain words:** Gives one Halton point with the digits shuffled by a seed. Use it when plain Halton points show patterns.

- **Call:** `permuted_halton_point(n: int, seed: int, out: int) -> list[float]`. The `_f32` form is `permuted_halton_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.permuted_halton_point(5, 42, 3))
  ```

  This prints:

  ```text
  [0.9405376324566481, 0.14313704987179057, 0.8471782143155918]
  ```

- **Method:** It applies a Fisher–Yates permutation to every digit, with its own permutation for each prime base.

### `sobol_point`

- **In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

- **Call:** `sobol_point(n: int, out: int) -> list[float]`. The `_f32` form is `sobol_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.sobol_point(5, 3))
  ```

  This prints:

  ```text
  [0.625, 0.125, 0.375]
  ```

- **Method:** It makes the fixed-point point and cuts it to the float type.

### `sobol_point_u64`

- **In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

- **Call:** `sobol_point_u64(n: int, out: int) -> list[int]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[int]` with `out` fixed-point whole numbers. The whole number `x` stands for `x` divided by 2^64.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.sobol_point_u64(5, 3))
  ```

  This prints:

  ```text
  [11529215046068469760, 2305843009213693952, 6917529027641081856]
  ```

- **Method:** It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.

### `interlaced_sobol_point`

- **In plain words:** Gives one Sobol point with interlaced digits. Use it for smooth functions. The interlacing factor `alpha` sets the order.

- **Call:** `interlaced_sobol_point(n: int, alpha: int, out: int) -> list[float]`. The `_f32` form is `interlaced_sobol_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `alpha` | `int` | none | Interlacing factor. | 1 to 4 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `alpha` is below 1 or above 4. | Use `alpha` from 1 to 4. |
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.interlaced_sobol_point(5, 2, 3))
  ```

  This prints:

  ```text
  [0.546875, 0.234375, 0.796875]
  ```

- **Method:** It interlaces the digits of `alpha` Sobol coordinates into one coordinate (a higher-order digital net).

### `interlaced_sobol_point_u64`

- **In plain words:** Gives the same point as `interlaced_sobol_point`, as fixed-point whole numbers. Use it when you need all the bits.

- **Call:** `interlaced_sobol_point_u64(n: int, alpha: int, out: int) -> list[int]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `alpha` | `int` | none | Interlacing factor. | 1 to 4 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[int]` with `out` fixed-point whole numbers. The whole number `x` stands for `x` divided by 2^64.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `alpha` is below 1 or above 4. | Use `alpha` from 1 to 4. |
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.interlaced_sobol_point_u64(5, 2, 3))
  ```

  This prints:

  ```text
  [10088063165309911040, 4323455642275676160, 14699749183737298944]
  ```

- **Method:** It makes the same point as `interlaced_sobol_point` and gives the 64-bit fixed-point whole numbers.

### `sobol_table_init`

- **In plain words:** Builds the table of direction numbers for a Sobol sequence of a given dimension. Make the table once, then use it for many points.

- **Call:** `sobol_table_init(dim: int) -> SobolTable`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dim` | `int` | count of numbers | The dimension of the table. | 1 to 64 |

- **Result:** A `SobolTable` object. Pass it to `sobol_point_with`, `sobol_point_u64_with` and `sobol_points_with`. Keep the object while you use it.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `dim` is 0 or above 64. | Use `dim` from 1 to 64. |

- **Example:**

  ```python
  import pyrmathqmc as q

  t = q.sobol_table_init(3)
  print(type(t).__name__)
  ```

  This prints:

  ```text
  SobolTable
  ```

- **Method:** It builds the direction numbers with the own table of this library and keeps them in an object.

### `sobol_point_with`

- **In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

- **Call:** `sobol_point_with(table: SobolTable, n: int, out: int) -> list[float]`. The `_f32` form is `sobol_point_with_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `SobolTable` | none | A table from `sobol_table_init`. | The dimension of the table is at least `out` |
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is 0 or more than the dimension of the table. | Use `out` from 1 to the dimension of the table. |

- **Example:**

  ```python
  import pyrmathqmc as q

  t = q.sobol_table_init(3)
  print(q.sobol_point_with(t, 5, 3))
  ```

  This prints:

  ```text
  [0.625, 0.125, 0.375]
  ```

- **Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### `sobol_point_u64_with`

- **In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

- **Call:** `sobol_point_u64_with(table: SobolTable, n: int, out: int) -> list[int]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `SobolTable` | none | A table from `sobol_table_init`. | The dimension of the table is at least `out` |
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[int]` with `out` fixed-point whole numbers. The whole number `x` stands for `x` divided by 2^64.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is 0 or more than the dimension of the table. | Use `out` from 1 to the dimension of the table. |

- **Example:**

  ```python
  import pyrmathqmc as q

  t = q.sobol_table_init(3)
  print(q.sobol_point_u64_with(t, 5, 3))
  ```

  This prints:

  ```text
  [11529215046068469760, 2305843009213693952, 6917529027641081856]
  ```

- **Method:** It combines the stored direction numbers with the exclusive-or operation.

### `sobol_points_with`

- **In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

- **Call:** `sobol_points_with(table: SobolTable, start: int, count: int, out: int) -> list[float]`. The `_f32` form is `sobol_points_with_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `SobolTable` | none | A table from `sobol_table_init`. | The dimension of the table is at least `out` |
  | `start` | `int` | index | Index of the first point. | 0 to 2^64 − 1 |
  | `count` | `int` | count of points | How many points to make. | 1 or more |
  | `out` | `int` | count of numbers | Length of the flat result. | `count` times the dimension of the table |

- **Result:** A flat `list[float]` with `out` numbers. The coordinates of each point are next to each other. Each is from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `LengthMismatchError` (`ValueError`) | `out` is not `count` times the dimension of the table. | Set `out` to `count` times the dimension of the table. |

- **Example:**

  ```python
  import pyrmathqmc as q

  t = q.sobol_table_init(3)
  print(q.sobol_points_with(t, 0, 4, 12))
  ```

  This prints:

  ```text
  [0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 0.25, 0.75, 0.25, 0.75, 0.25, 0.75]
  ```

- **Method:** It makes each point from the stored numbers and cuts it to the float type.

### `owen_sobol_point`

- **In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

- **Call:** `owen_sobol_point(n: int, seed: int, out: int) -> list[float]`. The `_f32` form is `owen_sobol_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.owen_sobol_point(5, 1, 3))
  ```

  This prints:

  ```text
  [0.4197503947440014, 0.38331105496138607, 0.4662700684724619]
  ```

- **Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

### `digital_shift_sobol_point`

- **In plain words:** Gives one Sobol point that you moved by a random digital shift from a seed. Use it to get many different but equally good Sobol sets.

- **Call:** `digital_shift_sobol_point(n: int, seed: int, out: int) -> list[float]`. The `_f32` form is `digital_shift_sobol_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.digital_shift_sobol_point(5, 42, 3))
  ```

  This prints:

  ```text
  [0.5295641188100598, 0.9484871179702334, 0.6956197887973423]
  ```

- **Method:** It adds a random digital shift, made from the seed, to the bits of each Sobol coordinate.

### `lms_sobol_point`

- **In plain words:** Gives one Sobol point with a linear matrix scramble and a digital shift, from a seed. Use it to get many different Sobol sets for error estimates.

- **Call:** `lms_sobol_point(n: int, seed: int, out: int) -> list[float]`. The `_f32` form is `lms_sobol_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.lms_sobol_point(5, 42, 3))
  ```

  This prints:

  ```text
  [0.7255499130809904, 0.8801517270910658, 0.5537320255375]
  ```

- **Method:** It scrambles the Sobol bits with a random linear matrix and then adds a digital shift. Both come from the seed.

### `lms_sobol_point_u64`

- **In plain words:** Gives the same point as `lms_sobol_point`, as fixed-point whole numbers. Use it when you need all the bits.

- **Call:** `lms_sobol_point_u64(n: int, seed: int, out: int) -> list[int]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | 1 to 1000 |

- **Result:** A `list[int]` with `out` fixed-point whole numbers. The whole number `x` stands for `x` divided by 2^64.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `out` is below 1 or above 1000. | Use `out` from 1 to 1000. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.lms_sobol_point_u64(5, 42, 3))
  ```

  This prints:

  ```text
  [13384033559307240174, 16235933655682346099, 10214552960507066015]
  ```

- **Method:** It makes the same point as `lms_sobol_point` and gives the 64-bit fixed-point whole numbers.

### `owen_scramble_u64`

- **In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

- **Call:** `owen_scramble_u64(x: int, seed: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `int` | none | A whole number. | 0 to 2^64 − 1 |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |

- **Result:** An `int` from 0 to 2^64 − 1: the scrambled fixed-point number.
- **Errors:** None for an integer in the stated limits.
- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.owen_scramble_u64(5, 1))
  ```

  This prints:

  ```text
  16911414667428907855
  ```

- **Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### `owen_van_der_corput`

- **In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

- **Call:** `owen_van_der_corput(n: int, seed: int) -> float`. The `_f32` form is `owen_van_der_corput_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |

- **Result:** A `float` from 0 up to, but not including, 1.
- **Errors:** None for an integer in the stated limits.
- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.owen_van_der_corput(5, 1))
  ```

  This prints:

  ```text
  0.4745868820952175
  ```

- **Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### `lattice_point`

- **In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

- **Call:** `lattice_point(n: int, n_points: int, generator: Sequence[int], out: int) -> list[float]`. The `_f32` form is `lattice_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `n_points` | `int` | count of points | The count of points in the lattice rule. | 1 to 2^64 − 1 |
  | `generator` | `Sequence[int]` | none | The generating vector: one whole number for each dimension. | Its length is the same as `out` |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | At least 1 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `n_points` is 0. | Use `n_points` of 1 or more. |
  | `LengthMismatchError` (`ValueError`) | `generator` and `out` have different lengths. | Give one generator value for each dimension. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.lattice_point(3, 16, [1, 7], 2))
  ```

  This prints:

  ```text
  [0.1875, 0.3125]
  ```

- **Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### `shifted_lattice_point`

- **In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

- **Call:** `shifted_lattice_point(n: int, n_points: int, generator: Sequence[int], shift: Sequence[float], out: int) -> list[float]`. The `_f32` form is `shifted_lattice_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | index | Position of the point in the sequence. The first point has index 0. | 0 to 2^64 − 1 |
  | `n_points` | `int` | count of points | The count of points in the lattice rule. | 1 to 2^64 − 1 |
  | `generator` | `Sequence[int]` | none | The generating vector: one whole number for each dimension. | Its length is the same as `out` |
  | `shift` | `Sequence[float]` | unit interval | The shift for each dimension. | Each value is from 0 up to, not including, 1. Its length is the same as `out` |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | At least 1 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `n_points` is 0. | Use `n_points` of 1 or more. |
  | `LengthMismatchError` (`ValueError`) | `generator` and `out` have different lengths. | Give one generator value for each dimension. |
  | `LengthMismatchError` (`ValueError`) | `shift` and `out` have different lengths. | Give one shift for each dimension. |
  | `InvalidInputError` (`ValueError`) | A shift is not finite or is outside [0, 1). | Use shifts from 0 up to, not including, 1. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.shifted_lattice_point(3, 16, [1, 7], [0.1, 0.2], 2))
  ```

  This prints:

  ```text
  [0.2875, 0.5125]
  ```

- **Method:** It takes the lattice point, adds the shift and drops the whole part.

### `embedded_lattice_point`

- **In plain words:** Gives one point of a lattice rule that you can extend: the count of points doubles each time. Use it when you do not know the final count of points.

- **Call:** `embedded_lattice_point(i: int, m_max: int, generator: Sequence[int], out: int) -> list[float]`. The `_f32` form is `embedded_lattice_point_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | `int` | index | Index of the point. | 0 to 2^64 − 1 |
  | `m_max` | `int` | power of 2 | The point set has 2^m_max points. | 1 to 63 |
  | `generator` | `Sequence[int]` | none | The generating vector: one whole number for each dimension. | Its length is the same as `out` |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | At least 1 |

- **Result:** A `list[float]` with `out` numbers, each from 0 up to, but not including, 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `m_max` is below 1 or above 63. | Use `m_max` from 1 to 63. |
  | `LengthMismatchError` (`ValueError`) | `generator` and `out` have different lengths. | Give one generator value for each dimension. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.embedded_lattice_point(5, 4, [1, 7], 2))
  ```

  This prints:

  ```text
  [0.625, 0.375]
  ```

- **Method:** It makes a rank-1 lattice point in base 2 that stays valid when the count of points doubles.

### `embedded_lattice_point_u64`

- **In plain words:** Gives the same point as `embedded_lattice_point`, as whole numbers. Use it when you need the exact numerators.

- **Call:** `embedded_lattice_point_u64(i: int, m_max: int, generator: Sequence[int], out: int) -> list[int]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `i` | `int` | index | Index of the point. | 0 to 2^64 − 1 |
  | `m_max` | `int` | power of 2 | The point set has 2^m_max points. | 1 to 63 |
  | `generator` | `Sequence[int]` | none | The generating vector: one whole number for each dimension. | Its length is the same as `out` |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | At least 1 |

- **Result:** A `list[int]` with `out` fixed-point whole numbers. The whole number `x` stands for `x` divided by 2^64.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `m_max` is below 1 or above 63. | Use `m_max` from 1 to 63. |
  | `LengthMismatchError` (`ValueError`) | `generator` and `out` have different lengths. | Give one generator value for each dimension. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.embedded_lattice_point_u64(5, 4, [1, 7], 2))
  ```

  This prints:

  ```text
  [10, 6]
  ```

- **Method:** It makes the same base-2 lattice point and gives the exact numerators. They have the denominator 2^m_max.

### `korobov_generator`

- **In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

- **Call:** `korobov_generator(a: int, n_points: int, out: int) -> list[int]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none | The whole number whose powers make the vector. | 0 to 2^64 − 1 |
  | `n_points` | `int` | count of points | The count of points in the lattice rule. | 1 to 2^64 − 1 |
  | `out` | `int` | count of numbers | The length of the vector. | At least 1 |

- **Result:** A `list[int]` with `out` whole numbers: 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `n_points` is 0. | Use `n_points` of 1 or more. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.korobov_generator(3, 16, 4))
  ```

  This prints:

  ```text
  [1, 3, 9, 11]
  ```

- **Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### `cbc_generator`

- **In plain words:** Builds a generating vector for a lattice rule, one number at a time, and gives its criterion. Use it when you need a good lattice rule for a fixed count of points.

- **Call:** `cbc_generator(n_points: int, weights: Sequence[float], out: int, work: int) -> CbcGenerator`. The `_f32` form is `cbc_generator_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_points` | `int` | count of points | The count of points in the lattice rule. | 2 to 2^20 |
  | `weights` | `Sequence[float]` | none | One weight for each coordinate. | One value for each dimension. Each value is finite and 0 or more |
  | `out` | `int` | count of numbers | The dimension: how many numbers the point has. | At least 1 |
  | `work` | `int` | count of numbers | Size of the work space of the search. | At least `n_points` |

- **Result:** A `CbcGenerator` object with two fields. `generator` is a `list[int]` with the generating vector. `criterion` is a `float` with the criterion of that vector.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `n_points` is below 2 or above 2^20. | Use `n_points` from 2 to 2^20. |
  | `LengthMismatchError` (`ValueError`) | `weights` has not `out` values, or `work` is too small. | Give one weight for each dimension and a larger `work`. |
  | `InvalidInputError` (`ValueError`) | A weight is negative or not finite. | Use finite weights of 0 or more. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.cbc_generator(16, [1.0, 1.0], 2, 16))
  ```

  This prints:

  ```text
  CbcGenerator(generator=[1, 7], criterion=0.039825439453125)
  ```

- **Method:** It builds the vector component by component and keeps the number that gives the smallest criterion.

### `lattice_criterion`

- **In plain words:** Gives the weighted squared L2 criterion of a lattice rule that you supply. A smaller number means a better rule.

- **Call:** `lattice_criterion(n_points: int, generator: Sequence[int], weights: Sequence[float]) -> float`. The `_f32` form is `lattice_criterion_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_points` | `int` | count of points | The count of points in the lattice rule. | 2 to 2^20 |
  | `generator` | `Sequence[int]` | none | The generating vector: one whole number for each dimension. | Its length is the same as `out` |
  | `weights` | `Sequence[float]` | none | One weight for each coordinate. | One value for each dimension. Each value is finite and 0 or more |

- **Result:** A `float`: the criterion. It is 0 or more. A smaller number means a better rule.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `n_points` is below 2 or above 2^20. | Use `n_points` from 2 to 2^20. |
  | `LengthMismatchError` (`ValueError`) | `generator` and `weights` have different lengths. | Give one value of each for each dimension. |
  | `InvalidInputError` (`ValueError`) | A weight is negative or not finite. | Use finite weights of 0 or more. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.lattice_criterion(16, [1, 7], [1.0, 1.0]))
  ```

  This prints:

  ```text
  0.039825439453125
  ```

- **Method:** It sums a weighted squared L2 criterion over the points of the lattice rule.

### `l2_star_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

- **Call:** `l2_star_discrepancy_squared(points: Sequence[float], dim: int) -> float`. The `_f32` form is `l2_star_discrepancy_squared_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `dim` | `int` | count of numbers | Dimension: how many numbers each point has. | 1 or more |

- **Result:** A `float`: the squared discrepancy. It is 0 or more. A smaller number means a more even set.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `dim` is below 1. | Use `dim` of 1 or more. |
  | `InvalidInputError` (`ValueError`) | `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. | Pass a flat list with `dim` numbers for each point, each from 0 to 1. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.l2_star_discrepancy_squared([0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8], 2))
  ```

  This prints:

  ```text
  0.02631111111111123
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `centered_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

- **Call:** `centered_discrepancy_squared(points: Sequence[float], dim: int) -> float`. The `_f32` form is `centered_discrepancy_squared_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `dim` | `int` | count of numbers | Dimension: how many numbers each point has. | 1 or more |

- **Result:** A `float`: the squared discrepancy. It is 0 or more. A smaller number means a more even set.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `dim` is below 1. | Use `dim` of 1 or more. |
  | `InvalidInputError` (`ValueError`) | `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. | Pass a flat list with `dim` numbers for each point, each from 0 to 1. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.centered_discrepancy_squared([0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8], 2))
  ```

  This prints:

  ```text
  0.03631111111111096
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `wrap_around_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

- **Call:** `wrap_around_discrepancy_squared(points: Sequence[float], dim: int) -> float`. The `_f32` form is `wrap_around_discrepancy_squared_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `dim` | `int` | count of numbers | Dimension: how many numbers each point has. | 1 or more |

- **Result:** A `float`: the squared discrepancy. It is 0 or more. A smaller number means a more even set.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `dim` is below 1. | Use `dim` of 1 or more. |
  | `InvalidInputError` (`ValueError`) | `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. | Pass a flat list with `dim` numbers for each point, each from 0 to 1. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.wrap_around_discrepancy_squared([0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8], 2))
  ```

  This prints:

  ```text
  0.053422222222222704
  ```

- **Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### `mixture_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

- **Call:** `mixture_discrepancy_squared(points: Sequence[float], dim: int) -> float`. The `_f32` form is `mixture_discrepancy_squared_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `dim` | `int` | count of numbers | Dimension: how many numbers each point has. | 1 or more |

- **Result:** A `float`: the squared discrepancy. It is 0 or more. A smaller number means a more even set.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `dim` is below 1. | Use `dim` of 1 or more. |
  | `InvalidInputError` (`ValueError`) | `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. | Pass a flat list with `dim` numbers for each point, each from 0 to 1. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.mixture_discrepancy_squared([0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8], 2))
  ```

  This prints:

  ```text
  0.05886388888888838
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `symmetric_discrepancy_squared`

- **In plain words:** Gives the squared symmetric L2 discrepancy of a point set. Use it to compare how even two point sets are.

- **Call:** `symmetric_discrepancy_squared(points: Sequence[float], dim: int) -> float`. The `_f32` form is `symmetric_discrepancy_squared_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `dim` | `int` | count of numbers | Dimension: how many numbers each point has. | 1 or more |

- **Result:** A `float`: the squared discrepancy. It is 0 or more. A smaller number means a more even set.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `dim` is below 1. | Use `dim` of 1 or more. |
  | `InvalidInputError` (`ValueError`) | `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. | Pass a flat list with `dim` numbers for each point, each from 0 to 1. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.symmetric_discrepancy_squared([0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8], 2))
  ```

  This prints:

  ```text
  0.3009777777777778
  ```

- **Method:** It sums the closed-form symmetric L2 terms over all pairs of points.

### `unanchored_discrepancy_squared`

- **In plain words:** Gives the squared unanchored L2 discrepancy of a point set. Use it to compare how even two point sets are, with no fixed corner as the start of the boxes.

- **Call:** `unanchored_discrepancy_squared(points: Sequence[float], dim: int) -> float`. The `_f32` form is `unanchored_discrepancy_squared_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `dim` | `int` | count of numbers | Dimension: how many numbers each point has. | 1 or more |

- **Result:** A `float`: the squared discrepancy. It is 0 or more. A smaller number means a more even set.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `dim` is below 1. | Use `dim` of 1 or more. |
  | `InvalidInputError` (`ValueError`) | `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. | Pass a flat list with `dim` numbers for each point, each from 0 to 1. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.unanchored_discrepancy_squared([0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8], 2))
  ```

  This prints:

  ```text
  0.004894444444444441
  ```

- **Method:** It sums the closed-form unanchored L2 terms over all pairs of points.

### `weighted_l2_star_discrepancy_squared`

- **In plain words:** Gives the squared L2-star discrepancy of a point set when each coordinate has its own weight. Use it when some coordinates matter more than others.

- **Call:** `weighted_l2_star_discrepancy_squared(points: Sequence[float], dim: int, weights: Sequence[float]) -> float`. The `_f32` form is `weighted_l2_star_discrepancy_squared_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `dim` | `int` | count of numbers | Dimension: how many numbers each point has. | 1 or more |
  | `weights` | `Sequence[float]` | none | One weight for each coordinate. | One value for each dimension. Each value is finite and 0 or more. |

- **Result:** A `float`: the squared discrepancy. It is 0 or more. A smaller number means a more even set.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `dim` is below 1. | Use `dim` of 1 or more. |
  | `InvalidInputError` (`ValueError`) | `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. | Pass a flat list with `dim` numbers for each point, each from 0 to 1. |
  | `LengthMismatchError` (`ValueError`) | `weights` has not `dim` values. | Give one weight for each dimension. |
  | `InvalidInputError` (`ValueError`) | A weight is negative or not finite. | Use finite weights of 0 or more. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.weighted_l2_star_discrepancy_squared([0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8], 2, [1.0, 1.0]))
  ```

  This prints:

  ```text
  0.052977777777777124
  ```

- **Method:** It sums the product-weighted L2-star terms over all pairs of points.

### `weighted_centered_discrepancy_squared`

- **In plain words:** Gives the squared centered discrepancy of a point set when each coordinate has its own weight. Use it when some coordinates matter more than others.

- **Call:** `weighted_centered_discrepancy_squared(points: Sequence[float], dim: int, weights: Sequence[float]) -> float`. The `_f32` form is `weighted_centered_discrepancy_squared_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `dim` | `int` | count of numbers | Dimension: how many numbers each point has. | 1 or more |
  | `weights` | `Sequence[float]` | none | One weight for each coordinate. | One value for each dimension. Each value is finite and 0 or more. |

- **Result:** A `float`: the squared discrepancy. It is 0 or more. A smaller number means a more even set.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `dim` is below 1. | Use `dim` of 1 or more. |
  | `InvalidInputError` (`ValueError`) | `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. | Pass a flat list with `dim` numbers for each point, each from 0 to 1. |
  | `LengthMismatchError` (`ValueError`) | `weights` has not `dim` values. | Give one weight for each dimension. |
  | `InvalidInputError` (`ValueError`) | A weight is negative or not finite. | Use finite weights of 0 or more. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.weighted_centered_discrepancy_squared([0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8], 2, [1.0, 0.5]))
  ```

  This prints:

  ```text
  0.027322222222222248
  ```

- **Method:** It sums the product-weighted centered terms over all pairs of points.

### `star_discrepancy_1d`

- **In plain words:** Gives the star discrepancy of points on a line. The result is exact. Use it when the points have one coordinate.

- **Call:** `star_discrepancy_1d(points: Sequence[float], work: int) -> float`. The `_f32` form is `star_discrepancy_1d_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `work` | `int` | count of numbers | Size of the work space. | At least the length of `points` |

- **Result:** A `float`: the star discrepancy, from 0 to 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `points` is empty or a coordinate is outside [0, 1] or is NaN. | Pass a list of numbers from 0 to 1. |
  | `LengthMismatchError` (`ValueError`) | `work` is smaller than `points`. | Use `work` of at least `len(points)`. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.star_discrepancy_1d([0.1, 0.4, 0.7], 3))
  ```

  This prints:

  ```text
  0.30000000000000004
  ```

- **Method:** It finds the exact maximum over the grid of the point coordinates (supremum norm).

### `star_discrepancy_2d`

- **In plain words:** Gives the star discrepancy of points on a plane. The result is exact. Use it when each point has two coordinates.

- **Call:** `star_discrepancy_2d(points: Sequence[float], work: int) -> float`. The `_f32` form is `star_discrepancy_2d_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `points` | `Sequence[float]` | unit interval | Flat list of coordinates. The coordinates of one point are next to each other. | Not empty. The length is a multiple of `dim`. Each value is from 0 to 1. |
  | `work` | `int` | count of numbers | Size of the work space. | At least the length of `points` |

- **Result:** A `float`: the star discrepancy, from 0 to 1.
- **Errors:**

  | Exception (built-in base class) | Cause | What to correct |
  |---|---|---|
  | `InvalidInputError` (`ValueError`) | `points` is empty, its length is odd, or a coordinate is outside [0, 1] or is NaN. | Pass x and y of each point next to each other, each from 0 to 1. |
  | `LengthMismatchError` (`ValueError`) | `work` is smaller than `points`. | Use `work` of at least `len(points)`. |

- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.star_discrepancy_2d([0.1, 0.2, 0.4, 0.5, 0.7, 0.9], 6))
  ```

  This prints:

  ```text
  0.4666666666666666
  ```

- **Method:** It finds the exact maximum over the grid of the point coordinates (supremum norm).

### `mix64`

- **In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

- **Call:** `mix64(x: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `int` | none | A whole number. | 0 to 2^64 − 1 |

- **Result:** An `int` from 0 to 2^64 − 1: the mixed bits of `x`.
- **Errors:** None for an integer in the stated limits.
- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.mix64(1))
  ```

  This prints:

  ```text
  10451216379200822465
  ```

- **Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### `dimension_seed`

- **In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

- **Call:** `dimension_seed(seed: int, j: int) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `seed` | `int` | none | Key of the scramble. The same seed gives the same result. | 0 to 2^64 − 1 |
  | `j` | `int` | place | Place in the list of primes. Place 0 is the prime 2. | 0 to 999 |

- **Result:** An `int` from 0 to 2^64 − 1: the seed for dimension `j`.
- **Errors:** None for an integer in the stated limits.
- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.dimension_seed(1, 2))
  ```

  This prints:

  ```text
  17027085370592858547
  ```

- **Method:** It mixes the main key with the mixed place number.

### `unit_from_u64`

- **In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

- **Call:** `unit_from_u64(x: int) -> float`. The `_f32` form is `unit_from_u64_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `int` | none | A whole number. | 0 to 2^64 − 1 |

- **Result:** A `float` from 0 up to, but not including, 1: `x` divided by 2^64, cut (not rounded).
- **Errors:** None for an integer in the stated limits.
- **Example:**

  ```python
  import pyrmathqmc as q

  print(q.unit_from_u64(2**63))
  ```

  This prints:

  ```text
  0.5
  ```

- **Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

## Errors

A failed calculation raises a subclass of `QmcError`. Each class is also a built-in Python exception class:

| Exception | Also a subclass of | When |
|---|---|---|
| `InvalidInputError` | `ValueError` | An argument has a value that is not allowed. |
| `LengthMismatchError` | `ValueError` | A list or a count has the wrong length. |
| `NullPointerError` | `ValueError` | A required value is missing. |
| `PanicError` | `ArithmeticError` | The library failed inside a calculation. |
| `UnknownError` | `RuntimeError` | The library gave an error that has no kind. |

`LibraryNotFoundError` is an `OSError`. It tells you that the shared library is missing.
The conversion of an argument can also raise a standard Python exception.

An error object has these attributes:

- `status`: the status code of the call.
- `kind`: the kind number (1 to 5). `Kind` names the kinds.
- `kind_name`: the name of the kind, as text.
- `name`: the name of the argument that failed.
- `reason`: a short text with the cause.
- `position`: the place of the failing item, or `None`.
- `expected`, `found`, `index`, `expected_value`, `found_value`: details. They are `None` when the call does not set them.

Use `try` and `except` to read them:

```python
import pyrmathqmc as q

try:
    q.radical_inverse(5, 1)
except q.InvalidInputError as error:
    print(error.kind_name)
    print(error.name)
    print(error.reason)
    print(error.status)
    print(isinstance(error, ValueError))
```

## Number types

- A list input can be a list of numbers.
- Use nonnegative integers that fit 64 bits.
- An `out` or `work` argument is a number of elements, not a buffer.
- Point and batch results are lists. A batch is flat, and the coordinates of each point are adjacent.
- Integer results keep all bits. `radical_inverse_exact` returns `(numerator, denominator)`.
- Functions without `_f32` calculate in `f64`.
- An `_f32` function calculates in `f32` and returns the exact `f32` values as Python floats.
- Point dimensions are at most 1000. A Sobol table has 1 to 64 dimensions.
- Discrepancy input coordinates are in `[0, 1]`.
- A fixed-point whole number `x` stands for `x` divided by 2^64.

## Accuracy

The package returns the same result bits as the Rust core.
Point functions truncate exact fractions toward zero.
The [validation report](https://github.com/ricemath/ricemath-qmc/blob/main/docs/validation-report.json) compares the Rust core with reference values.
For each function in the report, it gives the number of test rows and the largest error.
These values apply to the test inputs only. They are not an error limit for other inputs.

## Release notes

Newest first. The [full list of changes](https://github.com/ricemath/ricemath-qmc/blob/main/CHANGELOG.md) covers all languages.

### 0.1.1 (2026-12-13)

- First release on PyPI.
- The package has the same functions as the Rust crate.
- See the [Python document](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python.md).

## Help

To report a problem or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-qmc/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
