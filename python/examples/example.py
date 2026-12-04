# Copyright (c) 2026 Kevin J. Rice
"""Print the same lines as capi/examples/example.c."""

import sys

import ricemath_qmc as q

# Significant digits of printf %.17g and %.9g in capi/examples/example.c.
_F64_DIGITS = 17
_F32_DIGITS = 9


def show(value: float, digits: int) -> str:
    """Format one float with the significant digits of printf %g."""
    return format(value, f".{digits}g")


def emit(text: str) -> None:
    """Write one line to standard output."""
    sys.stdout.write(text)
    sys.stdout.write("\n")


def main() -> None:
    """Run the calls of the C example and print their results."""
    for index in (1, 2, 3):
        emit(f"van_der_corput({index}) = {show(q.van_der_corput(index), _F64_DIGITS)}")
    numerator, denominator = q.radical_inverse_exact(5, 3)
    emit(f"radical_inverse_exact(5, 3) = {numerator}/{denominator}")
    point = q.halton_point(5, 3)
    emit("halton_point(5) = " + " ".join(show(value, _F64_DIGITS) for value in point))
    narrow = q.halton_point_f32(5, 3)
    emit("halton_point_f32(5) = " + " ".join(show(value, _F32_DIGITS) for value in narrow))
    table = q.sobol_table_init(3)
    points = q.sobol_points_with(table, 0, 4, 12)
    for index in range(4):
        coords = points[3 * index : 3 * index + 3]
        rendered = " ".join(show(value, _F64_DIGITS) for value in coords)
        emit(f"sobol_point({index}) = {rendered}")
    discrepancy = q.l2_star_discrepancy_squared(points, 3)
    emit(f"l2_star_discrepancy_squared = {show(discrepancy, _F64_DIGITS)}")
    lattice = q.lattice_point(3, 89, (1, 55), 2)
    emit("lattice_point(3, 89) = " + " ".join(show(value, _F64_DIGITS) for value in lattice))
    try:
        q.radical_inverse(5, 1)
    except q.QmcError as error:
        emit(
            f"radical_inverse(5, 1): code={error.status} kind={error.kind} "
            f"position={error.position} name={error.kind_name}",
        )
        emit(f"field={error.name}")
        code = error.status
    else:
        code = 0
    sys.exit(0 if code == 1 + 256 * 2 else 1)


if __name__ == "__main__":
    main()
