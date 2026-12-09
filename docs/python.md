# Python

## Status

The package uses only the Python standard library at runtime and loads the C
shared library. The repository tests use pytest.

## Install

Install and import the package:

```sh
pip install pyrmathqmc
python3 -c 'import pyrmathqmc'
```

The package needs Python 3.11 or later.
`.github/workflows/wheels.yml` builds the platform wheels for Linux (x86_64 and
aarch64), macOS (x86_64 and arm64) and Windows (x86_64).

### Build from source

Each wheel uses the compiled module. It holds the pyo3 module
`pyrmathqmc._native_pyo3` (abi3, Python 3.11 or later) and the ctypes layer with
the C library in `pyrmathqmc/_lib/`. maturin builds the wheel from
`python/pyproject.toml`. To build a wheel from the checkout, you need Rust and
maturin. These commands are for Linux. For the library names on macOS and
Windows, see [Setup](#setup).

```sh
cargo build --release --locked -p ricemath-qmc-capi
mkdir -p python/pyrmathqmc/_lib
cp target/release/libricemath_qmc_capi.so python/pyrmathqmc/_lib/
maturin build --release --locked -m python/pyo3/Cargo.toml -o target/wheels
```

`import pyrmathqmc` uses `pyrmathqmc._native_pyo3` when it can be imported, and the
ctypes layer otherwise (for example in the source tree without a built module).
Both give the same public names, signatures and error classes.
`pyrmathqmc.BACKEND` is `"pyo3"` or `"ctypes"`. Set `RICEMATH_QMC_BACKEND=ctypes`
to use the ctypes layer when the pyo3 module is present.

The ctypes layer finds the library in this order: `RICEMATH_QMC_LIB`, then
`pyrmathqmc/_lib/` of the installed wheel, then `target/release` of the checkout.

The gate (`tools/gate.sh`) builds the wheel, installs it in a fresh virtual
environment, and checks that the pyo3 module is in use and that the fixture
replay of `python/tests/test_replay.py` gives equal bits (f64 and f32).

## Why ctypes

ctypes calls the existing C boundary without another implementation of the
numerical methods or a Python extension build. Python owns the input copies,
output buffers and error details for each call. The core allocates no memory;
the Python wrapper allocates Python objects and ctypes buffers.

## Setup

From the repository root, build the C shared library and run the example:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-qmc-capi
PYTHONPATH=python python3 python/examples/example.py
```

The default library is under `target/release`: `libricemath_qmc_capi.so` on
Linux, `libricemath_qmc_capi.dylib` on macOS, or `ricemath_qmc_capi.dll` on
Windows. To load a different build, set `RICEMATH_QMC_LIB` to its path before
importing the package. For example, on Linux:

```sh
RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" PYTHONPATH=python python3 python/examples/example.py
```

Keep the package and shared library from the same checkout. Import loads the
library; a missing file raises `LibraryNotFoundError`.

## API

Import with `import pyrmathqmc as q`. Pass arguments positionally, in the order
shown by [the type declarations](../python/pyrmathqmc/_native_pyo3.pyi).
Input slices accept numeric sequences. `out` and `work` are element counts,
not caller buffers. Returned point and batch arrays are Python lists; batches
are flat, with coordinates of each point adjacent. Integers retain all bits;
`radical_inverse_exact` returns `(numerator, denominator)` as Python integers.
Use nonnegative integers within the corresponding C integer range.

Unadorned floating functions compute in f64. Each `_f32` function computes in
f32 and returns its values as Python floats, with the f32 value preserved
exactly. `_u64` functions return fixed-point integers; Sobol integers represent
coordinates times `2^64`, while embedded lattice integers have denominator
`2^m_max`. Point dimensions are at most 1000. Discrepancy input coordinates
are in `[0, 1]`; names ending in `_squared` return the square.

The table names every public export and its C counterpart. Functions return
the values below on success and raise `QmcError` subclasses on C failures.
C declarations and argument rules are in [the C guide](c-api.md).

| Python name | C function or type | Python result or role |
|---|---|---|
| `CbcGenerator` | CBC outputs | Result with `generator: list[int]` and `criterion: float` |
| `InvalidInputError` | invalid_input | `QmcError`, also `ValueError` |
| `Kind` | C error kinds | Integer enum: INVALID_INPUT, LENGTH_MISMATCH, NULL_POINTER, PANIC, UNKNOWN_ERROR |
| `LengthMismatchError` | length_mismatch | `QmcError`, also `ValueError` |
| `LibraryNotFoundError` | Library loading | `OSError` for a missing shared library |
| `NullPointerError` | null_pointer | `QmcError`, also `ValueError` |
| `PanicError` | panic | `QmcError`, also `ArithmeticError` |
| `QmcError` | `rm_qmc_error_detail` and status | Base exception with the fields below |
| `SobolTable` | `rm_qmc_sobol_table` | Opaque storage returned by `sobol_table_init` |
| `UnknownError` | unknown_error | `QmcError`, also `RuntimeError` |
| `cbc_generator` | `rm_qmc_cbc_generator` | `CbcGenerator` |
| `cbc_generator_f32` | `rm_qmc_cbc_generator_f32` | `CbcGenerator` |
| `centered_discrepancy_squared` | `rm_qmc_centered_discrepancy_squared` | `float` |
| `centered_discrepancy_squared_f32` | `rm_qmc_centered_discrepancy_squared_f32` | `float` |
| `digital_shift_sobol_point` | `rm_qmc_digital_shift_sobol_point` | `list[float]` |
| `digital_shift_sobol_point_f32` | `rm_qmc_digital_shift_sobol_point_f32` | `list[float]` |
| `dimension_seed` | `rm_qmc_dimension_seed` | `int` |
| `embedded_lattice_point` | `rm_qmc_embedded_lattice_point` | `list[float]` |
| `embedded_lattice_point_f32` | `rm_qmc_embedded_lattice_point_f32` | `list[float]` |
| `embedded_lattice_point_u64` | `rm_qmc_embedded_lattice_point_u64` | `list[int]` |
| `halton_point` | `rm_qmc_halton_point` | `list[float]` |
| `halton_point_f32` | `rm_qmc_halton_point_f32` | `list[float]` |
| `interlaced_sobol_point` | `rm_qmc_interlaced_sobol_point` | `list[float]` |
| `interlaced_sobol_point_f32` | `rm_qmc_interlaced_sobol_point_f32` | `list[float]` |
| `interlaced_sobol_point_u64` | `rm_qmc_interlaced_sobol_point_u64` | `list[int]` |
| `korobov_generator` | `rm_qmc_korobov_generator` | `list[int]` |
| `l2_star_discrepancy_squared` | `rm_qmc_l2_star_discrepancy_squared` | `float` |
| `l2_star_discrepancy_squared_f32` | `rm_qmc_l2_star_discrepancy_squared_f32` | `float` |
| `lattice_criterion` | `rm_qmc_lattice_criterion` | `float` |
| `lattice_criterion_f32` | `rm_qmc_lattice_criterion_f32` | `float` |
| `lattice_point` | `rm_qmc_lattice_point` | `list[float]` |
| `lattice_point_f32` | `rm_qmc_lattice_point_f32` | `list[float]` |
| `leaped_halton_point` | `rm_qmc_leaped_halton_point` | `list[float]` |
| `leaped_halton_point_f32` | `rm_qmc_leaped_halton_point_f32` | `list[float]` |
| `lms_sobol_point` | `rm_qmc_lms_sobol_point` | `list[float]` |
| `lms_sobol_point_f32` | `rm_qmc_lms_sobol_point_f32` | `list[float]` |
| `lms_sobol_point_u64` | `rm_qmc_lms_sobol_point_u64` | `list[int]` |
| `mix64` | `rm_qmc_mix64` | `int` |
| `mixture_discrepancy_squared` | `rm_qmc_mixture_discrepancy_squared` | `float` |
| `mixture_discrepancy_squared_f32` | `rm_qmc_mixture_discrepancy_squared_f32` | `float` |
| `nth_prime` | `rm_qmc_nth_prime` | `int` |
| `owen_scramble_u64` | `rm_qmc_owen_scramble_u64` | `int` |
| `owen_sobol_point` | `rm_qmc_owen_sobol_point` | `list[float]` |
| `owen_sobol_point_f32` | `rm_qmc_owen_sobol_point_f32` | `list[float]` |
| `owen_van_der_corput` | `rm_qmc_owen_van_der_corput` | `float` |
| `owen_van_der_corput_f32` | `rm_qmc_owen_van_der_corput_f32` | `float` |
| `permuted_halton_point` | `rm_qmc_permuted_halton_point` | `list[float]` |
| `permuted_halton_point_f32` | `rm_qmc_permuted_halton_point_f32` | `list[float]` |
| `permuted_radical_inverse` | `rm_qmc_permuted_radical_inverse` | `float` |
| `permuted_radical_inverse_f32` | `rm_qmc_permuted_radical_inverse_f32` | `float` |
| `radical_inverse` | `rm_qmc_radical_inverse` | `float` |
| `radical_inverse_exact` | `rm_qmc_radical_inverse_exact` | `tuple[int, int]` |
| `radical_inverse_f32` | `rm_qmc_radical_inverse_f32` | `float` |
| `scrambled_halton_point` | `rm_qmc_scrambled_halton_point` | `list[float]` |
| `scrambled_halton_point_f32` | `rm_qmc_scrambled_halton_point_f32` | `list[float]` |
| `scrambled_radical_inverse` | `rm_qmc_scrambled_radical_inverse` | `float` |
| `scrambled_radical_inverse_f32` | `rm_qmc_scrambled_radical_inverse_f32` | `float` |
| `shifted_lattice_point` | `rm_qmc_shifted_lattice_point` | `list[float]` |
| `shifted_lattice_point_f32` | `rm_qmc_shifted_lattice_point_f32` | `list[float]` |
| `sobol_point` | `rm_qmc_sobol_point` | `list[float]` |
| `sobol_point_f32` | `rm_qmc_sobol_point_f32` | `list[float]` |
| `sobol_point_u64` | `rm_qmc_sobol_point_u64` | `list[int]` |
| `sobol_point_u64_with` | `rm_qmc_sobol_point_u64_with` | `list[int]` |
| `sobol_point_with` | `rm_qmc_sobol_point_with` | `list[float]` |
| `sobol_point_with_f32` | `rm_qmc_sobol_point_with_f32` | `list[float]` |
| `sobol_points_with` | `rm_qmc_sobol_points_with` | `list[float]` |
| `sobol_points_with_f32` | `rm_qmc_sobol_points_with_f32` | `list[float]` |
| `sobol_table_init` | `rm_qmc_sobol_table_init` | `SobolTable` |
| `star_discrepancy_1d` | `rm_qmc_star_discrepancy_1d` | `float` |
| `star_discrepancy_1d_f32` | `rm_qmc_star_discrepancy_1d_f32` | `float` |
| `star_discrepancy_2d` | `rm_qmc_star_discrepancy_2d` | `float` |
| `star_discrepancy_2d_f32` | `rm_qmc_star_discrepancy_2d_f32` | `float` |
| `symmetric_discrepancy_squared` | `rm_qmc_symmetric_discrepancy_squared` | `float` |
| `symmetric_discrepancy_squared_f32` | `rm_qmc_symmetric_discrepancy_squared_f32` | `float` |
| `unanchored_discrepancy_squared` | `rm_qmc_unanchored_discrepancy_squared` | `float` |
| `unanchored_discrepancy_squared_f32` | `rm_qmc_unanchored_discrepancy_squared_f32` | `float` |
| `unit_from_u64` | `rm_qmc_unit_from_u64` | `float` |
| `unit_from_u64_f32` | `rm_qmc_unit_from_u64_f32` | `float` |
| `van_der_corput` | `rm_qmc_van_der_corput` | `float` |
| `van_der_corput_f32` | `rm_qmc_van_der_corput_f32` | `float` |
| `weighted_centered_discrepancy_squared` | `rm_qmc_weighted_centered_discrepancy_squared` | `float` |
| `weighted_centered_discrepancy_squared_f32` | `rm_qmc_weighted_centered_discrepancy_squared_f32` | `float` |
| `weighted_l2_star_discrepancy_squared` | `rm_qmc_weighted_l2_star_discrepancy_squared` | `float` |
| `weighted_l2_star_discrepancy_squared_f32` | `rm_qmc_weighted_l2_star_discrepancy_squared_f32` | `float` |
| `wrap_around_discrepancy_squared` | `rm_qmc_wrap_around_discrepancy_squared` | `float` |
| `wrap_around_discrepancy_squared_f32` | `rm_qmc_wrap_around_discrepancy_squared_f32` | `float` |

`QmcError` fields describe one failed call:

| Field | Meaning |
|---|---|
| `status` | Full C status code |
| `kind` | Low byte of `status`, corresponding to `Kind` |
| `kind_name` | C kind-name string, such as `invalid_input` |
| `position` | Zero-based C argument position, or `None` when absent |
| `name` | Core field name from the C detail's `field` |
| `reason` | Invalid-input reason text; empty for length mismatch |
| `expected`, `found` | Integer detail fields, or `None` if unset |
| `index` | Optional integer index, or `None` if unset |
| `expected_value`, `found_value` | Floating detail fields, or `None` if unset |

For example, `q.radical_inverse(5, 1)` raises `InvalidInputError`, with
`status == 513`, `position == 1`, and `name == "base"`. Catch `q.QmcError`
for errors reported by C. Python argument conversion can also raise standard
Python exceptions before a C call.

Initialize a `SobolTable` with `sobol_table_init(dim)` for dimensions 1 to 64.
Do not modify its opaque `storage`. The `_with` single-point functions accept
a nonempty coordinate prefix; `sobol_points_with` needs `count * dim` output
elements. Use `sobol_point` for dimensions above 64. Sobol uses the crate's own
direction numbers and natural index order; quality in high dimension is not
tuned. See [PLAN.md](../PLAN.md), design point Q8.

## Threads

The C library has no shared mutable state. Every Python call creates its own
input and output buffers and its own detail struct. ctypes loads it with
`CDLL`, which releases the Python interpreter lock during C calls.
Threads may share an initialized Sobol table for reading; do not mutate it
while calls are in progress. The wrapper stores no last-error state.

`python/tests/test_threads.py::test_threads_match_serial_bits` uses
`ThreadPoolExecutor(max_workers=8)` and repeats every public numerical
function four times against serial outcomes. Arguments come from the Rust
core's R records in `RICEMATH_QMC_RESULTS`. Repeated identical arguments are
deduplicated; expensive CBC and 2-d star-discrepancy success rows are spaced
samples. Every distinct error is retained. Table initialization is checked separately
using the R-record table dimensions and invalid boundary dimensions; each
thread creates independent storage and compares all initialized words. The
test checks result bits and error class, status and name, with a 20-second
call-time limit.

## Equal bits

The wrapper delegates computations to the C library. It preserves exact
integer results and floating result bits, including f32 promoted to Python
float. `python/tests/test_replay.py` replays every Rust fixture result record,
including errors, against `RICEMATH_QMC_RESULTS`, with no tolerance. Expected
fixture values originate in the repository oracle, not in Python bindings.
The thread test compares the same arguments serially and concurrently.

To run the Python suite after building the library, produce the Rust records:

```sh
mkdir -p target/python
CARGO_PROFILE_DEV_OPT_LEVEL=2 cargo run --offline --locked -j 2 --quiet -p ricemath-qmc-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_QMC_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests
```

## Example

[python/examples/example.py](../python/examples/example.py) imports only the
package and `sys`. Run it with the setup command above. It prints the same
lines as [the C example](../capi/examples/example.c), using 17 significant
digits for f64 and 9 for f32. The test
`python/tests/test_example.py::test_example_output_matches_python_and_c_blocks`
runs it in a subprocess and compares its output with this captured block and
with the C guide's block.

<!-- expected output of python/examples/example.py -->
```text
van_der_corput(1) = 0.5
van_der_corput(2) = 0.25
van_der_corput(3) = 0.75
radical_inverse_exact(5, 3) = 7/9
halton_point(5) = 0.625 0.77777777777777768 0.039999999999999994
halton_point_f32(5) = 0.625 0.777777731 0.0399999991
sobol_point(0) = 0 0 0
sobol_point(1) = 0.5 0.5 0.5
sobol_point(2) = 0.25 0.75 0.25
sobol_point(3) = 0.75 0.25 0.75
l2_star_discrepancy_squared = 0.047687671802662035
lattice_point(3, 89) = 0.033707865168539325 0.8539325842696629
radical_inverse(5, 1): code=513 kind=1 position=1 name=invalid_input
field=base
```

## The pyo3 module: the public functions

`pyrmathqmc._native_pyo3` (`python/pyo3/src/functions.rs`) has each public function of the ctypes package,
with the same name, parameter names, order and f64/f32 forms. A slice input goes through the buffer
protocol: `array.array`, `memoryview`, `bytes` or `bytearray` of native-endian items, or a list. An
output or work buffer is a length, as in the ctypes layer. Each core call runs without the GIL. An
error has the class and the status number (kind and C argument position) of the ctypes layer for the
same call. `python/tests/test_pyo3_api.py` compares the two layers.
