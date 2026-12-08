# pyrmathqmc

This package calculates quasi-Monte Carlo (QMC) points and point-set discrepancies for engineers and scientists who use Python.
It uses the van der Corput, Halton and Sobol sequences and rank-1 lattice rules.
It also scrambles points, which includes Owen scrambling.
It calculates squared L2 discrepancies and star discrepancies.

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

For more, read the [install guide](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python-notes.md).

## Example

This example makes two points and eight Halton points in two dimensions.
Then it calculates the squared L2-star discrepancy of the eight points.

```python
import pyrmathqmc as q

print(q.halton_point(5, 3))
print(q.sobol_point(3, 3))
points = [x for n in range(8) for x in q.halton_point(n, 2)]
print(q.l2_star_discrepancy_squared(points, 2))
```

The example prints this output:

```text
[0.625, 0.7777777777777777, 0.039999999999999994]
[0.75, 0.25, 0.75]
0.0162278163580247
```

## What you can calculate

Pass arguments by position.
Most functions with floating-point results also have an `_f32` form.

- Radical inverses and van der Corput: `radical_inverse`, `radical_inverse_exact`, `van_der_corput`, `nth_prime`.
- Halton: `halton_point`, `leaped_halton_point`.
- Scrambled and permuted Halton: `scrambled_radical_inverse`, `scrambled_halton_point`, `permuted_radical_inverse`, `permuted_halton_point`.
- Sobol: `sobol_point`, `sobol_point_u64`, `interlaced_sobol_point`, `interlaced_sobol_point_u64`.
- Sobol with a table: `sobol_table_init`, `sobol_point_with`, `sobol_point_u64_with`, `sobol_points_with`.
- Scrambled Sobol: `owen_sobol_point`, `digital_shift_sobol_point`, `lms_sobol_point`, `lms_sobol_point_u64`.
- Owen scrambling of values: `owen_scramble_u64`, `owen_van_der_corput`.
- Rank-1 lattice points: `lattice_point`, `shifted_lattice_point`, `embedded_lattice_point`, `embedded_lattice_point_u64`.
- Lattice generators: `korobov_generator`, `cbc_generator`, `lattice_criterion`.
- Squared discrepancies: `l2_star_discrepancy_squared`, `centered_discrepancy_squared`, `wrap_around_discrepancy_squared`, `mixture_discrepancy_squared`, `symmetric_discrepancy_squared`, `unanchored_discrepancy_squared`.
- Weighted squared discrepancies: `weighted_l2_star_discrepancy_squared`, `weighted_centered_discrepancy_squared`.
- Star discrepancy in one or two dimensions: `star_discrepancy_1d`, `star_discrepancy_2d`.
- Seeds and conversion: `mix64`, `dimension_seed`, `unit_from_u64`.

The [Python document](https://github.com/ricemath/ricemath-qmc/blob/main/docs/python.md) gives the result of each function.

## Errors and number types

A failed calculation raises a subclass of `QmcError`:

| Exception | Also a subclass of |
|---|---|
| `InvalidInputError` | `ValueError` |
| `LengthMismatchError` | `ValueError` |
| `NullPointerError` | `ValueError` |
| `PanicError` | `ArithmeticError` |
| `UnknownError` | `RuntimeError` |

`LibraryNotFoundError` is an `OSError` for a missing shared library.
The conversion of an argument can also raise a standard Python exception.

- A sequence input can be a list of numbers.
- Use nonnegative integers that fit the integer type of the C library.
- An `out` or `work` argument is a number of elements, not a buffer.
- Point and batch results are lists. A batch is flat, and the coordinates of each point are adjacent.
- Integer results keep all bits. `radical_inverse_exact` returns `(numerator, denominator)`.
- Functions without `_f32` calculate in f64.
- An `_f32` function calculates in f32 and returns the exact f32 values as Python floats.
- Point dimensions are at most 1000. A Sobol table has 1 to 64 dimensions.
- Discrepancy input coordinates are in `[0, 1]`.

## Accuracy

The package returns the same result bits as the Rust core.
Point functions truncate exact fractions toward zero.
The [validation report](https://github.com/ricemath/ricemath-qmc/blob/main/docs/validation-report.json) compares the Rust core with reference values.
For each function in the report, it gives the number of test rows and the largest error.
These values apply to the test inputs only. They are not an error limit for other inputs.

## Rust core

The package calls the Rust crate [`ricemath-qmc`](https://crates.io/crates/ricemath-qmc).

## Licence

`MIT OR Apache-2.0`
