# Copyright (c) 2026 Kevin J. Rice
"""Part 2 bindings preserve core outputs and per-call C error details."""

import pytest
import ricemath_qmc as q


def test_exact_fraction() -> None:
    """Given a base and index, when called, then return the exact fraction pair."""
    assert q.radical_inverse_exact(5, 2) == (5, 8)


def test_table_initialization() -> None:
    """Given a dimension, when initialized, then the table supports point evaluation."""
    table = q.sobol_table_init(2)
    assert q.sobol_point_with(table, 1, 2) == [0.5, 0.5]
