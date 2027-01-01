# Copyright (c) 2026 Kevin J. Rice
"""Type-directed number forms preserve plain calls and reject lossy inputs."""

import ast
import csv
import re
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathqmc as q
import pytest
from pyrmathqmc import _forms
from pyrmathqmc._number_forms import FORMS
from test_wheel_pyo3 import _Child

ROOT = Path(__file__).resolve().parents[2]


def test_fraction_dispatch() -> None:
    """Given exact list inputs, when called, then the rounded ratio route agrees."""
    assert q.centered_discrepancy_squared([Fraction(1, 2)], 1) == q.centered_discrepancy_squared(
        [0.5], 1
    )


def test_large_integer_refused() -> None:
    """Given 2**53+1, when a rounded ratio form receives it, then it raises."""
    with pytest.raises((ValueError, OverflowError)):
        q.weighted_l2_star_discrepancy_squared([Fraction(1, 2)], 1, [2**53 + 1])


def test_bool_refused() -> None:
    """Given bool in a real list, when dispatched, then it is refused."""
    with pytest.raises(TypeError):
        q.centered_discrepancy_squared([True], 1)


@pytest.mark.parametrize("name", sorted(FORMS))
def test_table_examples(name: str) -> None:
    """Given each table example, when dispatched, then every available form agrees."""
    spec = FORMS[name]
    args = _example(name)
    plain = getattr(q, name)(*args)
    assert plain == getattr(vars(q)["_impl"], name)(*args)
    single = getattr(q, spec["f32"])(*args)
    assert single == getattr(vars(q)["_impl"], spec["f32"])(*args)
    if spec["ratio"]:
        for convert in (Fraction, int):
            exact = list(args)
            rounded = list(args)
            for index in spec["real"]:
                exact[index] = [convert(value) for value in args[index]]
                rounded[index] = [float(value) for value in exact[index]]
            assert getattr(q, name)(*exact) == getattr(q, name)(*rounded)


@pytest.mark.parametrize("name", sorted(FORMS))
def test_numpy_float32_dispatch(name: str) -> None:
    """Given float32 real inputs, when called, then the native f32 form does the work."""
    numpy = pytest.importorskip("numpy")
    spec = FORMS[name]
    args = _example(name)
    for index in spec["real"]:
        args[index] = [numpy.float32(value) for value in args[index]]
    assert getattr(q, name)(*args) == getattr(q, spec["f32"])(*args)


def test_coverage_matches_table() -> None:
    """Given the form list, when coverage runs, then every bound form exists or has a reason."""
    rows = _rows()
    source = (ROOT / "python/pyrmathqmc/_native_pyo3.pyi").read_text()
    expected = {
        node.name
        for node in ast.parse(source).body
        if isinstance(node, ast.FunctionDef)
        and node.name in rows
        and any(ast.unparse(arg.annotation) == "Sequence[float]" for arg in node.args.args)
    }
    assert set(FORMS) == expected
    page = (ROOT / "python/README.md").read_text().split("## Number types\n")[1].split("\n## ")[0]
    for name in expected:
        spec, row = FORMS[name], rows[name]
        assert bool(spec["ratio"]) == (row["ratio"] != "-")
        assert bool(spec["f32"]) == (row["f32"] != "-")
        assert callable(getattr(q, name))
        if spec["f32"]:
            assert callable(getattr(q, spec["f32"]))
        if not spec["ratio"]:
            assert f"`{name}`" in page
    assert not any(name.endswith(("_ratio", "_i64")) for name in q.__all__)


@pytest.mark.parametrize("name", [name for name in FORMS if FORMS[name]["ratio"]])
def test_rounded_ratio_rejects_large_integer(name: str) -> None:
    """Given an inexact f64 integer, when any rounded ratio form runs, then it refuses it."""
    spec = FORMS[name]
    args = _example(name)
    for index in spec["real"]:
        args[index] = [Fraction(value) for value in args[index]]
    args[spec["real"][-1]][0] = 2**53 + 1
    with pytest.raises((ValueError, OverflowError)):
        getattr(q, name)(*args)


def test_mixed_large_integer_refused() -> None:
    """Given a float beside a lossy integer, when called, then conversion is refused."""
    with pytest.raises(ValueError, match="representable"):
        q.weighted_l2_star_discrepancy_squared([0.5], 1, [2**53 + 1])


def test_zero_denominator_refused() -> None:
    """Given a zero denominator, when constructing a ratio input, then it raises."""
    with pytest.raises(ZeroDivisionError):
        q.centered_discrepancy_squared([Fraction(1, 0)], 1)


def test_ratio_bounds() -> None:
    """Given oversized ratio components, when dispatched, then C narrowing cannot wrap them."""
    for value in (Fraction(1, 2**63), Fraction(2**63, 1)):
        with pytest.raises(OverflowError, match="64-bit"):
            q.centered_discrepancy_squared([value], 1)


def test_float32_overflow() -> None:
    """Given a value above f32 range, when an f32 form runs, then it raises."""
    with pytest.raises(OverflowError, match="float32"):
        q.weighted_l2_star_discrepancy_squared_f32([0.5], 1, [2**128])


def test_ratio_errors_use_public_classes() -> None:
    """Given an invalid ratio, when C fails, then public errors retain their fields."""
    with pytest.raises(q.InvalidInputError) as caught:
        q.centered_discrepancy_squared([Fraction(-1, 2)], 1)
    assert caught.value.name == "points"
    assert caught.value.status != 0


def _rows() -> dict[str, dict[str, str]]:
    """Read the authoritative number-form rows."""
    with (ROOT / "docs/number-forms.tsv").open() as stream:
        return {row["function"]: row for row in csv.DictReader(stream, delimiter="\t")}


def _example(name: str) -> list:
    """Translate the table's Rust argument notation to the existing Python binding."""
    text = _rows()[name]["example"]
    text = re.sub(r"_(?:f|u|i)(?:32|64)\b|&(?:mut )?", "", text)
    text = re.sub(r"\[([^][;]+);\s*(\d+)\]", r"[\1] * \2", text)
    # Repetition is the only expression beyond literals in these binding examples.
    tree = ast.parse("[" + text + "]", mode="eval")
    for node in ast.walk(tree):
        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Mult):
            node.__class__ = ast.List
            node.elts = node.left.elts * node.right.value
            node.ctx = ast.Load()
    values = ast.literal_eval(tree)
    return [
        len(value) if param in {"out", "work"} else value
        for param, value in zip(FORMS[name]["params"], values, strict=True)
    ]


@pytest.mark.parametrize(
    ("values", "route"),
    [
        ([0.5], "plain"),
        ([0], "ratio"),
        ([Fraction(1, 2)], "ratio"),
        ([Fraction(1, 2), 0.5], "plain"),
        ([0, 0.5], "plain"),
    ],
)
def test_dispatch_calls_selected_backend(
    monkeypatch: pytest.MonkeyPatch,
    values: list,
    route: str,
) -> None:
    """Given input types, when dispatched, then the selected native entry is called."""
    plain, ratio = object(), object()
    monkeypatch.setattr(vars(q)["_impl"], "centered_discrepancy_squared", lambda *_args: plain)
    monkeypatch.setattr(_forms, "_ratio_call", lambda *_args: ratio)
    assert q.centered_discrepancy_squared(values, 1) is (ratio if route == "ratio" else plain)


def test_numpy_dispatch_calls_native_f32(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given NumPy float32 inputs, when dispatched, then the native f32 entry is called."""
    numpy = pytest.importorskip("numpy")
    single = object()
    monkeypatch.setattr(vars(q)["_impl"], "centered_discrepancy_squared_f32", lambda *_args: single)
    assert q.centered_discrepancy_squared([numpy.float32(0.5)], 1) is single


def test_import_does_not_load_numpy() -> None:
    """Given a new interpreter, when the package loads, then NumPy stays unloaded."""
    with _Child(
        [sys.executable, "-c", "import sys, pyrmathqmc; print('numpy' in sys.modules)"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    ) as child:
        stdout, stderr = child.communicate(timeout=5)
    assert child.returncode == 0, stderr
    assert stdout == "False\n"
