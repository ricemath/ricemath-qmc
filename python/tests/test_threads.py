# Copyright (c) 2026 Kevin J. Rice
"""Concurrent calls match a serial run of the same R-line arguments."""

import inspect
import os
import struct
import time
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import ricemath_qmc as q
from test_replay import (
    CALLS,
    Row,
    call_arguments,
    decode_line,
    float_bits,
    function_names,
)

# CBC and the 2-d star discrepancy cannot repeat every R row inside 20 s.
_SLOW = frozenset({"cbc_generator", "star_discrepancy_2d"})
_SLOW_CAP = 32
_REPEATS = 4
_WORKERS = 8
_LIMIT_S = 20


def _suffix(row: Row) -> str:
    """Return the f32 suffix the package uses for this row."""
    output = CALLS[row.name][3]
    if row.name == "nth_prime":
        return ""
    if row.precision == "f32" and output in {"float", "cbc"}:
        return "_f32"
    return ""


def _value_bits(result: object, output: str) -> tuple[int, ...]:
    """Encode one success the way the fixture replay compares bits."""
    if output == "fraction":
        assert isinstance(result, tuple)
        return tuple(
            part for value in result for part in (int(value) & ((1 << 64) - 1), int(value) >> 64)
        )
    if output == "cbc":
        assert isinstance(result, q.CbcGenerator)
        return (*result.generator, float_bits(result.criterion))
    values = tuple(result) if isinstance(result, list | tuple) else (result,)
    bits: list[int] = []
    for value in values:
        assert isinstance(value, int | float)
        bits.append(float_bits(value) if output == "float" else int(value))
    return tuple(bits)


def _outcome(row: Row) -> tuple[object, ...]:
    """Return bits, or the error class, status and name, of one call."""
    output = CALLS[row.name][3]
    function = getattr(q, row.name + _suffix(row))
    try:
        result = function(*call_arguments(row))
    except q.QmcError as error:
        return (type(error), error.status, error.name)
    return _value_bits(result, output)


def _is_error(item: tuple[object, ...]) -> bool:
    """Report whether an outcome is an error class, status and name."""
    return len(item) == 3 and isinstance(item[0], type)


def _spaced(lines: list[str], cap: int) -> list[str]:
    """Return up to `cap` lines spread from the first to the last."""
    count = len(lines)
    if count <= cap:
        return lines
    indexes = {round(i * (count - 1) / (cap - 1)) for i in range(cap)}
    return [lines[index] for index in sorted(indexes)]


def _selected_lines(path: str, names: list[str]) -> list[str]:
    """Pick every distinct cheap call, every error, and spaced rows of slow calls."""
    successes: dict[tuple[str, str], list[str]] = defaultdict(list)
    seen: set[tuple[str, str, str]] = set()
    errors: list[str] = []
    error_seen: set[tuple[str, str, str]] = set()
    with Path(path).open(encoding="utf-8") as stream:
        for line in stream:
            if not line.startswith("R\t"):
                continue
            parts = line.rstrip("\n").split("\t")
            precision, number, arguments, status = parts[1], parts[2], parts[4], parts[6]
            key = (precision, number, arguments)
            if status != "0":
                if key not in error_seen:
                    error_seen.add(key)
                    errors.append(line)
                continue
            if key in seen:
                continue
            seen.add(key)
            successes[(precision, names[int(number)])].append(line)
    chosen = errors.copy()
    for (_precision, name), lines in successes.items():
        chosen.extend(_spaced(lines, _SLOW_CAP) if name in _SLOW else lines)
    return chosen


def _repeat(item: tuple[Row, tuple[object, ...]]) -> None:
    """Repeat one call four times and require the serial outcome."""
    row, expected = item
    for _ in range(_REPEATS):
        assert _outcome(row) == expected, row.label


def _table_outcome(dim: int) -> tuple[object, ...]:
    """Return initialized table words, or the error class, status and name."""
    try:
        table = q.sobol_table_init(dim)
    except q.QmcError as error:
        return (type(error), error.status, error.name)
    return tuple(table.storage)


def _repeat_table(item: tuple[int, tuple[object, ...]]) -> None:
    """Initialize independent tables four times and require the serial outcome."""
    dim, expected = item
    for _ in range(_REPEATS):
        assert _table_outcome(dim) == expected, dim


def test_threads_match_serial_bits() -> None:
    """Given 8 threads that run every function 4 times, then results match the serial run."""
    path = os.environ.get("RICEMATH_QMC_RESULTS")
    assert path, "RICEMATH_QMC_RESULTS must name the Rust core fixture_results.tsv"
    names = function_names()
    rows = [decode_line(line, names) for line in _selected_lines(path, names)]
    rows = [row for row in rows if hasattr(q, row.name + _suffix(row))]
    called = {row.name + _suffix(row) for row in rows}
    exported = {name for name in vars(q)["__all__"] if inspect.isfunction(getattr(q, name))}
    # Table initialization has no standalone R record. Use the dimensions from
    # cached-table calls, plus both invalid boundaries, with independent storage.
    dimensions = sorted(
        {
            int(struct.unpack("<d", struct.pack("<Q", row.arguments[0]))[0])
            for row in rows
            if CALLS[row.name][2] == "table"
        }
        | {0, 1, 64, 65}
    )
    assert exported <= called | {"sobol_table_init"}
    started = time.monotonic()
    serial = [_outcome(row) for row in rows]
    tables = [_table_outcome(dim) for dim in dimensions]
    assert any(_is_error(item) for item in serial)
    assert any(not _is_error(item) for item in serial)
    # The C library has no state. Each call makes its own detail struct.
    # ctypes releases the interpreter lock during the C call.
    with ThreadPoolExecutor(max_workers=_WORKERS) as pool:
        list(pool.map(_repeat, zip(rows, serial, strict=True)))
        list(pool.map(_repeat_table, zip(dimensions, tables, strict=True)))
    elapsed = time.monotonic() - started
    assert elapsed < _LIMIT_S, elapsed
