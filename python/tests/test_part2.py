# Copyright (c) 2026 Kevin J. Rice
"""Part 2 bindings preserve core outputs and per-call C error details."""

import struct

import pytest
import ricemath_qmc as q

# Hex bit patterns captured from one direct Rust core run, for both float types independently.
# These are binding regression expectations, not changes to the generated oracle fixtures.
CASES = [
    ("radical_inverse_exact", (0, 3), "0 1", ""),
    ("radical_inverse", (0, 3), "0", "0"),
    ("van_der_corput", (0,), "0", "0"),
    ("unit_from_u64", (0,), "0", "0"),
    ("nth_prime", (0,), "2", ""),
    ("halton_point", (0, 3), "0 0 0", "0 0 0"),
    ("scrambled_radical_inverse", (0, 3, 7), "3fed1494ed1a1872", "3f68a4a7"),
    (
        "scrambled_halton_point",
        (0, 7, 3),
        "3fd7ac6f8bc5420f 3fd53d091b5898ed 3fb5fbe6274a9b19",
        "3ebd637c 3ea9e848 3dafdf31",
    ),
    ("leaped_halton_point", (0, 7, 3), "0 0 0", "0 0 0"),
    ("permuted_radical_inverse", (0, 3, 7), "3fe7ed3f9b54b52b", "3f3f69fc"),
    (
        "permuted_halton_point",
        (0, 7, 3),
        "3fd29577159ebb7d 3fd914ba8b568f49 3fd033179113901d",
        "3e94abb8 3ec8a5d4 3e8198bc",
    ),
    (
        "owen_sobol_point",
        (0, 7, 3),
        "3f95ea80c794bf4f 3fecc7df6671ccd1 3fe8e2665e4e05a9",
        "3caf5406 3f663efb 3f471332",
    ),
    (
        "digital_shift_sobol_point",
        (0, 7, 3),
        "3feef52df4fc81d0 3fe545573058086b 3fe8101f8973e682",
        "3f77a96f 3f2a2ab9 3f4080fc",
    ),
    ("lms_sobol_point_u64", (0, 7, 3), "f7a96fa7e40e81b5 aa2ab982c0435e20 c080fc4b9f341341", ""),
    (
        "lms_sobol_point",
        (0, 7, 3),
        "3feef52df4fc81d0 3fe545573058086b 3fe8101f8973e682",
        "3f77a96f 3f2a2ab9 3f4080fc",
    ),
    ("sobol_point_u64", (0, 3), "0 0 0", ""),
    ("sobol_point", (0, 3), "0 0 0", "0 0 0"),
    ("interlaced_sobol_point_u64", (0, 2, 3), "0 0 0", ""),
    ("interlaced_sobol_point", (0, 2, 3), "0 0 0", "0 0 0"),
    ("sobol_point_u64_with", ("table", 0, 3), "0 0 0", ""),
    ("sobol_point_with", ("table", 0, 3), "0 0 0", "0 0 0"),
    (
        "sobol_points_with",
        ("table", 0, 2, 6),
        "0 0 0 3fe0000000000000 3fe0000000000000 3fe0000000000000",
        "0 0 0 3f000000 3f000000 3f000000",
    ),
    ("radical_inverse_exact", (18446744073709551615, 3), "9fd42f30c8b3719f 1fa2a1cf67b5fb863", ""),
    ("radical_inverse", (18446744073709551615, 3), "3fd4357cd4b25591", "3ea1abe6"),
    ("van_der_corput", (18446744073709551615,), "3fefffffffffffff", "3f7fffff"),
    ("unit_from_u64", (18446744073709551615,), "3fefffffffffffff", "3f7fffff"),
    ("nth_prime", (999,), "1eef", ""),
    (
        "halton_point",
        (18446744073709551615, 3),
        "3fefffffffffffff 3fd4357cd4b25591 3fc3f548142c28b0",
        "3f7fffff 3ea1abe6 3e1faa40",
    ),
    ("scrambled_radical_inverse", (18446744073709551615, 3, 7), "3feb983c97f03181", "3f5cc1e4"),
    (
        "scrambled_halton_point",
        (18446744073709551615, 7, 3),
        "3fe429c83a1d5ef8 3f91e4d66c1bef42 3fc67090c8a5d948",
        "3f214e41 3c8f26b3 3e338486",
    ),
    (
        "leaped_halton_point",
        (17, 7, 3),
        "3fedc00000000000 3fe70b96a673e280 3fee76c8b4395810",
        "3f6e0000 3f385cb5 3f73b645",
    ),
    ("permuted_radical_inverse", (18446744073709551615, 3, 7), "3feb2e6560830ea9", "3f59732b"),
    (
        "permuted_halton_point",
        (18446744073709551615, 7, 3),
        "3fe6b5447530a241 3fde305c09aa18b5 3fcea430b04f761a",
        "3f35aa23 3ef182e0 3e752185",
    ),
    (
        "owen_sobol_point",
        (18446744073709551615, 7, 3),
        "3fefeda905d8f0df 3fecc7df6671ccd1 3fc9a0735b1e9d2d",
        "3f7f6d48 3f663efb 3e4d039a",
    ),
    (
        "digital_shift_sobol_point",
        (18446744073709551615, 7, 3),
        "3fa0ad20b037e2fc 3fe545573058086b 3fd4357f12f29851",
        "3d056905 3f2a2ab9 3ea1abf8",
    ),
    (
        "lms_sobol_point_u64",
        (18446744073709551615, 7, 3),
        "10cab3dda77ae4a5 aa2ab982c0435e21 1b26421277a9d9bf",
        "",
    ),
    (
        "lms_sobol_point",
        (18446744073709551615, 7, 3),
        "3fb0cab3dda77ae4 3fe545573058086b 3fbb26421277a9d9",
        "3d86559e 3f2a2ab9 3dd93210",
    ),
    ("sobol_point_u64", (18446744073709551615, 3), "ffffffffffffffff 1 9055000055555555", ""),
    (
        "sobol_point",
        (18446744073709551615, 3),
        "3fefffffffffffff 3bf0000000000000 3fe20aa0000aaaaa",
        "3f7fffff 1f800000 3f105500",
    ),
    (
        "interlaced_sobol_point_u64",
        (18446744073709551615, 2, 3),
        "aaaaaaaaaaaaaaaa c311222200004501 d702000015159717",
        "",
    ),
    (
        "interlaced_sobol_point",
        (18446744073709551615, 2, 3),
        "3fe5555555555555 3fe8622444400008 3feae0400002a2b2",
        "3f2aaaaa 3f431122 3f570200",
    ),
    (
        "sobol_point_u64_with",
        ("table", 18446744073709551615, 3),
        "ffffffffffffffff 1 9055000055555555",
        "",
    ),
    (
        "sobol_point_with",
        ("table", 18446744073709551615, 3),
        "3fefffffffffffff 3bf0000000000000 3fe20aa0000aaaaa",
        "3f7fffff 1f800000 3f105500",
    ),
    (
        "sobol_points_with",
        ("table", 18446744073709551614, 2, 6),
        "3fdfffffffffffff 3fe0000000000000 3fb0550000555555 3fefffffffffffff 3bf0000000000000 3fe20aa0000aaaaa",
        "3effffff 3f000000 3d82a800 3f7fffff 1f800000 3f105500",
    ),
]


@pytest.mark.parametrize(("name", "args", "double", "single"), CASES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits(name: str, args: tuple, double: str, single: str, suffix: str) -> None:
    """Given valid inputs, when called, then return the captured Rust bits."""
    if suffix and not single:
        return  # Integer and exact exports have no f32 twin in the C API.
    if args[0] == "table":
        args = (q.sobol_table_init(3), *args[1:])
    result = getattr(q, name + suffix)(*args)
    values = list(result) if isinstance(result, (tuple, list)) else [result]
    expected = [int(v, 16) for v in (single if suffix else double).split()]
    if single:
        real, uint = ("<f", "<I") if suffix else ("<d", "<Q")
        values = [struct.unpack(uint, struct.pack(real, v))[0] for v in values]
    assert values == expected


ERRORS = [
    ("radical_inverse", (1, 1), 513, "base", "must be at least 2", 1),
    ("nth_prime", (1000,), 257, "j", "must be below MAX_DIMENSION", 0),
    (
        "scrambled_radical_inverse",
        (1, 4, 7),
        513,
        "base",
        "must be one of the first 1000 primes",
        1,
    ),
    ("owen_sobol_point", (1, 7, 0), 769, "out", "dimension must be 1 to MAX_DIMENSION", 2),
    (
        "interlaced_sobol_point",
        (1, 0, 3),
        513,
        "alpha",
        "the interlacing factor must be 1 to 4",
        1,
    ),
]


@pytest.mark.parametrize(("name", "args", "status", "field", "reason", "position"), ERRORS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_details(
    name: str,
    args: tuple,
    status: int,
    field: str,
    reason: str,
    position: int,
    suffix: str,
) -> None:
    """Given invalid inputs, when called, then preserve the C class, status and details."""
    if name == "nth_prime" and suffix:
        return
    with pytest.raises(q.InvalidInputError) as raised:
        getattr(q, name + suffix)(*args)
    error = raised.value
    assert (error.status, error.name, error.reason, error.position) == (
        status,
        field,
        reason,
        position,
    )
    assert error.kind == q.Kind.INVALID_INPUT
    assert error.kind_name == "invalid_input"
    assert error.expected is None
    assert error.found is None


@pytest.mark.parametrize("dim", [1, 64])
def test_table_capacity(dim: int) -> None:
    """Given boundary dimensions, when initialized, then table and legacy points agree."""
    table = q.sobol_table_init(dim)
    assert isinstance(table, q.SobolTable)
    assert q.sobol_point_u64_with(table, 17, dim) == q.sobol_point_u64(17, dim)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_batch_length_error(suffix: str) -> None:
    """Given a short batch buffer, when called, then report C length details per call."""
    table = q.sobol_table_init(3)
    with pytest.raises(q.LengthMismatchError) as raised:
        getattr(q, "sobol_points_with" + suffix)(table, 0, 2, 5)
    error = raised.value
    assert (error.status, error.name, error.reason, error.position) == (1026, "out", "", 3)
    assert (error.expected, error.found) == (6, 5)
    assert getattr(q, "sobol_points_with" + suffix)(table, 0, 0, 0) == []
