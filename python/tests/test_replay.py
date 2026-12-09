# Copyright (c) 2026 Kevin J. Rice
"""Replay the Rust core's wire rows through the public Python package, without tolerances."""

import os
import re
import struct
from collections.abc import Callable, Generator
from dataclasses import dataclass, replace
from functools import lru_cache
from pathlib import Path

import pyrmathqmc as q

ROOT = Path(__file__).resolve().parents[2]
# These two catalog functions have no public export in the planned Python surface.
OMITTED = {"hammersley_point", "halton_points"}
# name: (raw u64 positions, numeric integer positions, argument layout, output layout).
# Generator tails also hold raw u64 slots; all other tail slots hold f64 values.
CALLS = {
    "radical_inverse": ((0,), (1,), "direct", "float"),
    "van_der_corput": ((0,), (), "direct", "float"),
    "unit_from_u64": ((0,), (), "direct", "float"),
    "owen_van_der_corput": ((0, 1), (), "direct", "float"),
    "nth_prime": ((), (0,), "direct", "float"),
    "mix64": ((0,), (), "direct", "integer"),
    "dimension_seed": ((0,), (1,), "direct", "integer"),
    "owen_scramble_u64": ((0, 1), (), "direct", "integer"),
    "halton_point": ((0,), (1,), "direct", "float"),
    "scrambled_radical_inverse": ((0, 2), (1,), "direct", "float"),
    "scrambled_halton_point": ((0, 1), (2,), "direct", "float"),
    "leaped_halton_point": ((0, 1), (2,), "direct", "float"),
    "owen_sobol_point": ((0, 1), (2,), "direct", "float"),
    "hammersley_point": ((0, 1), (2,), "direct", "float"),
    "halton_points": ((0,), (1, 2), "direct", "float"),
    "korobov_generator": ((0, 1), (2,), "direct", "integer"),
    "lattice_point": ((0, 1), (2,), "generator", "float"),
    "shifted_lattice_point": ((0, 1), (2, 3), "shifted", "float"),
    "sobol_point": ((0,), (1,), "direct", "float"),
    "sobol_point_u64": ((0,), (1,), "direct", "integer"),
    "sobol_point_u64_with": ((1,), (0, 2), "table", "integer"),
    "sobol_point_with": ((1,), (0, 2), "table", "float"),
    "sobol_points_with": ((1,), (0, 2, 3), "table", "float"),
    "l2_star_discrepancy_squared": ((), (0,), "points", "float"),
    "centered_discrepancy_squared": ((), (0,), "points", "float"),
    "wrap_around_discrepancy_squared": ((), (0,), "points", "float"),
    "mixture_discrepancy_squared": ((), (0,), "points", "float"),
    "symmetric_discrepancy_squared": ((), (0,), "points", "float"),
    "unanchored_discrepancy_squared": ((), (0,), "points", "float"),
    "weighted_l2_star_discrepancy_squared": ((), (0, 1), "weighted", "float"),
    "weighted_centered_discrepancy_squared": ((), (0, 1), "weighted", "float"),
    "star_discrepancy_1d": ((), (0,), "points", "float"),
    "star_discrepancy_2d": ((), (0,), "points", "float"),
    "cbc_generator": ((0,), (1, 2), "cbc", "cbc"),
    "lattice_criterion": ((0,), (1,), "criterion", "float"),
    "embedded_lattice_point": ((0,), (1, 2), "generator", "float"),
    "radical_inverse_exact": ((0,), (1,), "direct", "fraction"),
    "embedded_lattice_point_u64": ((0,), (1, 2), "generator", "integer"),
    "permuted_radical_inverse": ((0, 2), (1,), "direct", "float"),
    "permuted_halton_point": ((0, 1), (2,), "direct", "float"),
    "digital_shift_sobol_point": ((0, 1), (2,), "direct", "float"),
    "lms_sobol_point_u64": ((0, 1), (2,), "direct", "integer"),
    "lms_sobol_point": ((0, 1), (2,), "direct", "float"),
    "interlaced_sobol_point_u64": ((0,), (1, 2), "direct", "integer"),
    "interlaced_sobol_point": ((0,), (1, 2), "direct", "float"),
}


def function_names() -> list[str]:
    """Read the authoritative numbered function catalog, without duplicating its order."""
    source = (ROOT / "wasm" / "src" / "lib.rs").read_text(encoding="utf-8")
    catalog = source.split("names! {", 1)[1].split("}", 1)[0]
    return re.findall(r'c"([a-z0-9_]+)";', catalog)


@lru_cache(maxsize=64)
def slots(encoded: str) -> tuple[int, ...]:
    """Decode wire slots as integers so u64 values never pass through a float."""
    if encoded == "-":
        return ()
    parts = encoded.split(",")
    assert all(re.fullmatch(r"[0-9a-f]{16}", part) for part in parts), encoded
    return tuple(int(part, 16) for part in parts)


@dataclass(frozen=True)
class Row:
    """One core call, with its expected status, output bits and detail field."""

    precision: str
    name: str
    label: str
    arguments: tuple[int, ...]
    results: tuple[int, ...]
    status: int
    field: str


def decode_line(line: str, names: list[str]) -> Row:
    """Decode one R record for replay or the later concurrent-call tests."""
    fields = line.rstrip("\n").split("\t")
    assert len(fields) == 8, line
    marker, precision, number, label, arguments, results, status, field = fields
    assert marker == "R", line
    assert precision in {"f32", "f64"}, line
    index = int(number)
    assert 0 <= index < len(names), line
    return Row(precision, names[index], label, slots(arguments), slots(results), int(status), field)


def replay_rows(path: str | None = None) -> Generator[Row, None, None]:
    """Read all records and require a final END matching the number of R records."""
    path = path or os.environ.get("RICEMATH_QMC_RESULTS")
    assert path, "RICEMATH_QMC_RESULTS must name the Rust core fixture_results.tsv"
    names = function_names()
    count = 0
    end = None
    with Path(path).open(encoding="utf-8") as stream:
        for line in stream:
            assert end is None, "data after END"
            if line.startswith("END "):
                assert re.fullmatch(r"END [0-9]+\n?", line), line
                end = int(line[4:])
            else:
                row = decode_line(line, names)
                count += 1
                yield row
    assert count > 0, "no R records"
    assert end == count, f"R count {count} differs from END {end}"


def float_bits(value: float) -> int:
    """Encode a float as f64 bits, including an f32 result promoted to f64."""
    return struct.unpack("<Q", struct.pack("<d", value))[0]


@lru_cache(maxsize=64)
def sobol_table(dim: int) -> q.SobolTable:
    """Reuse read-only tables; every point record still calls its public point function."""
    return q.sobol_table_init(dim)


def call_arguments(row: Row) -> list:
    """Translate the wire layout to the public package's argument layout."""
    raw, numeric, layout, _ = CALLS[row.name]
    bits = row.arguments
    args = [
        value if i in raw else struct.unpack("<d", struct.pack("<Q", value))[0]
        for i, value in enumerate(bits)
    ]
    for i in numeric:
        assert args[i] == int(args[i]), f"noninteger slot {i}: {row.label}"
        args[i] = int(args[i])
    if layout == "generator":
        args = [*args[:2], list(bits[3:]), args[2]]
    elif layout == "shifted":
        stop = 4 + int(args[3])
        args = [*args[:2], list(bits[4:stop]), args[stop:], args[2]]
    elif layout == "criterion":
        stop = 2 + int(args[1])
        args = [args[0], list(bits[2:stop]), args[stop:]]
    elif layout == "points":
        args = [args[1:], args[0]]
    elif layout == "weighted":
        stop = 2 + int(args[1])
        args = [args[2:stop], args[0], args[stop:]]
    elif layout == "cbc":
        args = [args[0], args[3:], args[1], args[2]]
    elif layout == "table":
        args = [sobol_table(args[0]), *args[1:]]
    else:
        assert layout == "direct", layout
    return args


def compare_call(row: Row, cache: dict | None = None) -> str | None:
    """Call the package once; return a diagnostic only when the row differs."""
    output = CALLS[row.name][3]
    suffix = "_f32" if row.precision == "f32" and output in {"float", "cbc"} else ""
    # nth_prime is a numeric wire result but has no f32 twin.
    if row.name == "nth_prime":
        suffix = ""
    function = getattr(q, row.name + suffix, None)
    if function is None:
        return f"{row.label} {row.precision}: package function {row.name + suffix} is missing"
    key = (row.precision, row.name, row.arguments)
    if cache is not None and key in cache:
        actual = cache[key]
    else:
        actual = call_result(row, function, output)
        if cache is not None and actual[0] == 0:
            cache[key] = actual
    expected = (row.status, row.results, row.field)
    if actual != expected:
        return f"{row.label} {row.precision} {row.name}: got {actual}, expected {expected}"
    return None


def call_result(row: Row, function: Callable, output: str) -> tuple:
    """Return the wire outcome of one package call, including expected core failures."""
    saved = []
    try:
        arguments = call_arguments(row)
        saved = [(arg, arg.copy()) for arg in arguments if isinstance(arg, list)]
        result = function(*arguments)
    except q.QmcError as error:
        assert all(arg == original for arg, original in saved), "failed call changed inputs"
        actual = error_result(error)
    else:
        if output == "fraction":
            values = tuple(part for v in result for part in (v & ((1 << 64) - 1), v >> 64))
        elif output == "cbc":
            values = (*result.generator, float_bits(result.criterion))
        else:
            values = tuple(result) if isinstance(result, (list, tuple)) else (result,)
            if output == "float":
                values = tuple(float_bits(v) for v in values)
        actual = (0, values, "-")
    return actual


def error_result(error: q.QmcError) -> tuple:
    """Check the public exception kind and encode its observable wire fields."""
    if error.status & 255 == 1:
        assert isinstance(error, q.InvalidInputError)
    elif error.status & 255 == 2:
        assert isinstance(error, q.LengthMismatchError)
    return error.status, (), error.name


def test_fixture_rows_replay() -> None:
    """Given core records, when replayed, then every call has equal bits and error details."""
    expected_backend = os.environ.get("RICEMATH_QMC_EXPECT_BACKEND")
    assert expected_backend in {None, q.BACKEND}, (expected_backend, q.BACKEND)
    differences = []
    count = 0
    source = None
    cache = {}
    for row in replay_rows():
        file = row.label.split(":", 1)[0]
        if file != source:
            cache.clear()
            source = file
        # Like the JavaScript replay, reuse successful identical calls within each source file.
        # Errors always call the package again so a prior error cannot hide stale detail fields.
        if row.name in OMITTED:
            continue
        difference = compare_call(row, cache)
        count += 1
        if difference is not None and len(differences) < 10:
            differences.append(difference)
    assert not differences, (
        f"{count} fixture rows checked; first ten replay differences:\n" + "\n".join(differences)
    )
    print(f"Python replay ({q.BACKEND}): {count} fixture rows with equal bits (f64 and f32)")


def test_every_function_covered() -> None:
    """Given the file, when counted, then END agrees and every catalog function is covered."""
    names = function_names()
    assert set(names) == set(CALLS), "replay table differs from the core function catalog"
    seen = {row.name for row in replay_rows()}
    assert seen == set(names), f"functions without replay rows: {set(names) - seen}"


def test_comparison_rejects_changed_expectations() -> None:
    """Given a valid record, when bits, status or field change, then comparison rejects it."""
    records = replay_rows()
    try:
        row = next(records)
    finally:
        records.close()
    assert row.status == 0, "first replay row must succeed"
    assert row.results, "first replay row must return a value"
    assert compare_call(row) is None
    changed = (row.results[0] ^ 1, *row.results[1:])
    assert compare_call(replace(row, results=changed)) is not None
    assert compare_call(replace(row, status=1)) is not None
    assert compare_call(replace(row, field="changed")) is not None


def test_fresh_native_agreement() -> None:
    """Given 100 fresh inputs, when all exports run, then native bits and fields match."""
    path = os.environ["RICEMATH_QMC_FRESH_RESULTS"]
    seen = {}
    bad = 0
    for row in replay_rows(path):
        if row.name in OMITTED:
            continue
        assert compare_call(row) is None, row
        if row.status:
            bad += 1
        else:
            seen.setdefault((row.precision, row.name), set()).add(row.arguments)
    assert len(seen) == 86
    assert all(len(labels) == 100 for labels in seen.values())
    assert all(not hasattr(q, name + suffix) for name in OMITTED for suffix in ("", "_f32"))
    assert bad == 20


if __name__ == "__main__":
    test_fixture_rows_replay()
    test_every_function_covered()
    test_comparison_rejects_changed_expectations()
    test_fresh_native_agreement()
