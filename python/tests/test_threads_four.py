# Copyright (c) 2026 Kevin J. Rice
"""Four threads run the replay rows with the same bits as one thread; the import keeps the GIL off."""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
import pyrmathqmc as q
from test_replay import decode_line, function_names
from test_threads import _outcome, _selected_lines, _suffix

_WORKERS = 4


def test_four_threads_match_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the bits of the serial run."""
    path = os.environ.get("RICEMATH_QMC_RESULTS")
    assert path, "RICEMATH_QMC_RESULTS must name the Rust core fixture_results.tsv"
    names = function_names()
    rows = [decode_line(line, names) for line in _selected_lines(path, names)]
    rows = [row for row in rows if hasattr(q, row.name + _suffix(row))]
    assert rows
    serial = [_outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=_WORKERS) as pool:
        parallel = list(pool.map(_outcome, rows))
    assert parallel == serial


def test_import_keeps_gil_off() -> None:
    """Given a GIL that is off before the import, when the package is imported, then it stays off."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        pytest.skip("this Python is not a free-threaded build with the GIL off")
    code = (
        "import sys; assert not sys._is_gil_enabled(); "
        "import pyrmathqmc; assert not sys._is_gil_enabled()"
    )
    subprocess.run([sys.executable, "-c", code], check=True)
