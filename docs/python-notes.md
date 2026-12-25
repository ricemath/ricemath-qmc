# pyrmathqmc: notes for Python users

## Number types

Integer arguments, such as `n`, `base`, `seed` and `dim`, are Python ints.
A Python float for an integer argument is an error.
The compiled module raises `TypeError`.
The ctypes layer raises `ctypes.ArgumentError`.
A negative int raises `OverflowError` in the compiled module.
The ctypes layer does not check it and wraps the int to an unsigned value.
A function in f64 returns Python floats.
The `_f32` form of a function computes in f32 and returns the f32 value as a Python float.

```python
import pyrmathqmc as q

print(q.halton_point(5, 3))
print(q.halton_point_f32(5, 3))
```

The program prints `[0.625, 0.7777777777777777, 0.039999999999999994]`.
Then it prints `[0.625, 0.7777777314186096, 0.03999999910593033]`.

## Sequences and buffers

An input slice, such as `points`, can be a list or a tuple.
It can also be an `array.array` or a `memoryview`.
The compiled module also reads a `bytes` object that holds native-endian items.
The ctypes layer does not accept `bytes` for a slice.
The package has no NumPy dependency and does not import NumPy.
An output buffer is not an argument.
You pass its length, and the function returns a new `list`.

```python
import array

import pyrmathqmc as q

points = [0.25, 0.75]
print(q.l2_star_discrepancy_squared(points, 1))
print(q.l2_star_discrepancy_squared(tuple(points), 1))
print(q.l2_star_discrepancy_squared(array.array("d", points), 1))
```

Each call prints `0.020833333333333315`.

## NaN and infinity

A point coordinate must be in the range from 0 to 1.
A NaN or an infinity is outside this range.
The function raises `InvalidInputError`.

```python
import math

import pyrmathqmc as q

try:
    q.l2_star_discrepancy_squared([0.5, math.nan], 1)
except q.InvalidInputError as error:
    print(error.reason)
```

The program prints `a coordinate must lie in [0, 1] and not be NaN`.

## Exception classes

Every failed call of the library raises a subclass of `QmcError`.
Each class has a kind number from 1 to 5.
The Rust core returns the kinds 1 and 2.
The kinds 3, 4 and 5 come from the C library layer only.

| Class | Kind | Rust error | Also a |
|---|---|---|---|
| `InvalidInputError` | 1 | `InvalidInput` | `ValueError` |
| `LengthMismatchError` | 2 | `LengthMismatch` | `ValueError` |
| `NullPointerError` | 3 | none | `ValueError` |
| `PanicError` | 4 | none | `ArithmeticError` |
| `UnknownError` | 5 | none | `RuntimeError` |

`UnknownError` is also the class for a status that has no kind from 1 to 5.
The field `status` is the C status code.
The low byte of `status` is the kind.
When one argument is at fault, `status` is `kind + 256 * (k + 1)`, with `k` the zero-based C argument.
The field `position` is `k`, or `None`.
The fields `kind_name`, `name` and `reason` hold text.
The fields `expected`, `found`, `index`, `expected_value` and `found_value` are `None` when the library does not set them.

```python
import pyrmathqmc as q

try:
    q.radical_inverse(5, 1)
except q.InvalidInputError as error:
    print(error.status, error.kind, error.kind_name, error.name, error.position)
    print(isinstance(error, ValueError))
```

The program prints `513 1 invalid_input base 1` and `True`.

## Arguments and defaults

The compiled module accepts each argument by position or by name.
The ctypes layer accepts arguments by position only.
No argument has a default value.
The names are the names in the stub file `_native_pyo3.pyi`, such as `n`, `base` and `out`.

```python
# not run
import pyrmathqmc as q

print(q.van_der_corput(n=3))
```

The compiled module prints `0.75`.
The ctypes layer raises `TypeError` for this call.

## Threads and the GIL

The compiled module releases the GIL while the core function calculates.
It reads the input and builds the result with the GIL held.
In the ctypes layer, ctypes releases the GIL during each C call.
The C library has no shared state, and each call has its own error detail.
Two threads can call a function at the same time.

The workflow `wheels.yml` builds a source package with `maturin sdist`. It holds no built C library: the pyo3 module links the C functions of `capi/` into its own file, and the ctypes layer loads them from that file when it finds no other C library.
The same workflow builds wheels for free-threaded Python 3.14t with `--no-default-features --features free-threaded`, because the abi3 wheels cannot run there. The module then declares that it does not need the GIL, and `test_threads_four.py` runs four threads on it.
Their artifacts start with `extra-`, so the publish job does not take them.

## Which backend is in use

The compiled pyo3 module `pyrmathqmc._native_pyo3` is the first choice.
The ctypes layer over the C library is the fallback.
Set the environment variable `RICEMATH_QMC_BACKEND=ctypes` before the import to use the ctypes layer.
The value `pyrmathqmc.BACKEND` is `"pyo3"` or `"ctypes"`.
The module of an error class also shows the backend.

```python
import pyrmathqmc as q

print(q.BACKEND)
print(q.QmcError.__module__)
```

The program prints `pyo3` and `pyrmathqmc._native_pyo3` for the compiled module.
It prints `ctypes` and `pyrmathqmc._errors` for the ctypes layer.

## Differences from the Rust API

- The Rust functions are generic over the float type.
  The Python package has one name for f64 and one name with the `_f32` ending for f32.
- Rust functions return `Result`.
  Python functions return the value, or raise an exception.
- A Rust function writes into a `&mut` slice.
  A Python function takes the length of that slice and returns a new list.
- A Rust discrepancy takes a slice and `dim`.
  The Python function takes a flat list and `dim` in the same way.
- `radical_inverse_exact` returns a tuple of two Python ints (numerator and denominator).
- `cbc_generator` returns a `CbcGenerator` with the fields `generator` and `criterion`.
- A Rust `SobolTable` is made with `SobolTable::new`.
  Python makes it with `sobol_table_init(dim)`, and the `_with` functions take it as the first argument.
- The functions `halton_points` and `hammersley_point` of the Rust crate have no Python name.

```python
import pyrmathqmc as q

table = q.sobol_table_init(3)
print(q.sobol_points_with(table, 0, 2, 6))
print(q.radical_inverse_exact(5, 3))
```

The program prints `[0.0, 0.0, 0.0, 0.5, 0.5, 0.5]` and `(7, 9)`.
