\name{ricemathqmc}
\docType{package}
\alias{ricemathqmc}
\alias{qmc_version}
\alias{qmc_radical_inverse}
\alias{qmc_van_der_corput}
\alias{qmc_unit_from_u64}
\alias{qmc_radical_inverse_exact}
\alias{qmc_nth_prime}
\alias{qmc_mix64}
\alias{qmc_dimension_seed}
\alias{qmc_owen_scramble_u64}
\alias{qmc_owen_van_der_corput}
\alias{qmc_scrambled_radical_inverse}
\alias{qmc_permuted_radical_inverse}
\alias{qmc_halton_point}
\alias{qmc_halton_points}
\alias{qmc_scrambled_halton_point}
\alias{qmc_permuted_halton_point}
\alias{qmc_leaped_halton_point}
\alias{qmc_hammersley_point}
\alias{qmc_sobol_point}
\alias{qmc_sobol_point_u64}
\alias{qmc_owen_sobol_point}
\alias{qmc_digital_shift_sobol_point}
\alias{qmc_lms_sobol_point}
\alias{qmc_lms_sobol_point_u64}
\alias{qmc_interlaced_sobol_point}
\alias{qmc_interlaced_sobol_point_u64}
\alias{qmc_sobol_table}
\alias{qmc_sobol_point_with}
\alias{qmc_sobol_point_u64_with}
\alias{qmc_sobol_points_with}
\alias{qmc_korobov_generator}
\alias{qmc_lattice_point}
\alias{qmc_shifted_lattice_point}
\alias{qmc_cbc_generator}
\alias{qmc_lattice_criterion}
\alias{qmc_embedded_lattice_point}
\alias{qmc_embedded_lattice_point_u64}
\alias{qmc_l2_star_discrepancy_squared}
\alias{qmc_centered_discrepancy_squared}
\alias{qmc_wrap_around_discrepancy_squared}
\alias{qmc_mixture_discrepancy_squared}
\alias{qmc_symmetric_discrepancy_squared}
\alias{qmc_unanchored_discrepancy_squared}
\alias{qmc_weighted_l2_star_discrepancy_squared}
\alias{qmc_weighted_centered_discrepancy_squared}
\alias{qmc_star_discrepancy_1d}
\alias{qmc_star_discrepancy_2d}
\title{Quasi-Monte Carlo points and discrepancy}
\description{
Quasi-random points, scrambling, lattice rules and discrepancy measures.
See the README of the package for the inputs and the result of each function.
}
\details{
\preformatted{
qmc_version()
qmc_radical_inverse(n, base)
qmc_radical_inverse_exact(n, base)
qmc_van_der_corput(n)
qmc_unit_from_u64(x)
qmc_nth_prime(j)
qmc_halton_point(n, dim)
qmc_halton_points(start, dim, count)
qmc_hammersley_point(i, n_points, dim)
qmc_leaped_halton_point(n, leap, dim)
qmc_sobol_point_u64(n, dim)
qmc_sobol_point(n, dim)
qmc_sobol_table(dim)
qmc_sobol_point_u64_with(table, n)
qmc_sobol_point_with(table, n)
qmc_sobol_points_with(table, start, count)
qmc_lattice_point(n, n_points, generator)
qmc_korobov_generator(a, n_points, dim)
qmc_shifted_lattice_point(n, n_points, generator, shift)
qmc_mix64(x)
qmc_dimension_seed(seed, j)
qmc_scrambled_radical_inverse(n, base, seed)
qmc_scrambled_halton_point(n, seed, dim)
qmc_owen_scramble_u64(x, seed)
qmc_owen_van_der_corput(n, seed)
qmc_owen_sobol_point(n, seed, dim)
qmc_l2_star_discrepancy_squared(points, dim)
qmc_centered_discrepancy_squared(points, dim)
qmc_wrap_around_discrepancy_squared(points, dim)
qmc_mixture_discrepancy_squared(points, dim)
qmc_symmetric_discrepancy_squared(points, dim)
qmc_unanchored_discrepancy_squared(points, dim)
qmc_weighted_l2_star_discrepancy_squared(points, weights, dim)
qmc_weighted_centered_discrepancy_squared(points, weights, dim)
qmc_star_discrepancy_1d(points)
qmc_star_discrepancy_2d(points)
qmc_cbc_generator(n_points, weights)
qmc_lattice_criterion(n_points, generator, weights)
qmc_embedded_lattice_point(i, m_max, generator)
qmc_embedded_lattice_point_u64(i, m_max, generator)
qmc_permuted_radical_inverse(n, base, seed)
qmc_permuted_halton_point(n, seed, dim)
qmc_digital_shift_sobol_point(n, seed, dim)
qmc_lms_sobol_point(n, seed, dim)
qmc_lms_sobol_point_u64(n, seed, dim)
qmc_interlaced_sobol_point(n, alpha, dim)
qmc_interlaced_sobol_point_u64(n, alpha, dim)
}
A 64-bit whole number is a number up to 2^53 or a character string.
A rejected input raises an error of class \code{qmc_error}.
}
\examples{
qmc_halton_points(0, 2, 4)
}
