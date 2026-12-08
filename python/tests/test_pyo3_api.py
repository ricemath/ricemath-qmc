# Copyright (c) 2026 Kevin J. Rice
"""Compare the public functions of the ctypes package pyrmathqmc with the pyo3 module.

Build the extension first: cargo build --manifest-path python/pyo3/Cargo.toml
Run: python3 -m pytest python/tests/test_pyo3_api.py
RICEMATH_QMC_PYO3_LIB names the built extension; the default is the debug build of the package.
RICEMATH_QMC_LIB names the C library of the ctypes layer; the default is the release build.
"""

import array
import ast
import dataclasses
import importlib
import inspect
import itertools
import re
import sys
from collections.abc import Callable, Iterator
from pathlib import Path
from types import ModuleType

import pyrmathqmc
import pytest
from pyrmathqmc import _functions

REPO = Path(__file__).resolve().parents[2]
PACKAGE = REPO / "python" / "pyo3"

# A valid value for each parameter name of the ctypes table.
GOOD = {
    "n": 5,
    "base": 3,
    "seed": 7,
    "x": 12345,
    "j": 2,
    "leap": 3,
    "alpha": 2,
    "dim": 2,
    "start": 1,
    "count": 2,
    "n_points": 8,
    "a": 3,
    "i": 3,
    "m_max": 3,
    "out": 2,
    "work": 4,
    "points": [0.125, 0.25, 0.5, 0.75],
    "weights": [1.0, 0.5],
    "generator": [1, 3],
    "shift": [0.5, 0.25],
}
# Invalid values: empty or wrong-length buffers and out-of-range numbers.
BAD = {
    "base": [0, 1, 4],
    "dim": [0, 3, 65],
    "alpha": [0],
    "n_points": [0],
    "m_max": [0, 70],
    "out": [0, 3, 65],
    "work": [0, 1],
    "count": [0],
    "points": [[], [0.125, 0.25, 0.5]],
    "weights": [[], [1.0, 0.5, 0.25]],
    "generator": [[], [1, 3, 5]],
    "shift": [[], [0.5]],
}


# Reuse the part (a) fixture: it installs the built extension as pyrmathqmc._native_pyo3.
if str(PACKAGE / "tests") not in sys.path:
    sys.path.insert(0, str(PACKAGE / "tests"))
native = importlib.import_module("test_errors").native


def _params(function: Callable[..., object]) -> list[tuple[str, object, object]]:
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def _outcome(function: Callable[..., object], args: tuple) -> tuple[str, object]:
    """Return ("ok", value) or ("error", (class name, status, position, kind name))."""
    try:
        value = function(*args)
    except (ArithmeticError, RuntimeError, ValueError, TypeError) as e:
        if not hasattr(e, "status"):
            return "other", type(e).__name__
        fields = tuple(getattr(e, f) for f in ("status", "position", "kind_name", "name"))
        return "error", (type(e).__name__, *fields)
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        value = dataclasses.astuple(value)
    if type(value).__name__ == "SobolTable":
        value = "table"
    return "ok", value


def _cases(name: str) -> Iterator[tuple[str, dict[str, object]]]:
    """Yield the valid arguments, then each argument with one invalid value."""
    params = list(inspect.signature(_functions.FUNCTIONS[name]).parameters)
    good: dict[str, object] = {p: GOOD.get(p) for p in params}
    yield "good", good
    for p in params:
        for bad in BAD.get(p, []):
            yield f"{p}={bad!r}", good | {p: bad}


def _args(layer: ModuleType, values: dict[str, object]) -> tuple:
    return tuple(
        layer.sobol_table_init(GOOD["dim"]) if p == "table" else v for p, v in values.items()
    )


def test_public_names_match(native: ModuleType) -> None:
    """Each public name of the ctypes layer exists in the pyo3 module."""
    missing = [name for name in vars(pyrmathqmc)["__all__"] if not hasattr(native, name)]
    assert not missing, missing
    for name in _functions.FUNCTIONS:
        assert callable(getattr(native, name)), name


def test_signatures_match(native: ModuleType) -> None:
    """Parameter names, order, kinds and defaults are the same in both layers."""
    for name, function in _functions.FUNCTIONS.items():
        assert _params(getattr(native, name)) == _params(function), name


def test_f64_f32_forms_match(native: ModuleType) -> None:
    """A function has an f32 form in the pyo3 module exactly when it has one in ctypes."""
    ours = {n for n in dir(native) if not n.startswith("_") and callable(getattr(native, n))}
    for name in _functions.FUNCTIONS:
        if name.endswith("_f32"):
            continue
        assert ((name + "_f32") in ours) == ((name + "_f32") in _functions.FUNCTIONS), name
    extra = {n for n in ours if n.endswith("_f32")} - set(_functions.FUNCTIONS)
    assert not extra, extra


def test_errors_match_for_bad_input(native: ModuleType) -> None:
    """For each case both layers give the same result or the same error class and status."""
    failing = set()
    for name, ctypes_function in _functions.FUNCTIONS.items():
        for label, values in _cases(name):
            theirs = _outcome(ctypes_function, _args(pyrmathqmc, values))
            ours = _outcome(getattr(native, name), _args(native, values))
            assert ours == theirs, (name, label)
            if theirs[0] == "error":
                failing.add(name)
    # Each function with a buffer, a base or a dimension has at least one invalid input.
    never = {"mix64", "dimension_seed", "owen_scramble_u64", "unit_from_u64", "van_der_corput"}
    never |= {"owen_van_der_corput", "nth_prime", "sobol_point_u64_with", "sobol_point_with"}
    never |= {n + "_f32" for n in never}
    expected = set(_functions.FUNCTIONS) - never
    assert not expected - failing, expected - failing


@pytest.mark.parametrize("code", ["d", "f"])
def test_buffer_protocol_inputs(native: ModuleType, code: str) -> None:
    """bytes, array.array and memoryview inputs give the result of the ctypes layer."""
    suffix = "_f32" if code == "f" else ""
    points = array.array(code, GOOD["points"])
    shift = array.array(code, GOOD["shift"])
    generator = array.array("Q", GOOD["generator"])
    buffers = {"points": points, "shift": shift, "weights": shift, "generator": generator}
    # The arguments of each call; a buffer is named and given in each form below.
    calls = {
        "l2_star_discrepancy_squared": ("points", 2),
        "star_discrepancy_1d": ("points", 4),
        "weighted_centered_discrepancy_squared": ("points", 2, "weights"),
        "shifted_lattice_point": (3, 8, "generator", "shift", 2),
        "lattice_criterion": (8, "generator", "weights"),
    }
    forms = (
        lambda b: b,
        lambda b: b.tobytes(),
        memoryview,
        lambda b: memoryview(b.tobytes()),
        lambda b: bytearray(b.tobytes()),
    )
    for name, spec in calls.items():
        plain = [list(buffers[a]) if isinstance(a, str) else a for a in spec]
        expected = getattr(pyrmathqmc, name + suffix)(*plain)
        for form in forms:
            args = [form(buffers[a]) if isinstance(a, str) else a for a in spec]
            assert getattr(native, name + suffix)(*args) == expected, (name, form)
    with pytest.raises(ValueError, match="multiple of the item size"):
        native.l2_star_discrepancy_squared(b"\0" * 7, 1)


def test_no_unsafe_and_no_numpy() -> None:
    """The source has no `unsafe` and the manifest has no numpy crate."""
    for path in sorted((PACKAGE / "src").glob("*.rs")):
        assert re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")) is None, path
    manifest = (PACKAGE / "Cargo.toml").read_text(encoding="utf-8")
    assert re.search(r"^\s*numpy\s*=", manifest, re.MULTILINE) is None


def test_cases_cover_every_parameter() -> None:
    """Every parameter name of the ctypes table has a valid value here (or is a table)."""
    signatures = (inspect.signature(f).parameters for f in _functions.FUNCTIONS.values())
    names = set(itertools.chain.from_iterable(signatures))
    assert names - set(GOOD) == {"table"}


def _stub_tree() -> ast.Module:
    stub = REPO / "python" / "pyrmathqmc" / "_native_pyo3.pyi"
    return ast.parse(stub.read_text(encoding="utf-8"))


def test_stubs_match(native: ModuleType) -> None:
    """The .pyi stubs have each public name of the pyo3 module, with the same parameter names."""
    body = _stub_tree().body
    stubs = {
        node.name: [a.arg for a in (*node.args.posonlyargs, *node.args.args, *node.args.kwonlyargs)]
        for node in body
        if isinstance(node, ast.FunctionDef)
    }
    classes = {node.name for node in body if isinstance(node, ast.ClassDef)}
    missing = [n for n in vars(pyrmathqmc)["__all__"] if n not in stubs and n not in classes]
    assert not missing, missing
    assert all(hasattr(native, n) for n in classes), classes
    assert set(stubs) == set(_functions.FUNCTIONS), set(stubs) ^ set(_functions.FUNCTIONS)
    for name in _functions.FUNCTIONS:
        params = [p.name for p in inspect.signature(getattr(native, name)).parameters.values()]
        assert stubs[name] == params, (name, stubs[name], params)
