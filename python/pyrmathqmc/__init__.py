# Copyright (c) 2026 Kevin J. Rice
"""pyrmathqmc: quasi-Monte Carlo points and discrepancies over the ricemath-qmc crate.

The compiled pyo3 module `pyrmathqmc._native_pyo3` is used when it can be imported (the wheel
holds it). Else the ctypes layer over the C library of `capi/` is used. Both give the same
public names. `RICEMATH_QMC_BACKEND=ctypes` selects the ctypes layer.
"""

import importlib
import os
from types import ModuleType
from typing import TYPE_CHECKING
from typing import Final as _Final


def _load_pyo3() -> ModuleType | None:
    """Return the pyo3 module, or None when it is absent or `RICEMATH_QMC_BACKEND=ctypes`."""
    if os.environ.get("RICEMATH_QMC_BACKEND") == "ctypes":
        return None
    try:
        return importlib.import_module("._native_pyo3", __name__)
    except ImportError:
        return None


__version__: str

_pyo3 = _load_pyo3()
BACKEND: str = "ctypes" if _pyo3 is None else "pyo3"
if BACKEND == "pyo3" and _pyo3 is not None:
    _layer = _pyo3
    from importlib import metadata as _metadata

    try:
        __version__ = _metadata.version("pyrmathqmc")
    except _metadata.PackageNotFoundError:  # a source-tree build of the module
        __version__ = "0.1.2"
else:
    from . import _errors, _functions, _native

    _layer = ModuleType("pyrmathqmc._ctypes_layer")
    for _name in (
        "InvalidInputError",
        "Kind",
        "LengthMismatchError",
        "NullPointerError",
        "PanicError",
        "QmcError",
        "UnknownError",
    ):
        setattr(_layer, _name, getattr(_errors, _name))
    _classes: dict[str, object] = {
        "CbcGenerator": _functions.CbcGenerator,
        "LibraryNotFoundError": _native.LibraryNotFoundError,
        "SobolTable": _native.SobolTable,
    }
    for _name, _class in _classes.items():
        setattr(_layer, _name, _class)
    for _name, _function in _functions.FUNCTIONS.items():
        setattr(_layer, _name, _function)
    __version__ = _functions.VERSION

if TYPE_CHECKING:  # the stub of the pyo3 module types each public name
    # The compiled module exists only in a built wheel; its .pyi stub gives the types.
    from . import _number_forms as _impl
else:
    _impl = _layer

CbcGenerator = _impl.CbcGenerator
InvalidInputError = _impl.InvalidInputError
Kind = _impl.Kind
LengthMismatchError = _impl.LengthMismatchError
LibraryNotFoundError = _impl.LibraryNotFoundError
NullPointerError = _impl.NullPointerError
PanicError = _impl.PanicError
QmcError = _impl.QmcError
SobolTable = _impl.SobolTable
UnknownError = _impl.UnknownError
cbc_generator: _Final = _impl.cbc_generator
cbc_generator_f32: _Final = _impl.cbc_generator_f32
centered_discrepancy_squared: _Final = _impl.centered_discrepancy_squared
centered_discrepancy_squared_f32: _Final = _impl.centered_discrepancy_squared_f32
digital_shift_sobol_point: _Final = _impl.digital_shift_sobol_point
digital_shift_sobol_point_f32: _Final = _impl.digital_shift_sobol_point_f32
dimension_seed: _Final = _impl.dimension_seed
embedded_lattice_point: _Final = _impl.embedded_lattice_point
embedded_lattice_point_f32: _Final = _impl.embedded_lattice_point_f32
embedded_lattice_point_u64: _Final = _impl.embedded_lattice_point_u64
halton_point: _Final = _impl.halton_point
halton_point_f32: _Final = _impl.halton_point_f32
interlaced_sobol_point: _Final = _impl.interlaced_sobol_point
interlaced_sobol_point_f32: _Final = _impl.interlaced_sobol_point_f32
interlaced_sobol_point_u64: _Final = _impl.interlaced_sobol_point_u64
korobov_generator: _Final = _impl.korobov_generator
l2_star_discrepancy_squared: _Final = _impl.l2_star_discrepancy_squared
l2_star_discrepancy_squared_f32: _Final = _impl.l2_star_discrepancy_squared_f32
lattice_criterion: _Final = _impl.lattice_criterion
lattice_criterion_f32: _Final = _impl.lattice_criterion_f32
lattice_point: _Final = _impl.lattice_point
lattice_point_f32: _Final = _impl.lattice_point_f32
leaped_halton_point: _Final = _impl.leaped_halton_point
leaped_halton_point_f32: _Final = _impl.leaped_halton_point_f32
lms_sobol_point: _Final = _impl.lms_sobol_point
lms_sobol_point_f32: _Final = _impl.lms_sobol_point_f32
lms_sobol_point_u64: _Final = _impl.lms_sobol_point_u64
mix64: _Final = _impl.mix64
mixture_discrepancy_squared: _Final = _impl.mixture_discrepancy_squared
mixture_discrepancy_squared_f32: _Final = _impl.mixture_discrepancy_squared_f32
nth_prime: _Final = _impl.nth_prime
owen_scramble_u64: _Final = _impl.owen_scramble_u64
owen_sobol_point: _Final = _impl.owen_sobol_point
owen_sobol_point_f32: _Final = _impl.owen_sobol_point_f32
owen_van_der_corput: _Final = _impl.owen_van_der_corput
owen_van_der_corput_f32: _Final = _impl.owen_van_der_corput_f32
permuted_halton_point: _Final = _impl.permuted_halton_point
permuted_halton_point_f32: _Final = _impl.permuted_halton_point_f32
permuted_radical_inverse: _Final = _impl.permuted_radical_inverse
permuted_radical_inverse_f32: _Final = _impl.permuted_radical_inverse_f32
radical_inverse: _Final = _impl.radical_inverse
radical_inverse_exact: _Final = _impl.radical_inverse_exact
radical_inverse_f32: _Final = _impl.radical_inverse_f32
scrambled_halton_point: _Final = _impl.scrambled_halton_point
scrambled_halton_point_f32: _Final = _impl.scrambled_halton_point_f32
scrambled_radical_inverse: _Final = _impl.scrambled_radical_inverse
scrambled_radical_inverse_f32: _Final = _impl.scrambled_radical_inverse_f32
shifted_lattice_point: _Final = _impl.shifted_lattice_point
shifted_lattice_point_f32: _Final = _impl.shifted_lattice_point_f32
sobol_point: _Final = _impl.sobol_point
sobol_point_f32: _Final = _impl.sobol_point_f32
sobol_point_u64: _Final = _impl.sobol_point_u64
sobol_point_u64_with: _Final = _impl.sobol_point_u64_with
sobol_point_with: _Final = _impl.sobol_point_with
sobol_point_with_f32: _Final = _impl.sobol_point_with_f32
sobol_points_with: _Final = _impl.sobol_points_with
sobol_points_with_f32: _Final = _impl.sobol_points_with_f32
sobol_table_init: _Final = _impl.sobol_table_init
star_discrepancy_1d: _Final = _impl.star_discrepancy_1d
star_discrepancy_1d_f32: _Final = _impl.star_discrepancy_1d_f32
star_discrepancy_2d: _Final = _impl.star_discrepancy_2d
star_discrepancy_2d_f32: _Final = _impl.star_discrepancy_2d_f32
symmetric_discrepancy_squared: _Final = _impl.symmetric_discrepancy_squared
symmetric_discrepancy_squared_f32: _Final = _impl.symmetric_discrepancy_squared_f32
unanchored_discrepancy_squared: _Final = _impl.unanchored_discrepancy_squared
unanchored_discrepancy_squared_f32: _Final = _impl.unanchored_discrepancy_squared_f32
unit_from_u64: _Final = _impl.unit_from_u64
unit_from_u64_f32: _Final = _impl.unit_from_u64_f32
van_der_corput: _Final = _impl.van_der_corput
van_der_corput_f32: _Final = _impl.van_der_corput_f32
weighted_centered_discrepancy_squared: _Final = _impl.weighted_centered_discrepancy_squared
weighted_centered_discrepancy_squared_f32: _Final = _impl.weighted_centered_discrepancy_squared_f32
weighted_l2_star_discrepancy_squared: _Final = _impl.weighted_l2_star_discrepancy_squared
weighted_l2_star_discrepancy_squared_f32: _Final = _impl.weighted_l2_star_discrepancy_squared_f32
wrap_around_discrepancy_squared: _Final = _impl.wrap_around_discrepancy_squared
wrap_around_discrepancy_squared_f32: _Final = _impl.wrap_around_discrepancy_squared_f32

__all__ = [
    "CbcGenerator",
    "InvalidInputError",
    "Kind",
    "LengthMismatchError",
    "LibraryNotFoundError",
    "NullPointerError",
    "PanicError",
    "QmcError",
    "SobolTable",
    "UnknownError",
    "cbc_generator",
    "cbc_generator_f32",
    "centered_discrepancy_squared",
    "centered_discrepancy_squared_f32",
    "digital_shift_sobol_point",
    "digital_shift_sobol_point_f32",
    "dimension_seed",
    "embedded_lattice_point",
    "embedded_lattice_point_f32",
    "embedded_lattice_point_u64",
    "halton_point",
    "halton_point_f32",
    "interlaced_sobol_point",
    "interlaced_sobol_point_f32",
    "interlaced_sobol_point_u64",
    "korobov_generator",
    "l2_star_discrepancy_squared",
    "l2_star_discrepancy_squared_f32",
    "lattice_criterion",
    "lattice_criterion_f32",
    "lattice_point",
    "lattice_point_f32",
    "leaped_halton_point",
    "leaped_halton_point_f32",
    "lms_sobol_point",
    "lms_sobol_point_f32",
    "lms_sobol_point_u64",
    "mix64",
    "mixture_discrepancy_squared",
    "mixture_discrepancy_squared_f32",
    "nth_prime",
    "owen_scramble_u64",
    "owen_sobol_point",
    "owen_sobol_point_f32",
    "owen_van_der_corput",
    "owen_van_der_corput_f32",
    "permuted_halton_point",
    "permuted_halton_point_f32",
    "permuted_radical_inverse",
    "permuted_radical_inverse_f32",
    "radical_inverse",
    "radical_inverse_exact",
    "radical_inverse_f32",
    "scrambled_halton_point",
    "scrambled_halton_point_f32",
    "scrambled_radical_inverse",
    "scrambled_radical_inverse_f32",
    "shifted_lattice_point",
    "shifted_lattice_point_f32",
    "sobol_point",
    "sobol_point_f32",
    "sobol_point_u64",
    "sobol_point_u64_with",
    "sobol_point_with",
    "sobol_point_with_f32",
    "sobol_points_with",
    "sobol_points_with_f32",
    "sobol_table_init",
    "star_discrepancy_1d",
    "star_discrepancy_1d_f32",
    "star_discrepancy_2d",
    "star_discrepancy_2d_f32",
    "symmetric_discrepancy_squared",
    "symmetric_discrepancy_squared_f32",
    "unanchored_discrepancy_squared",
    "unanchored_discrepancy_squared_f32",
    "unit_from_u64",
    "unit_from_u64_f32",
    "van_der_corput",
    "van_der_corput_f32",
    "weighted_centered_discrepancy_squared",
    "weighted_centered_discrepancy_squared_f32",
    "weighted_l2_star_discrepancy_squared",
    "weighted_l2_star_discrepancy_squared_f32",
    "wrap_around_discrepancy_squared",
    "wrap_around_discrepancy_squared_f32",
]

if not TYPE_CHECKING:
    from ._forms import _install

    _install(globals(), _layer)
