# Copyright (c) 2026 Kevin J. Rice
"""Check which layer `import pyrmathqmc` uses: the pyo3 module of the wheel, else the ctypes layer.

The gate installs the wheel in a fresh virtual environment and runs this file there with
RICEMATH_QMC_WHEEL_TEST=1. In the source tree the wheel test is skipped and the fallback test runs.
"""

import inspect
import json
import os
import subprocess
import sys
import textwrap
from collections.abc import Callable

import pyrmathqmc
import pytest

# Import pyrmathqmc with pyrmathqmc._native_pyo3 blocked; print the backend and the names.
_BLOCKED = textwrap.dedent(
    """
    import importlib.abc, inspect, json, sys

    class Block(importlib.abc.MetaPathFinder):
        def find_spec(self, name, path=None, target=None):
            if name == "pyrmathqmc._native_pyo3":
                raise ImportError("blocked for the test")
            return None

    sys.meta_path.insert(0, Block())
    import pyrmathqmc as q

    def sig(f):
        return [p.name for p in inspect.signature(f).parameters.values()]

    def mro(c):
        return [b.__name__ for b in c.__mro__]

    items = [(n, getattr(q, n)) for n in q.__all__]
    names = {n: sig(v) for n, v in items if not isinstance(v, type)}
    errors = {n: mro(v) for n, v in items if isinstance(v, type) and issubclass(v, BaseException)}
    out = {"backend": q.BACKEND, "all": q.__all__, "names": names, "errors": errors}
    print(json.dumps(out))
    """
)


def _signature(function: Callable[..., object]) -> list[str]:
    return [p.name for p in inspect.signature(function).parameters.values()]


class _Child(subprocess.Popen):
    """A child interpreter that runs the fixed argument list of the test."""


def _blocked_import() -> dict:
    """Import pyrmathqmc in a new interpreter where the pyo3 module cannot be imported."""
    env = {k: v for k, v in os.environ.items() if k != "RICEMATH_QMC_BACKEND"}
    env["PYTHONPATH"] = os.pathsep.join(p for p in sys.path if p)
    with _Child(
        [sys.executable, "-c", _BLOCKED],
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    ) as child:
        stdout, stderr = child.communicate()
    if child.returncode != 0:
        raise subprocess.CalledProcessError(child.returncode, child.args, stdout, stderr)
    return json.loads(stdout)


def test_native_module_in_use() -> None:
    """Given the installed wheel, when pyrmathqmc is imported, then the pyo3 module is in use."""
    if os.environ.get("RICEMATH_QMC_WHEEL_TEST") != "1":
        pytest.skip("runs in the virtual environment of the installed wheel (tools/gate.sh)")
    # The extension module that __init__ imported (sys.modules can hold its helper module).
    native = vars(pyrmathqmc)["_impl"]
    assert "site-packages" in pyrmathqmc.__file__, pyrmathqmc.__file__
    assert pyrmathqmc.BACKEND == "pyo3"
    # The import spec names the compiled file (the helper code of the module sets its __file__).
    origin = native.__spec__.origin
    assert origin.endswith((".so", ".pyd")), origin
    assert "site-packages" in origin, origin
    for name in vars(pyrmathqmc)["__all__"]:
        public = getattr(pyrmathqmc, name)
        compiled = getattr(native, name)
        if not inspect.isfunction(public):
            assert public is compiled, name
        else:
            assert _signature(public) == _signature(compiled), name
    assert pyrmathqmc.centered_discrepancy_squared([0.5], 1).hex() == (
        native.centered_discrepancy_squared([0.5], 1).hex()
    )
    assert pyrmathqmc.sobol_point(3, 2) == native.sobol_point(3, 2)


def test_fallback_to_ctypes() -> None:
    """Given no pyo3 module, when pyrmathqmc is imported, then ctypes gives the same names."""
    fallback = _blocked_import()
    assert fallback["backend"] == "ctypes"
    assert fallback["all"] == vars(pyrmathqmc)["__all__"]
    for name, params in fallback["names"].items():
        assert params == _signature(getattr(pyrmathqmc, name)), name
    for name, mro in fallback["errors"].items():
        assert mro == [b.__name__ for b in getattr(pyrmathqmc, name).__mro__], name
