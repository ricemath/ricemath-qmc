# Copyright (c) 2026 Kevin J. Rice
"""Check that the exception classes of pyrmqmc._native_pyo3 match those of the ctypes layer.

The ctypes layer is python/pyrmqmc/_errors.py. Run:
cargo build --manifest-path python/pyo3/Cargo.toml
python3 -m pytest python/pyo3/tests/test_errors.py
RICEMATH_QMC_PYO3_LIB names the built extension; the default is the debug build of the package.
"""

import importlib
import os
import shutil
import sys
from collections.abc import Iterator
from pathlib import Path
from types import ModuleType

import pyrmqmc
import pytest
from pyrmqmc import _errors
from pyrmqmc._native import Detail

PACKAGE = Path(__file__).resolve().parents[1]
CLASS_NAMES = (
    "QmcError",
    "InvalidInputError",
    "LengthMismatchError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
# Each kind alone, with an argument position, and kind numbers that the library does not define.
STATUSES = (1, 2, 3, 4, 5, 257, 515, 771, 1028, 0x105, 6, 255, 256 + 6)


class _KindNames:
    """A stand-in for the C library: only rm_qmc_error_kind_name, which check() calls."""

    def __init__(self) -> None:
        def kind_name(code: int) -> bytes:
            return {
                1: b"invalid_input",
                2: b"length_mismatch",
                3: b"null_pointer",
                4: b"panic",
            }.get(code & 255, b"unknown_error")

        self.rm_qmc_error_kind_name = kind_name


def _built_library() -> Path:
    given = os.environ.get("RICEMATH_QMC_PYO3_LIB")
    if given:
        return Path(given)
    suffix = {"darwin": "lib_native_pyo3.dylib", "win32": "_native_pyo3.dll"}.get(
        sys.platform, "lib_native_pyo3.so"
    )
    return PACKAGE / "target" / "debug" / suffix


@pytest.fixture(scope="module")
def native(tmp_path_factory: pytest.TempPathFactory) -> Iterator[ModuleType]:
    """Install the built extension for development: put it on the package path as _native_pyo3."""
    lib = _built_library()
    if not lib.is_file():
        pytest.fail(f"build the extension first: {lib} is missing")
    folder = tmp_path_factory.mktemp("pyo3")
    target = folder / ("_native_pyo3.pyd" if sys.platform == "win32" else "_native_pyo3.abi3.so")
    shutil.copyfile(lib, target)
    pyrmqmc.__path__.append(str(folder))
    try:
        yield importlib.import_module("pyrmqmc._native_pyo3")
    finally:
        pyrmqmc.__path__.remove(str(folder))


def _ctypes_class(status: int) -> type:
    """Return the class that the ctypes layer raises for `status`."""
    with pytest.raises(_errors.QmcError) as caught:
        _errors.check(status, Detail(), _KindNames())
    return type(caught.value)


def _shape(cls: type) -> tuple:
    return cls.__name__, tuple(base.__name__ for base in cls.__mro__)


def test_native_module_imports(native: ModuleType) -> None:
    """The built module imports as pyrmqmc._native_pyo3."""
    assert native.__name__ == "pyrmqmc._native_pyo3"
    assert importlib.import_module("pyrmqmc._native_pyo3") is native


def test_error_classes_match_ctypes(native: ModuleType) -> None:
    """Each class has the name, bases, fields and status numbers of the ctypes layer."""
    for name in CLASS_NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours is not theirs
        assert ours.__module__ == "pyrmqmc._native_pyo3"
        assert _shape(ours) == _shape(theirs), name
        assert issubclass(ours, Exception)
        assert ours.__doc__ == theirs.__doc__, name
    # The status numbers (kinds) are the same.
    assert {k.name: int(k) for k in native.Kind} == {k.name: int(k) for k in _errors.Kind}
    # An instance has the same fields as an instance of the ctypes layer.
    for name in CLASS_NAMES:
        ours = getattr(native, name)(259, "invalid_input")
        theirs = getattr(_errors, name)(259, Detail(), "invalid_input")
        assert sorted(vars(ours)) == sorted(vars(theirs)), name
        assert (ours.status, ours.kind, ours.kind_name) == (
            theirs.status,
            theirs.kind,
            theirs.kind_name,
        )
        assert str(ours) == str(theirs)


def test_status_maps_to_same_class(native: ModuleType) -> None:
    """Each C status and each core error selects the class of the ctypes layer."""
    for status in STATUSES:
        assert _shape(native.error_class(status)) == _shape(_ctypes_class(status)), status

    with pytest.raises(native.InvalidInputError) as caught:
        native.raise_core_error("invalid_input")
    error = caught.value
    assert _shape(type(error)) == _shape(_ctypes_class(error.status))
    assert isinstance(error, ValueError)
    assert (error.status, error.kind, error.kind_name, error.position) == (
        1,
        1,
        "invalid_input",
        None,
    )
    assert (error.name, error.reason) == ("base", "the base must be a prime")
    assert (error.expected, error.found, error.index) == (None, None, None)

    with pytest.raises(native.LengthMismatchError) as caught:
        native.raise_core_error("length_mismatch")
    error = caught.value
    assert _shape(type(error)) == _shape(_ctypes_class(error.status))
    assert (error.status, error.kind_name, error.name) == (2, "length_mismatch", "generator")
    assert (error.expected, error.found) == (3, 2)
    assert str(error) == "length_mismatch: generator: "

    with pytest.raises(ValueError, match="no sample error"):
        native.raise_core_error("panic")
