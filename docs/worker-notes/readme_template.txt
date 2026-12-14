# pyrmathqmc

@LANGUAGES@

@DESC@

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

For more, read the [install guide](@BASE@docs/python-install.md), the [wheel notes](@BASE@docs/python-wheels.md) and the [Python notes](@BASE@docs/python-notes.md).
The [Python document](@BASE@docs/python.md) says how the package works inside.

## Quick start

This program gets a result. It makes one Halton point, one Sobol point and eight Halton points in two dimensions. Then it calculates the squared L2-star discrepancy of the eight points.

```python
@Q1@
```

It prints this:

```text
@O1@```

This program shows an error. The base of a radical inverse must be 2 or more, so the call fails.

```python
@Q2@
```

It prints this:

```text
@O2@```

@FUNCS@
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
@Q2@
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
The [validation report](@BASE@docs/validation-report.json) compares the Rust core with reference values.
For each function in the report, it gives the number of test rows and the largest error.
These values apply to the test inputs only. They are not an error limit for other inputs.

## Release notes

Newest first. The [full list of changes](@BASE@CHANGELOG.md) covers all languages.

### 0.1.1 (2026-12-13)

- First release on PyPI.
- The package has the same functions as the Rust crate.
- See the [Python document](@BASE@docs/python.md).

## Help

To report a problem or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-qmc/issues).

@FOOTER@
