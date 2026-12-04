# Copyright (c) 2026 Kevin J. Rice
"""ricemath_qmc: ctypes bindings over the C library of the QMC crate."""

from . import _functions
from ._errors import (
    InvalidInputError,
    Kind,
    LengthMismatchError,
    NullPointerError,
    PanicError,
    QmcError,
    UnknownError,
)
from ._functions import CbcGenerator
from ._native import LibraryNotFoundError, SobolTable

globals().update(_functions.FUNCTIONS)
__version__ = _functions.VERSION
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
]
__all__ += list(_functions.FUNCTIONS)
__all__.sort()
