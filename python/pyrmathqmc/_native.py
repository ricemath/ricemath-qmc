# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and describe its functions for ctypes."""

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

ENV_NAME = "RICEMATH_QMC_LIB"
ROOT = Path(__file__).resolve().parents[2]


class LibraryNotFoundError(OSError):
    """The C library is in none of the places that `load` looks in."""


class Fraction(ctypes.Structure):
    """Mirror of `rm_qmc_fraction`."""

    _fields_ = (
        ("num_lo", ctypes.c_uint64),
        ("num_hi", ctypes.c_uint64),
        ("den_lo", ctypes.c_uint64),
        ("den_hi", ctypes.c_uint64),
    )


class Detail(ctypes.Structure):
    """Mirror of `rm_qmc_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


class SobolTable(ctypes.Structure):
    """Mirror of `rm_qmc_sobol_table`."""

    _fields_ = (("storage", ctypes.c_uint64 * 4097),)


def _file_name() -> str:
    if sys.platform == "darwin":
        return "libricemath_qmc_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_qmc_capi.dll"
    return "libricemath_qmc_capi.so"


def _module_file() -> Path | None:
    """Return the file of the pyo3 module (found without an import), or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    origin = getattr(spec, "origin", None)
    return Path(origin) if origin else None


def load() -> ctypes.CDLL:
    """Return the C library.

    Order: `RICEMATH_QMC_LIB`, the wheel `_lib/`, the repo build, then the file of the pyo3 module
    (it holds the C functions when the package was built from the source package).
    """
    bundled = Path(__file__).resolve().parent / "_lib" / _file_name()
    built = ROOT / "target" / "release" / _file_name()
    module = _module_file()
    given = os.environ.get(ENV_NAME)
    if given:
        path = Path(given)
    elif bundled.is_file():
        path = bundled
    elif built.is_file():
        path = built
    else:
        path = module if module is not None else built
    if not path.is_file():
        places = f"{bundled}, {built} or the module file {module}"
        message = f"C library not found: {ENV_NAME}={given!r}, {places}"
        raise LibraryNotFoundError(message)
    return ctypes.CDLL(str(path))


# Scalar kinds, and the element of each pointer kind. `F` is the real kind of the function:
# double, or float for a name that ends in `_f32`.
SCALARS = {"u64": ctypes.c_uint64, "u32": ctypes.c_uint32, "usize": ctypes.c_size_t}
ELEMENTS = {
    "u64": ctypes.c_uint64,
    "u32": ctypes.c_uint32,
    "F": ctypes.c_double,
    "f32": ctypes.c_float,
    "frac": Fraction,
    "tbl": SobolTable,
}

# name: C argument kinds in C order (the export order of `capi/src/lib.rs`); the detail struct is
# always the last C argument and is not listed. "ins_E": const pointer and length; "outs_E" and
# "wk_E": buffer and length; "out_E": one output; "tbl": a table. Each function that has the kind
# `F` also has a twin `<name>_f32`.
_SPEC = {
    "radical_inverse": "u64 u32 out_F",
    "van_der_corput": "u64 out_F",
    "unit_from_u64": "u64 out_F",
    "radical_inverse_exact": "u64 u32 out_frac",
    "nth_prime": "usize out_u32",
    "halton_point": "u64 outs_F",
    "mix64": "u64 out_u64",
    "dimension_seed": "u64 usize out_u64",
    "owen_van_der_corput": "u64 u64 out_F",
    "owen_scramble_u64": "u64 u64 out_u64",
    "scrambled_radical_inverse": "u64 u32 u64 out_F",
    "scrambled_halton_point": "u64 u64 outs_F",
    "leaped_halton_point": "u64 u64 outs_F",
    "permuted_radical_inverse": "u64 u32 u64 out_F",
    "permuted_halton_point": "u64 u64 outs_F",
    "owen_sobol_point": "u64 u64 outs_F",
    "digital_shift_sobol_point": "u64 u64 outs_F",
    "lms_sobol_point_u64": "u64 u64 outs_u64",
    "lms_sobol_point": "u64 u64 outs_F",
    "hammersley_point": "u64 u64 outs_F",
    "halton_points": "u64 usize outs_F",
    "korobov_generator": "u64 u64 outs_u64",
    "lattice_point": "u64 u64 ins_u64 outs_F",
    "shifted_lattice_point": "u64 u64 ins_u64 ins_F outs_F",
    "cbc_generator": "u64 ins_F outs_u64 wk_F out_F",
    "lattice_criterion": "u64 ins_u64 ins_F out_F",
    "embedded_lattice_point": "u64 u32 ins_u64 outs_F",
    "embedded_lattice_point_u64": "u64 u32 ins_u64 outs_u64",
    "sobol_point": "u64 outs_F",
    "sobol_point_u64": "u64 outs_u64",
    "interlaced_sobol_point_u64": "u64 u32 outs_u64",
    "interlaced_sobol_point": "u64 u32 outs_F",
    "sobol_table_init": "usize out_tbl",
    "sobol_point_u64_with": "ins_tbl u64 outs_u64",
    "sobol_point_with": "ins_tbl u64 outs_F",
    "sobol_points_with": "ins_tbl u64 usize outs_F",
    "l2_star_discrepancy_squared": "ins_F usize out_F",
    "centered_discrepancy_squared": "ins_F usize out_F",
    "wrap_around_discrepancy_squared": "ins_F usize out_F",
    "mixture_discrepancy_squared": "ins_F usize out_F",
    "symmetric_discrepancy_squared": "ins_F usize out_F",
    "unanchored_discrepancy_squared": "ins_F usize out_F",
    "weighted_l2_star_discrepancy_squared": "ins_F usize ins_F out_F",
    "weighted_centered_discrepancy_squared": "ins_F usize ins_F out_F",
    "star_discrepancy_1d": "ins_F wk_F out_F",
    "star_discrepancy_2d": "ins_F wk_F out_F",
}
PROTOTYPES: dict[str, tuple[str, ...]] = {}
for _name, _text in _SPEC.items():
    PROTOTYPES[_name] = tuple(_text.split())
    if "F" in _text:
        PROTOTYPES[_name + "_f32"] = tuple(_text.replace("F", "f32").split())
