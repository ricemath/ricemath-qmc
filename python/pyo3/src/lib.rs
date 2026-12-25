// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmathqmc._native_pyo3` (Python route 1).
//!
//! This part holds the exception classes. They have the names, the base classes, the fields and the
//! status numbers of `python/pyrmathqmc/_errors.py`, and a core error maps to the class that the ctypes
//! layer raises for the same C status (`capi/src/lib.rs`, `fault_of` and `error_code`).
//! The module `functions` holds the public functions of the ctypes package.

mod functions;
mod keep;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyType};
use ricemath_qmc::Error;

/// The status numbers (error kinds) of the C library, as in `Kind` of `_errors.py`.
const INVALID_INPUT: i32 = 1;
const LENGTH_MISMATCH: i32 = 2;
const NULL_POINTER: i32 = 3;
const PANIC: i32 = 4;
const UNKNOWN_ERROR: i32 = 5;

/// The class definitions. Each `__init__` takes the fields of the C detail as keywords, so that an
/// instance has the same attributes as an instance of the ctypes layer.
const CLASSES: &core::ffi::CStr = cr#"
import dataclasses
import enum


@dataclasses.dataclass(frozen=True)
class CbcGenerator:
    """Result of `cbc_generator`: the generator and its criterion."""

    generator: list[int]
    criterion: float


class LibraryNotFoundError(OSError):
    """The C library is not found (kept for the names of the ctypes package)."""


class Kind(enum.IntEnum):
    """Error kinds of the C library."""

    INVALID_INPUT = 1
    LENGTH_MISMATCH = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class QmcError(Exception):
    """Base class: the status code and the detail of one failed call."""

    def __init__(self, status, kind_name, name="", reason="", position=None, expected=None,
                 found=None, index=None, expected_value=None, found_value=None):
        """Keep the status and the number fields that are set."""
        self.status = status
        self.kind = status & 255
        self.kind_name = kind_name
        self.name = name
        self.reason = reason
        self.position = position
        self.expected = expected
        self.found = found
        self.index = index
        self.expected_value = expected_value
        self.found_value = found_value
        super().__init__(f"{kind_name}: {name}: {reason}")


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
"#;

/// The names that the module exports from `CLASSES`.
const EXPORTS: [&str; 9] = [
    "CbcGenerator",
    "LibraryNotFoundError",
    "Kind",
    "QmcError",
    "InvalidInputError",
    "LengthMismatchError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The class name and the kind name of a status, as the ctypes layer selects them.
fn class_of(status: i32) -> (&'static str, &'static str) {
    match status & 255 {
        INVALID_INPUT => ("InvalidInputError", "invalid_input"),
        LENGTH_MISMATCH => ("LengthMismatchError", "length_mismatch"),
        NULL_POINTER => ("NullPointerError", "null_pointer"),
        PANIC => ("PanicError", "panic"),
        UNKNOWN_ERROR => ("UnknownError", "unknown_error"),
        _ => ("UnknownError", "unknown"),
    }
}

/// Make the Python exception of a core error: the status and fields that the C layer writes.
/// `inputs` are the C argument names of the call; the status holds the position of the argument
/// that the error names, as `error_code` of `capi/src/lib.rs` does. With no names, no position.
fn to_py_err(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyResult<PyErr> {
    let fields = PyDict::new(py);
    let status = match e {
        Error::InvalidInput { name, reason } => {
            fields.set_item("name", name)?;
            fields.set_item("reason", reason)?;
            INVALID_INPUT
        }
        Error::LengthMismatch {
            name,
            expected,
            got,
        } => {
            fields.set_item("name", name)?;
            fields.set_item("expected", expected)?;
            fields.set_item("found", got)?;
            LENGTH_MISMATCH
        }
        _ => UNKNOWN_ERROR,
    };
    let position = match e {
        Error::InvalidInput { name, .. } | Error::LengthMismatch { name, .. } => {
            inputs.iter().position(|v| v == name)
        }
        _ => None,
    };
    let status = match position {
        Some(k) => {
            fields.set_item("position", k)?;
            status + i32::try_from((k + 1) * 256).unwrap_or_default()
        }
        None => status,
    };
    let (class, kind_name) = class_of(status);
    let module = py.import("pyrmathqmc._native_pyo3")?;
    let value = module
        .getattr(class)?
        .call((status, kind_name), Some(&fields))?;
    Ok(PyErr::from_value(value))
}

/// Return the exception class that the ctypes layer raises for the C status `status`.
#[pyfunction]
fn error_class(py: Python<'_>, status: i32) -> PyResult<Bound<'_, PyType>> {
    let module = py.import("pyrmathqmc._native_pyo3")?;
    Ok(module.getattr(class_of(status).0)?.cast_into::<PyType>()?)
}

/// Raise the Python exception of a sample core error (`invalid_input` or `length_mismatch`).
/// The tests use it to check the error mapping of the module.
#[pyfunction]
fn raise_core_error(py: Python<'_>, kind_name: &str) -> PyResult<()> {
    let e = match kind_name {
        "invalid_input" => Error::InvalidInput {
            name: "base",
            reason: "the base must be a prime",
        },
        "length_mismatch" => Error::LengthMismatch {
            name: "generator",
            expected: 3,
            got: 2,
        },
        _ => {
            return Err(PyValueError::new_err(format!(
                "no sample error {kind_name}"
            )));
        }
    };
    Err(to_py_err(py, &e, &[])?)
}

/// The module `pyrmathqmc._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let classes = PyModule::from_code(py, CLASSES, c"_native_pyo3.py", c"pyrmathqmc._native_pyo3")?;
    for name in EXPORTS {
        m.add(name, classes.getattr(name)?)?;
    }
    m.add_function(wrap_pyfunction!(error_class, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    functions::register(m)?;
    Ok(())
}
