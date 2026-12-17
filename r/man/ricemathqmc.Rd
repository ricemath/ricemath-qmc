\name{ricemathqmc}
\docType{package}
\alias{ricemathqmc}\alias{qmc_version}\alias{qmc_radical_inverse}
\alias{qmc_van_der_corput}\alias{qmc_unit_from_u64}\alias{qmc_radical_inverse_exact}
\alias{qmc_nth_prime}\alias{qmc_mix64}\alias{qmc_dimension_seed}
\alias{qmc_owen_scramble_u64}\alias{qmc_owen_van_der_corput}\alias{qmc_scrambled_radical_inverse}
\alias{qmc_permuted_radical_inverse}\alias{qmc_halton_point}\alias{qmc_halton_points}
\alias{qmc_scrambled_halton_point}\alias{qmc_permuted_halton_point}\alias{qmc_leaped_halton_point}
\alias{qmc_hammersley_point}\alias{qmc_sobol_point}\alias{qmc_sobol_point_u64}
\alias{qmc_owen_sobol_point}\alias{qmc_digital_shift_sobol_point}\alias{qmc_lms_sobol_point}
\alias{qmc_lms_sobol_point_u64}\alias{qmc_interlaced_sobol_point}\alias{qmc_interlaced_sobol_point_u64}
\alias{qmc_sobol_table}\alias{qmc_sobol_point_with}\alias{qmc_sobol_point_u64_with}
\alias{qmc_sobol_points_with}\alias{qmc_korobov_generator}\alias{qmc_lattice_point}
\alias{qmc_shifted_lattice_point}\alias{qmc_cbc_generator}\alias{qmc_lattice_criterion}
\alias{qmc_embedded_lattice_point}\alias{qmc_embedded_lattice_point_u64}\alias{qmc_l2_star_discrepancy_squared}
\alias{qmc_centered_discrepancy_squared}\alias{qmc_wrap_around_discrepancy_squared}\alias{qmc_mixture_discrepancy_squared}
\alias{qmc_symmetric_discrepancy_squared}\alias{qmc_unanchored_discrepancy_squared}\alias{qmc_weighted_l2_star_discrepancy_squared}
\alias{qmc_weighted_centered_discrepancy_squared}\alias{qmc_star_discrepancy_1d}\alias{qmc_star_discrepancy_2d}
\title{Quasi-Monte Carlo points and discrepancy}
\description{
Quasi-random points, scrambling, lattice rules and discrepancy measures.
See the README of the package for the inputs and the result of each function.
}
\details{
A 64-bit whole number is a number up to 2^53 or a character string.
A rejected input raises an error of class \code{qmc_error}.
}
\examples{
qmc_halton_points(0, 2, 4)
}
