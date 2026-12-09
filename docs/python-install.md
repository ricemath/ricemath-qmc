# Install pyrmathqmc

## Install from PyPI

Use pip to install the package:

```sh
pip install pyrmathqmc
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The package has no runtime dependency.
Each wheel is an abi3 wheel with the tag `cp311-abi3`.
One wheel works with Python 3.11 and with all later versions on the same platform.
[docs/python-wheels.md](python-wheels.md) lists the platforms.

## Use a virtual environment

On Linux and macOS, make and use a virtual environment as follows:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathqmc
```

On Windows, use these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathqmc
```

## Check the install

Run this program. It calls the first function of the example in [docs/python.md](python.md):

```python
import pyrmathqmc

print(pyrmathqmc.van_der_corput(1))
```

The program prints `0.5`.

## Build from source

Build from source when no wheel matches your platform.
The workflow builds no source distribution, so use a copy of the repository.
Use the Rust toolchain of `rust-toolchain.toml`.
That file selects the `stable` channel with the components `clippy` and `rustfmt`.
The pyo3 crate in `python/pyo3/Cargo.toml` sets `rust-version = "1.85"`.
Install `maturin` as well (`maturin>=1.7,<2`).

First, build the C library and copy it into the package.
The commands below are for Linux.
On macOS, the library is `libricemath_qmc_capi.dylib`.
On Windows, the library is `ricemath_qmc_capi.dll`.

```sh
cargo build --release --locked -p ricemath-qmc-capi
mkdir -p python/pyrmathqmc/_lib
cp target/release/libricemath_qmc_capi.so python/pyrmathqmc/_lib/
```

Then build the wheel with the command that `tools/gate.sh` runs:

```sh
CARGO_NET_OFFLINE=true maturin build --release --locked --offline --compatibility linux -m python/pyo3/Cargo.toml -o target/wheels
```

Remove `CARGO_NET_OFFLINE=true` and `--offline` when the build must download crates.
Install the wheel that the command writes to `target/wheels`:

```sh
pip install target/wheels/pyrmathqmc-0.1.1-cp311-abi3-*.whl
```

## Point the package at your own C library

The ctypes layer loads the C library in this order:

1. The file that the environment variable `RICEMATH_QMC_LIB` names.
2. The library in the package folder `pyrmathqmc/_lib/`.
3. The library in `target/release/` of a repository copy.

When `RICEMATH_QMC_LIB` is set, the package tries only that file.
Set the variable to the full path of your own build:

```sh
export RICEMATH_QMC_LIB=/full/path/of/libricemath_qmc_capi.so
```

The package uses the C library only in the ctypes layer.
Set `RICEMATH_QMC_BACKEND=ctypes` to use the ctypes layer when the compiled module is present.

## Error: library not found

When the ctypes layer finds no library, the package raises `LibraryNotFoundError`.
This error is a subclass of `OSError`.
It happens when you import the package.
The message names the variable and the two paths that the package tried.
The message has this form:

```text
C library not found: RICEMATH_QMC_LIB=None, <wheel library path> or <repository library path>
```

To fix the error, build the C library and set `RICEMATH_QMC_LIB`.

## Uninstall

Use pip to remove the package:

```sh
pip uninstall pyrmathqmc
```
