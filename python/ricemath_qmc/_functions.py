# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table through one factory."""

import ctypes
import dataclasses
import inspect
from collections.abc import Callable, Sequence
from typing import Any, cast

from . import _native
from ._errors import check

_LIB = _native.load()
_LIB.rm_qmc_version.restype = ctypes.c_char_p
VERSION: str = _LIB.rm_qmc_version().decode()


@dataclasses.dataclass(frozen=True)
class CbcGenerator:
    """Result of `cbc_generator`: the generator and its criterion."""

    generator: list[int]
    criterion: float


# name: Python parameter names in C order. A slice is one parameter; the length of an output or
# work buffer is one parameter; a single output and the detail are not parameters.
_TABLE = {
    "radical_inverse_exact": ("n", "base"),
    "radical_inverse": ("n", "base"),
    "van_der_corput": ("n",),
    "unit_from_u64": ("x",),
    "nth_prime": ("j",),
    "halton_point": ("n", "out"),
    "scrambled_radical_inverse": ("n", "base", "seed"),
    "scrambled_halton_point": ("n", "seed", "out"),
    "leaped_halton_point": ("n", "leap", "out"),
    "permuted_radical_inverse": ("n", "base", "seed"),
    "permuted_halton_point": ("n", "seed", "out"),
    "owen_sobol_point": ("n", "seed", "out"),
    "digital_shift_sobol_point": ("n", "seed", "out"),
    "lms_sobol_point_u64": ("n", "seed", "out"),
    "lms_sobol_point": ("n", "seed", "out"),
    "sobol_point_u64": ("n", "out"),
    "sobol_point": ("n", "out"),
    "interlaced_sobol_point_u64": ("n", "alpha", "out"),
    "interlaced_sobol_point": ("n", "alpha", "out"),
    "sobol_table_init": ("dim",),
    "sobol_point_u64_with": ("table", "n", "out"),
    "sobol_point_with": ("table", "n", "out"),
    "sobol_points_with": ("table", "start", "count", "out"),
    "weighted_l2_star_discrepancy_squared": ("points", "dim", "weights"),
    "weighted_centered_discrepancy_squared": ("points", "dim", "weights"),
    "symmetric_discrepancy_squared": ("points", "dim"),
    "unanchored_discrepancy_squared": ("points", "dim"),
    "l2_star_discrepancy_squared": ("points", "dim"),
    "centered_discrepancy_squared": ("points", "dim"),
    "star_discrepancy_1d": ("points", "work"),
    "star_discrepancy_2d": ("points", "work"),
    "wrap_around_discrepancy_squared": ("points", "dim"),
    "mixture_discrepancy_squared": ("points", "dim"),
    "mix64": ("x",),
    "dimension_seed": ("seed", "j"),
    "lattice_point": ("n", "n_points", "generator", "out"),
    "korobov_generator": ("a", "n_points", "out"),
    "shifted_lattice_point": ("n", "n_points", "generator", "shift", "out"),
    "cbc_generator": ("n_points", "weights", "out", "work"),
    "lattice_criterion": ("n_points", "generator", "weights"),
    "embedded_lattice_point": ("i", "m_max", "generator", "out"),
    "embedded_lattice_point_u64": ("i", "m_max", "generator", "out"),
    "owen_scramble_u64": ("x", "seed"),
    "owen_van_der_corput": ("n", "seed"),
}


def _invoke(name: str, args: tuple[object, ...]) -> object:
    """Call `rm_qmc_<name>` with a detail struct of its own; return its outputs."""
    function = getattr(_LIB, "rm_qmc_" + name)
    function.restype = ctypes.c_int32
    real = "f32" if name.endswith("_f32") else "F"
    values = iter(args)
    argtypes: list[Any] = []
    c_args: list[Any] = []
    outputs: list[Any] = []
    for kind in _native.PROTOTYPES[name]:
        role, _, element = kind.replace("F", real).partition("_")
        if role in _native.SCALARS:
            argtypes.append(_native.SCALARS[role])
            c_args.append(next(values))
            continue
        ctype = _native.ELEMENTS[element or real]
        argtypes.append(ctypes.c_void_p)
        if role == "ins" and element == "tbl":
            c_args.append(ctypes.byref(cast("_native.SobolTable", next(values))))
        elif role == "out":
            holder = ctype()
            outputs.append(holder)
            c_args.append(ctypes.byref(holder))
        else:
            data = next(values)
            if role == "ins":
                data = cast("Sequence[int | float]", data)
                buffer = (ctype * len(data))(*data)
            else:
                buffer = (ctype * cast("int", data))()
            if role == "outs":
                outputs.append(buffer)
            argtypes.append(ctypes.c_size_t)
            c_args += [buffer, len(buffer)]
    detail = _native.Detail()
    function.argtypes = [*argtypes, ctypes.c_void_p]
    check(function(*c_args, ctypes.byref(detail)), detail, _LIB)
    results = [_result(o) for o in outputs]
    if name.startswith("cbc_generator"):
        return CbcGenerator(
            generator=cast("list[int]", results[0]),
            criterion=cast("float", results[1]),
        )
    return results[0]


def _result(output: ctypes.Array | ctypes._SimpleCData | ctypes.Structure) -> object:
    """Convert C outputs to Python values, keeping table storage alive for later calls."""
    if isinstance(output, _native.Fraction):
        return (output.num_hi << 64 | output.num_lo, output.den_hi << 64 | output.den_lo)
    if isinstance(output, _native.SobolTable):
        return output
    return list(output) if isinstance(output, ctypes.Array) else output.value


def _make(name: str, params: tuple[str, ...]) -> Callable[..., object]:
    """Return the public function `name` with the parameters `params`."""

    def function(*args: object) -> object:
        return _invoke(name, args)

    function.__name__ = function.__qualname__ = name
    function.__doc__ = f"Call `rm_qmc_{name}`; raise `QmcError` on a failure."
    function.__dict__["__signature__"] = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params],
    )
    return function


FUNCTIONS = {}
for _name, _params in _TABLE.items():
    FUNCTIONS[_name] = _make(_name, _params)
    if _name + "_f32" in _native.PROTOTYPES:
        FUNCTIONS[_name + "_f32"] = _make(_name + "_f32", _params)
