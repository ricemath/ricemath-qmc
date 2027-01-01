# Copyright (c) 2026 Kevin J. Rice
"""Type-directed number forms preserve plain calls and reject lossy inputs."""

from fractions import Fraction

import pyrmathqmc as q
import pytest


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
