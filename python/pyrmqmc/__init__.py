# Copyright (c) 2026 Kevin J. Rice
"""ricemath_qmc: ctypes bindings over the C library of the QMC crate."""

from . import _functions
from ._errors import (
    InvalidInputError,
    Kind,
    LengthMismatchError,
    NullPointerError,
    PanicError,
    QmcError,
    UnknownError,
)
from ._functions import CbcGenerator
from ._native import LibraryNotFoundError, SobolTable

cbc_generator = _functions.FUNCTIONS["cbc_generator"]
cbc_generator_f32 = _functions.FUNCTIONS["cbc_generator_f32"]
centered_discrepancy_squared = _functions.FUNCTIONS["centered_discrepancy_squared"]
centered_discrepancy_squared_f32 = _functions.FUNCTIONS["centered_discrepancy_squared_f32"]
digital_shift_sobol_point = _functions.FUNCTIONS["digital_shift_sobol_point"]
digital_shift_sobol_point_f32 = _functions.FUNCTIONS["digital_shift_sobol_point_f32"]
dimension_seed = _functions.FUNCTIONS["dimension_seed"]
embedded_lattice_point = _functions.FUNCTIONS["embedded_lattice_point"]
embedded_lattice_point_f32 = _functions.FUNCTIONS["embedded_lattice_point_f32"]
embedded_lattice_point_u64 = _functions.FUNCTIONS["embedded_lattice_point_u64"]
halton_point = _functions.FUNCTIONS["halton_point"]
halton_point_f32 = _functions.FUNCTIONS["halton_point_f32"]
interlaced_sobol_point = _functions.FUNCTIONS["interlaced_sobol_point"]
interlaced_sobol_point_f32 = _functions.FUNCTIONS["interlaced_sobol_point_f32"]
interlaced_sobol_point_u64 = _functions.FUNCTIONS["interlaced_sobol_point_u64"]
korobov_generator = _functions.FUNCTIONS["korobov_generator"]
l2_star_discrepancy_squared = _functions.FUNCTIONS["l2_star_discrepancy_squared"]
l2_star_discrepancy_squared_f32 = _functions.FUNCTIONS["l2_star_discrepancy_squared_f32"]
lattice_criterion = _functions.FUNCTIONS["lattice_criterion"]
lattice_criterion_f32 = _functions.FUNCTIONS["lattice_criterion_f32"]
lattice_point = _functions.FUNCTIONS["lattice_point"]
lattice_point_f32 = _functions.FUNCTIONS["lattice_point_f32"]
leaped_halton_point = _functions.FUNCTIONS["leaped_halton_point"]
leaped_halton_point_f32 = _functions.FUNCTIONS["leaped_halton_point_f32"]
lms_sobol_point = _functions.FUNCTIONS["lms_sobol_point"]
lms_sobol_point_f32 = _functions.FUNCTIONS["lms_sobol_point_f32"]
lms_sobol_point_u64 = _functions.FUNCTIONS["lms_sobol_point_u64"]
mix64 = _functions.FUNCTIONS["mix64"]
mixture_discrepancy_squared = _functions.FUNCTIONS["mixture_discrepancy_squared"]
mixture_discrepancy_squared_f32 = _functions.FUNCTIONS["mixture_discrepancy_squared_f32"]
nth_prime = _functions.FUNCTIONS["nth_prime"]
owen_scramble_u64 = _functions.FUNCTIONS["owen_scramble_u64"]
owen_sobol_point = _functions.FUNCTIONS["owen_sobol_point"]
owen_sobol_point_f32 = _functions.FUNCTIONS["owen_sobol_point_f32"]
owen_van_der_corput = _functions.FUNCTIONS["owen_van_der_corput"]
owen_van_der_corput_f32 = _functions.FUNCTIONS["owen_van_der_corput_f32"]
permuted_halton_point = _functions.FUNCTIONS["permuted_halton_point"]
permuted_halton_point_f32 = _functions.FUNCTIONS["permuted_halton_point_f32"]
permuted_radical_inverse = _functions.FUNCTIONS["permuted_radical_inverse"]
permuted_radical_inverse_f32 = _functions.FUNCTIONS["permuted_radical_inverse_f32"]
radical_inverse = _functions.FUNCTIONS["radical_inverse"]
radical_inverse_exact = _functions.FUNCTIONS["radical_inverse_exact"]
radical_inverse_f32 = _functions.FUNCTIONS["radical_inverse_f32"]
scrambled_halton_point = _functions.FUNCTIONS["scrambled_halton_point"]
scrambled_halton_point_f32 = _functions.FUNCTIONS["scrambled_halton_point_f32"]
scrambled_radical_inverse = _functions.FUNCTIONS["scrambled_radical_inverse"]
scrambled_radical_inverse_f32 = _functions.FUNCTIONS["scrambled_radical_inverse_f32"]
shifted_lattice_point = _functions.FUNCTIONS["shifted_lattice_point"]
shifted_lattice_point_f32 = _functions.FUNCTIONS["shifted_lattice_point_f32"]
sobol_point = _functions.FUNCTIONS["sobol_point"]
sobol_point_f32 = _functions.FUNCTIONS["sobol_point_f32"]
sobol_point_u64 = _functions.FUNCTIONS["sobol_point_u64"]
sobol_point_u64_with = _functions.FUNCTIONS["sobol_point_u64_with"]
sobol_point_with = _functions.FUNCTIONS["sobol_point_with"]
sobol_point_with_f32 = _functions.FUNCTIONS["sobol_point_with_f32"]
sobol_points_with = _functions.FUNCTIONS["sobol_points_with"]
sobol_points_with_f32 = _functions.FUNCTIONS["sobol_points_with_f32"]
sobol_table_init = _functions.FUNCTIONS["sobol_table_init"]
star_discrepancy_1d = _functions.FUNCTIONS["star_discrepancy_1d"]
star_discrepancy_1d_f32 = _functions.FUNCTIONS["star_discrepancy_1d_f32"]
star_discrepancy_2d = _functions.FUNCTIONS["star_discrepancy_2d"]
star_discrepancy_2d_f32 = _functions.FUNCTIONS["star_discrepancy_2d_f32"]
symmetric_discrepancy_squared = _functions.FUNCTIONS["symmetric_discrepancy_squared"]
symmetric_discrepancy_squared_f32 = _functions.FUNCTIONS["symmetric_discrepancy_squared_f32"]
unanchored_discrepancy_squared = _functions.FUNCTIONS["unanchored_discrepancy_squared"]
unanchored_discrepancy_squared_f32 = _functions.FUNCTIONS["unanchored_discrepancy_squared_f32"]
unit_from_u64 = _functions.FUNCTIONS["unit_from_u64"]
unit_from_u64_f32 = _functions.FUNCTIONS["unit_from_u64_f32"]
van_der_corput = _functions.FUNCTIONS["van_der_corput"]
van_der_corput_f32 = _functions.FUNCTIONS["van_der_corput_f32"]
weighted_centered_discrepancy_squared = _functions.FUNCTIONS[
    "weighted_centered_discrepancy_squared"
]
weighted_centered_discrepancy_squared_f32 = _functions.FUNCTIONS[
    "weighted_centered_discrepancy_squared_f32"
]
weighted_l2_star_discrepancy_squared = _functions.FUNCTIONS["weighted_l2_star_discrepancy_squared"]
weighted_l2_star_discrepancy_squared_f32 = _functions.FUNCTIONS[
    "weighted_l2_star_discrepancy_squared_f32"
]
wrap_around_discrepancy_squared = _functions.FUNCTIONS["wrap_around_discrepancy_squared"]
wrap_around_discrepancy_squared_f32 = _functions.FUNCTIONS["wrap_around_discrepancy_squared_f32"]
__version__ = _functions.VERSION
__all__ = [
    "CbcGenerator",
    "InvalidInputError",
    "Kind",
    "LengthMismatchError",
    "LibraryNotFoundError",
    "NullPointerError",
    "PanicError",
    "QmcError",
    "SobolTable",
    "UnknownError",
    "cbc_generator",
    "cbc_generator_f32",
    "centered_discrepancy_squared",
    "centered_discrepancy_squared_f32",
    "digital_shift_sobol_point",
    "digital_shift_sobol_point_f32",
    "dimension_seed",
    "embedded_lattice_point",
    "embedded_lattice_point_f32",
    "embedded_lattice_point_u64",
    "halton_point",
    "halton_point_f32",
    "interlaced_sobol_point",
    "interlaced_sobol_point_f32",
    "interlaced_sobol_point_u64",
    "korobov_generator",
    "l2_star_discrepancy_squared",
    "l2_star_discrepancy_squared_f32",
    "lattice_criterion",
    "lattice_criterion_f32",
    "lattice_point",
    "lattice_point_f32",
    "leaped_halton_point",
    "leaped_halton_point_f32",
    "lms_sobol_point",
    "lms_sobol_point_f32",
    "lms_sobol_point_u64",
    "mix64",
    "mixture_discrepancy_squared",
    "mixture_discrepancy_squared_f32",
    "nth_prime",
    "owen_scramble_u64",
    "owen_sobol_point",
    "owen_sobol_point_f32",
    "owen_van_der_corput",
    "owen_van_der_corput_f32",
    "permuted_halton_point",
    "permuted_halton_point_f32",
    "permuted_radical_inverse",
    "permuted_radical_inverse_f32",
    "radical_inverse",
    "radical_inverse_exact",
    "radical_inverse_f32",
    "scrambled_halton_point",
    "scrambled_halton_point_f32",
    "scrambled_radical_inverse",
    "scrambled_radical_inverse_f32",
    "shifted_lattice_point",
    "shifted_lattice_point_f32",
    "sobol_point",
    "sobol_point_f32",
    "sobol_point_u64",
    "sobol_point_u64_with",
    "sobol_point_with",
    "sobol_point_with_f32",
    "sobol_points_with",
    "sobol_points_with_f32",
    "sobol_table_init",
    "star_discrepancy_1d",
    "star_discrepancy_1d_f32",
    "star_discrepancy_2d",
    "star_discrepancy_2d_f32",
    "symmetric_discrepancy_squared",
    "symmetric_discrepancy_squared_f32",
    "unanchored_discrepancy_squared",
    "unanchored_discrepancy_squared_f32",
    "unit_from_u64",
    "unit_from_u64_f32",
    "van_der_corput",
    "van_der_corput_f32",
    "weighted_centered_discrepancy_squared",
    "weighted_centered_discrepancy_squared_f32",
    "weighted_l2_star_discrepancy_squared",
    "weighted_l2_star_discrepancy_squared_f32",
    "wrap_around_discrepancy_squared",
    "wrap_around_discrepancy_squared_f32",
]
