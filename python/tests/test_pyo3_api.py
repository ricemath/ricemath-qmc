# Copyright (c) 2026 Kevin J. Rice
"""Compare the public functions of the ctypes package pyrmqmc with the pyo3 module.

Build the extension first: cargo build --manifest-path python/pyo3/Cargo.toml
Run: python3 -m pytest python/tests/test_pyo3_api.py
RICEMATH_QMC_PYO3_LIB names the built extension; the default is the debug build of the package.
RICEMATH_QMC_LIB names the C library of the ctypes layer; the default is the release build.
"""

import array
import dataclasses
import importlib
import inspect
import itertools
import os
import re
import shutil
import sys
from collections.abc import Iterator
from pathlib import Path
from types import ModuleType

import pytest

REPO = Path(__file__).resolve().parents[2]
PACKAGE = REPO / "python" / "pyo3"
if str(REPO / "python") not in sys.path:
    sys.path.insert(0, str(REPO / "python"))
_C_LIBRARY = REPO / "target" / "release" / "libricemath_qmc_capi.so"
if "RICEMATH_QMC_LIB" not in os.environ and _C_LIBRARY.is_file():
    os.environ["RICEMATH_QMC_LIB"] = str(_C_LIBRARY)

import pyrmqmc  # noqa: E402
from pyrmqmc import _functions  # noqa: E402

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
    """Put the built extension on the package path as pyrmqmc._native_pyo3."""
    lib = _built_library()
    if not lib.is_file():
        pytest.fail(f"build the extension first: {lib} is missing")
    folder = tmp_path_factory.mktemp("pyo3api")
    target = folder / ("_native_pyo3.pyd" if sys.platform == "win32" else "_native_pyo3.abi3.so")
    shutil.copyfile(lib, target)
    pyrmqmc.__path__.append(str(folder))
    try:
        yield importlib.import_module("pyrmqmc._native_pyo3")
    finally:
        pyrmqmc.__path__.remove(str(folder))


def _params(function: object) -> list[tuple[str, object, object]]:
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def _outcome(function: object, args: tuple) -> tuple[str, object]:
    """Return ("ok", value) or ("error", (class name, status, position, kind name))."""
    try:
        value = function(*args)
    except Exception as e:  # noqa: BLE001
        if not hasattr(e, "status"):
            return "other", type(e).__name__
        return "error", (type(e).__name__, e.status, e.position, e.kind_name, e.name)
    if dataclasses.is_dataclass(value):
        value = dataclasses.astuple(value)
    if type(value).__name__ == "SobolTable":
        value = "table"
    return "ok", value


def _cases(name: str) -> Iterator[tuple[str, dict[str, object]]]:
    """Yield the valid arguments, then each argument with one invalid value."""
    params = list(inspect.signature(_functions.FUNCTIONS[name]).parameters)
    good = {p: GOOD.get(p) for p in params}
    yield "good", good
    for p in params:
        for bad in BAD.get(p, []):
            yield f"{p}={bad!r}", {**good, p: bad}


def _args(layer: ModuleType, values: dict[str, object]) -> tuple:
    return tuple(
        layer.sobol_table_init(GOOD["dim"]) if p == "table" else v for p, v in values.items()
    )


def test_public_names_match(native: ModuleType) -> None:
    """Each public name of the ctypes layer exists in the pyo3 module."""
    missing = [name for name in pyrmqmc.__all__ if not hasattr(native, name)]
    assert missing == []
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
    assert extra == set()


def test_errors_match_for_bad_input(native: ModuleType) -> None:
    """For each case both layers give the same result or the same error class and status."""
    failing = set()
    for name, ctypes_function in _functions.FUNCTIONS.items():
        for label, values in _cases(name):
            theirs = _outcome(ctypes_function, _args(pyrmqmc, values))
            ours = _outcome(getattr(native, name), _args(native, values))
            assert ours == theirs, (name, label)
            if theirs[0] == "error":
                failing.add(name)
    # Each function with a buffer, a base or a dimension has at least one invalid input.
    never = {"mix64", "dimension_seed", "owen_scramble_u64", "unit_from_u64", "van_der_corput"}
    never |= {"owen_van_der_corput", "nth_prime", "sobol_point_u64_with", "sobol_point_with"}
    never |= {n + "_f32" for n in never}
    expected = set(_functions.FUNCTIONS) - never
    assert expected - failing == set()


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
        expected = getattr(pyrmqmc, name + suffix)(*plain)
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
    table = _functions._TABLE  # noqa: SLF001
    names = set(itertools.chain.from_iterable(table.values()))
    assert names - set(GOOD) == {"table"}
