#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Tests of part 1 of the ctypes package: loader, errors and 21 functions with their f32 twins."""

import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_qmc as q

ROOT = Path(__file__).resolve().parents[2]
PYTHON_DIR = ROOT / "python"


def bits(value: float, *, single: bool) -> bytes:
    """Return the bit pattern of `value` as a double or a single."""
    return struct.pack("<f" if single else "<d", value)


# The expected values below are exact binary fractions (the lattice points have a power of two as
# the number of points), so their bit patterns do not depend on a rounding rule. The Rust core
# bit patterns of the remaining functions come from the fixture replay of the gate
# (RICEMATH_QMC_RESULTS), not from this file.
LATTICE = [
    ("lattice_point", (3, 8, [1, 3], 2), [3 / 8, 1 / 8]),
    ("lattice_point", (5, 8, [1, 3], 2), [5 / 8, 7 / 8]),
    ("shifted_lattice_point", (1, 8, [1, 3], [0.25, 0.5], 2), [0.375, 0.875]),
    ("shifted_lattice_point", (2, 8, [1, 3], [0.25, 0.5], 2), [0.5, 0.25]),
]


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(("name", "args", "want"), LATTICE)
def test_lattice_bits(name: str, args: tuple, want: list[float], *, single: bool) -> None:
    """A lattice point and its f32 twin return the exact bits."""
    function = getattr(q, name + ("_f32" if single else ""))
    got = function(*args)
    assert [bits(v, single=single) for v in got] == [bits(v, single=single) for v in want]


@pytest.mark.parametrize(("a", "want"), [(3, [1, 3, 1]), (5, [1, 5, 1])])
def test_korobov_generator(a: int, want: list[int]) -> None:
    """The Korobov generator holds the powers of `a` modulo the number of points."""
    assert q.korobov_generator(a, 8, 3) == want


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(
    ("name", "args", "want"),
    [
        ("l2_star_discrepancy_squared", ([0.5], 1), 1 / 12),
        ("star_discrepancy_1d", ([0.5], 1), 0.5),
    ],
)
def test_discrepancy_values(name: str, args: tuple, want: float, *, single: bool) -> None:
    """A discrepancy of one centre point matches its closed form, in f64 and f32."""
    function = getattr(q, name + ("_f32" if single else ""))
    assert function(*args) == pytest.approx(want, rel=1e-6 if single else 1e-12)


@pytest.mark.parametrize("single", [False, True])
def test_weighted_equals_unweighted(*, single: bool) -> None:
    """Unit weights give the unweighted value."""
    suffix = "_f32" if single else ""
    points = [0.25, 0.75, 0.5, 0.125]
    plain = getattr(q, "l2_star_discrepancy_squared" + suffix)(points, 2)
    weighted = getattr(q, "weighted_l2_star_discrepancy_squared" + suffix)(points, 2, [1.0, 1.0])
    assert weighted == pytest.approx(plain, rel=1e-5)


@pytest.mark.parametrize("name", ["wrap_around_discrepancy_squared", "mixture_discrepancy_squared"])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_periodic_runs(name: str, suffix: str) -> None:
    """A periodic discrepancy is finite for valid points."""
    value = getattr(q, name + suffix)([0.25, 0.75, 0.5, 0.125], 2)
    assert 0.0 <= value < 10.0


def test_hash_and_owen() -> None:
    """The integer functions are deterministic and depend on their inputs."""
    assert q.mix64(1) == q.mix64(1) != q.mix64(2)
    assert q.dimension_seed(7, 0) != q.dimension_seed(7, 1)
    assert q.owen_scramble_u64(1, 9) == q.owen_scramble_u64(1, 9) != q.owen_scramble_u64(2, 9)
    for suffix in ("", "_f32"):
        assert 0.0 <= getattr(q, "owen_van_der_corput" + suffix)(3, 5) < 1.0


def test_cbc_and_criterion() -> None:
    """The criterion of the CBC generator equals `lattice_criterion` of that generator."""
    result = q.cbc_generator(8, [1.0, 1.0], 2, 8)
    assert len(result.generator) == 2
    assert result.criterion == pytest.approx(q.lattice_criterion(8, result.generator, [1.0, 1.0]))
    assert q.cbc_generator_f32(8, [1.0, 1.0], 2, 8).generator == result.generator


def test_embedded_points() -> None:
    """The float embedded point is the integer point scaled by 2**-64."""
    ints = q.embedded_lattice_point_u64(3, 3, [1, 3], 2)
    floats = q.embedded_lattice_point(3, 3, [1, 3], 2)
    assert floats == pytest.approx([v / 2**64 for v in ints])
    assert q.embedded_lattice_point_f32(3, 3, [1, 3], 2) == pytest.approx(floats, abs=1e-6)


ERRORS = [
    ("lattice_point", (0, 8, [1, 3], 3)),
    ("l2_star_discrepancy_squared", ([0.5, 0.5, 0.0], 2)),
    ("wrap_around_discrepancy_squared", ([], 1)),
]


@pytest.mark.parametrize(("name", "args"), ERRORS)
def test_error_fields(name: str, args: tuple) -> None:
    """An error input raises a class that holds the status, name, reason and position."""
    with pytest.raises(q.QmcError) as raised:
        getattr(q, name)(*args)
    error = raised.value
    assert isinstance(error, ValueError)
    assert error.kind in {1, 2}
    assert error.status & 255 == error.kind
    assert error.name
    assert error.reason
    assert error.position is None or error.position == (error.status >> 8) - 1
    assert error.kind_name in {"invalid_input", "length_mismatch"}


def pyi_signatures() -> dict[str, list[str]]:
    """Return the parameter names of each function of the stub file."""
    tree = ast.parse((PYTHON_DIR / "ricemath_qmc" / "__init__.pyi").read_text())
    return {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }


def test_stub_matches_package() -> None:
    """Each name of `__all__` is in the stub, with the same parameter names."""
    stub = pyi_signatures()
    classes = {
        n.name
        for n in ast.parse((PYTHON_DIR / "ricemath_qmc" / "__init__.pyi").read_text()).body
        if isinstance(n, ast.ClassDef)
    }
    for name in q.__all__:
        function = getattr(q, name)
        if inspect.isfunction(function):
            assert list(inspect.signature(function).parameters) == stub[name], name
        else:
            assert name in classes, name


def test_version_is_cargo_version() -> None:
    """`__version__` is the version of `Cargo.toml`."""
    text = (ROOT / "Cargo.toml").read_text()
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    assert match
    assert q.__version__ == match.group(1)


def test_missing_library_fails_import() -> None:
    """A missing `RICEMATH_QMC_LIB` file makes the import fail with `LibraryNotFoundError`."""
    env = {**os.environ, "RICEMATH_QMC_LIB": str(ROOT / "target" / "no-such-library.so")}
    env["PYTHONPATH"] = str(PYTHON_DIR)
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_qmc"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
