# Copyright (c) 2026 Kevin J. Rice
"""Select native number forms while retaining the binding's public names."""

import ctypes
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import cache, wraps
from types import ModuleType
from typing import Any, SupportsFloat, TypeGuard

from . import _errors, _native
from ._number_forms import FORMS


class _Ratio(ctypes.Structure):
    """The C library's signed 64-bit ratio input."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _is_float32(value: object) -> TypeGuard[SupportsFloat]:
    """Recognize numpy.float32 only when numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked_float(value: object) -> float:
    """Convert a mixed real input, refusing integers that lose bits."""
    if isinstance(value, bool):
        msg = "bool is not a real argument"
        raise TypeError(msg)
    if not isinstance(value, (int, float, Fraction)) and not _is_float32(value):
        msg = "real arguments must be float, int, Fraction or numpy.float32"
        raise TypeError(msg)
    result = float(value)
    if isinstance(value, int) and (not math.isfinite(result) or int(result) != value):
        msg = "integer is not exactly representable as float64"
        raise ValueError(msg)
    return result


@cache
def _library() -> ctypes.CDLL:
    """Load the native library only when a ratio call needs it."""
    return _native.load()


def _ratio_call(name: str, args: list[Any], spec: dict) -> object:
    """Call the C rounded ratio export with Python-owned input and work buffers."""
    library = _library()
    real = spec["real"]
    c_args = []
    buffers = []
    for index, arg in enumerate(args):
        if index in real:
            values = []
            for value in arg:
                fraction = Fraction(value)
                if (
                    not -(2**63) <= fraction.numerator < 2**63
                    or not 0 < fraction.denominator < 2**63
                ):
                    msg = "ratio components must fit signed 64-bit integers"
                    raise OverflowError(msg)
                values.append(_Ratio(fraction.numerator, fraction.denominator))
            buffer = (_Ratio * len(values))(*values)
            buffers.append(buffer)
            c_args.extend((buffer, ctypes.c_size_t(len(buffer))))
        elif isinstance(arg, int):
            if not 0 <= arg < 2**64:
                msg = "integer argument is outside the C input range"
                raise OverflowError(msg)
            scalar = (
                ctypes.c_size_t
                if spec["scalars"].get(spec["params"][index]) == "size_t"
                else ctypes.c_uint64
            )
            if arg >= 2 ** (8 * ctypes.sizeof(scalar)):
                msg = "integer argument is outside the C input range"
                raise OverflowError(msg)
            c_args.append(scalar(arg))
        else:
            if any(
                not isinstance(value, int) or isinstance(value, bool) or not 0 <= value < 2**64
                for value in arg
            ):
                msg = "generator entries must be unsigned 64-bit integers"
                raise ValueError(msg)
            buffer = (ctypes.c_uint64 * len(arg))(*arg)
            buffers.append(buffer)
            c_args.extend((buffer, ctypes.c_size_t(len(buffer))))
    work = (ctypes.c_double * sum(len(args[i]) for i in real))()
    output, detail = ctypes.c_double(), _native.Detail()
    c_args.extend((work, ctypes.c_size_t(len(work)), ctypes.byref(output), ctypes.byref(detail)))
    function = getattr(library, "rm_qmc_" + name)
    function.restype = ctypes.c_int32
    _errors.check(function(*c_args), detail, library)
    return output.value


def _make(
    layer: ModuleType, name: str, spec: dict, *, single: bool = False
) -> Callable[..., object]:
    """Build one dispatcher from its generated description."""
    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in spec["params"]]
    )

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        real = spec["real"]
        elements = [value for i in real for value in values[i]]
        # Validate before either backend can coerce a Python integer or bool.
        if any(isinstance(value, bool) for value in elements + values):
            msg = "bool is not a numeric argument"
            raise TypeError(msg)
        all_f32 = bool(elements) and all(_is_float32(value) for value in elements)
        exact = any(isinstance(value, (int, Fraction)) for value in elements)
        mixed = any(isinstance(value, float) or _is_float32(value) for value in elements)
        if exact and not mixed and spec["ratio"] and not single:
            try:
                return _ratio_call(spec["ratio"], values, spec)
            except _errors.QmcError as error:
                # Each backend exposes its own exception classes with the same fields.
                error_type = getattr(layer, type(error).__name__)
                if isinstance(error, error_type):
                    raise
                translated = error_type.__new__(error_type)
                Exception.__init__(translated, str(error))
                translated.__dict__.update(error.__dict__)
                raise translated from None
        for index in real:
            values[index] = [_checked_float(value) for value in values[index]]
        if single or all_f32:
            for index in real:
                if any(
                    math.isfinite(value) and abs(value) > (2 - 2**-23) * 2**127
                    for value in values[index]
                ):
                    msg = "real argument is outside the float32 range"
                    raise OverflowError(msg)
        target = spec["f32"] if single or all_f32 else name
        return getattr(layer, target)(*values)

    call = wraps(getattr(layer, name + ("_f32" if single else "")))(call)
    call.__dict__["__signature__"] = signature
    return call


def _install(namespace: dict[str, Any], layer: ModuleType) -> None:
    """Install generated dispatchers without adding public names."""
    for name, spec in FORMS.items():
        namespace[name] = _make(layer, name, spec)
        if spec["f32"]:
            namespace[spec["f32"]] = _make(layer, name, spec, single=True)
