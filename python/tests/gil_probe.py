# Copyright (c) 2026 Kevin J. Rice
"""A fresh process checks that importing pyrmathqmc leaves the GIL off."""

import importlib
import sys


def check() -> None:
    """Fail when the GIL is on after the import and was off before it."""
    enabled = getattr(sys, "_is_gil_enabled", None)
    if enabled is None or enabled():
        return
    importlib.import_module("pyrmathqmc")
    if enabled():
        message = "importing pyrmathqmc turned the GIL on"
        raise SystemExit(message)
