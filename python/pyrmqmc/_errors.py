# Copyright (c) 2026 Kevin J. Rice
"""Errors raised for the status codes of the C library."""

import ctypes
import enum

from ._native import Detail

_POSITION_BASE = 256
_FIELDS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class Kind(enum.IntEnum):
    """Error kinds of the C library."""

    INVALID_INPUT = 1
    LENGTH_MISMATCH = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class QmcError(Exception):
    """Base class: the status code and the detail of one failed call."""

    def __init__(self, status: int, detail: Detail, kind_name: str) -> None:
        """Keep the status and the number fields that the detail marks as set."""
        self.status = status
        self.kind = status & 255
        self.kind_name = kind_name
        self.name = detail.field.decode("utf-8", "replace")
        self.reason = detail.reason.decode("utf-8", "replace")
        self.position = (status >> 8) - 1 if status >= _POSITION_BASE else None
        for bit, field in _FIELDS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{kind_name}: {self.name}: {self.reason}")


class InvalidInputError(QmcError, ValueError):
    """An argument has an invalid value."""


class LengthMismatchError(QmcError, ValueError):
    """A slice has the wrong length."""


class NullPointerError(QmcError, ValueError):
    """A pointer is null."""


class PanicError(QmcError, ArithmeticError):
    """The library failed inside a computation."""


class UnknownError(QmcError, RuntimeError):
    """The library reported an error that has no kind."""


_CLASSES = {
    Kind.INVALID_INPUT: InvalidInputError,
    Kind.LENGTH_MISMATCH: LengthMismatchError,
    Kind.NULL_POINTER: NullPointerError,
    Kind.PANIC: PanicError,
}


def check(code: int, detail: Detail, lib: ctypes.CDLL) -> None:
    """Raise the error class of `code`; return when `code` is 0."""
    if code == 0:
        return
    lib.rm_qmc_error_kind_name.restype = ctypes.c_char_p
    name = lib.rm_qmc_error_kind_name(code).decode()
    kind = code & 255
    cls = _CLASSES.get(Kind(kind), UnknownError) if kind in set(Kind) else UnknownError
    raise cls(code, detail, name)
