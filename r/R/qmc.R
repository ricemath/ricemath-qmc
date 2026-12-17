# Copyright (c) 2026 Kevin J. Rice

# Turn a failure from the C library into an R error of class "qmc_error".
chk <- function(x) {
  if (!inherits(x, "rm_qmc_failure")) return(x)
  x <- unclass(x)
  stop(structure(
    class = c("qmc_error", "error", "condition"),
    list(message = sprintf("%s: %s %s", x$kind, x$field, x$reason), call = NULL,
         code = x$code, kind = x$kind, field = x$field, reason = x$reason)
  ))
}

is_single <- function(precision) match.arg(precision, c("double", "single")) == "single"

# A matrix holds one point in each row; the library reads one point after another.
flat <- function(points, dim) {
  if (is.matrix(points)) {
    if (is.null(dim)) dim <- ncol(points)
    points <- as.vector(t(points))
  }
  if (is.null(dim)) stop("dim: give the dimension, or give a matrix of points")
  list(points = as.double(points), dim = dim)
}

qmc_version <- function() .Call(w_version)

qmc_radical_inverse <- function(n, base, precision = "double")
  chk(.Call(w_radical_inverse, n, base, is_single(precision)))
qmc_van_der_corput <- function(n, precision = "double")
  chk(.Call(w_van_der_corput, n, is_single(precision)))
qmc_unit_from_u64 <- function(x, precision = "double")
  chk(.Call(w_unit_from_u64, x, is_single(precision)))

# Numerator and denominator are 128-bit, each given as the low and high 64 bits.
qmc_radical_inverse_exact <- function(n, base) {
  r <- chk(.Call(w_radical_inverse_exact, n, base))
  list(numerator = c(low = r[1], high = r[2]), denominator = c(low = r[3], high = r[4]))
}

qmc_nth_prime <- function(j) chk(.Call(w_nth_prime, j))
qmc_mix64 <- function(x) chk(.Call(w_mix64, x))
qmc_dimension_seed <- function(seed, j) chk(.Call(w_dimension_seed, seed, j))
qmc_owen_scramble_u64 <- function(x, seed) chk(.Call(w_owen_scramble_u64, x, seed))
qmc_owen_van_der_corput <- function(n, seed, precision = "double")
  chk(.Call(w_owen_van_der_corput, n, seed, is_single(precision)))
qmc_scrambled_radical_inverse <- function(n, base, seed, precision = "double")
  chk(.Call(w_scrambled_radical_inverse, n, base, seed, is_single(precision)))
qmc_permuted_radical_inverse <- function(n, base, seed, precision = "double")
  chk(.Call(w_permuted_radical_inverse, n, base, seed, is_single(precision)))

qmc_halton_point <- function(n, dim, precision = "double")
  chk(.Call(w_halton_point, n, dim, is_single(precision)))
qmc_halton_points <- function(start, dim, count, precision = "double", out_len = count * dim) {
  r <- chk(.Call(w_halton_points, start, dim, out_len, is_single(precision)))
  matrix(r, ncol = dim, byrow = TRUE)
}
qmc_scrambled_halton_point <- function(n, seed, dim, precision = "double")
  chk(.Call(w_scrambled_halton_point, n, seed, dim, is_single(precision)))
qmc_permuted_halton_point <- function(n, seed, dim, precision = "double")
  chk(.Call(w_permuted_halton_point, n, seed, dim, is_single(precision)))
qmc_leaped_halton_point <- function(n, leap, dim, precision = "double")
  chk(.Call(w_leaped_halton_point, n, leap, dim, is_single(precision)))
qmc_hammersley_point <- function(i, n_points, dim, precision = "double")
  chk(.Call(w_hammersley_point, i, n_points, dim, is_single(precision)))

qmc_sobol_point <- function(n, dim, precision = "double")
  chk(.Call(w_sobol_point, n, dim, is_single(precision)))
qmc_sobol_point_u64 <- function(n, dim) chk(.Call(w_sobol_point_u64, n, dim))
qmc_owen_sobol_point <- function(n, seed, dim, precision = "double")
  chk(.Call(w_owen_sobol_point, n, seed, dim, is_single(precision)))
qmc_digital_shift_sobol_point <- function(n, seed, dim, precision = "double")
  chk(.Call(w_digital_shift_sobol_point, n, seed, dim, is_single(precision)))
qmc_lms_sobol_point <- function(n, seed, dim, precision = "double")
  chk(.Call(w_lms_sobol_point, n, seed, dim, is_single(precision)))
qmc_lms_sobol_point_u64 <- function(n, seed, dim) chk(.Call(w_lms_sobol_point_u64, n, seed, dim))
qmc_interlaced_sobol_point <- function(n, alpha, dim, precision = "double")
  chk(.Call(w_interlaced_sobol_point, n, alpha, dim, is_single(precision)))
qmc_interlaced_sobol_point_u64 <- function(n, alpha, dim)
  chk(.Call(w_interlaced_sobol_point_u64, n, alpha, dim))

qmc_sobol_table <- function(dim) {
  t <- chk(.Call(w_sobol_table_init, dim))
  attr(t, "active_dim") <- as.numeric(dim)
  t
}
qmc_sobol_point_with <- function(table, n, dim = attr(table, "active_dim"), precision = "double")
  chk(.Call(w_sobol_point_with, table, n, dim, is_single(precision)))
qmc_sobol_point_u64_with <- function(table, n, dim = attr(table, "active_dim"))
  chk(.Call(w_sobol_point_u64_with, table, n, dim))
qmc_sobol_points_with <- function(table, start, count, precision = "double",
                                  out_len = count * attr(table, "active_dim")) {
  r <- chk(.Call(w_sobol_points_with, table, start, count, out_len, is_single(precision)))
  matrix(r, ncol = attr(table, "active_dim"), byrow = TRUE)
}

qmc_korobov_generator <- function(a, n_points, dim) chk(.Call(w_korobov_generator, a, n_points, dim))
qmc_lattice_point <- function(n, n_points, generator, precision = "double", dim = length(generator))
  chk(.Call(w_lattice_point, n, n_points, generator, dim, is_single(precision)))
qmc_shifted_lattice_point <- function(n, n_points, generator, shift, precision = "double",
                                      dim = length(generator))
  chk(.Call(w_shifted_lattice_point, n, n_points, generator, as.double(shift), dim,
            is_single(precision)))
qmc_cbc_generator <- function(n_points, weights, precision = "double", dim = length(weights),
                              work_len = NULL)
  chk(.Call(w_cbc_generator, n_points, as.double(weights), dim, work_len, is_single(precision)))
qmc_lattice_criterion <- function(n_points, generator, weights, precision = "double")
  chk(.Call(w_lattice_criterion, n_points, generator, as.double(weights), is_single(precision)))
qmc_embedded_lattice_point <- function(i, m_max, generator, precision = "double",
                                       dim = length(generator))
  chk(.Call(w_embedded_lattice_point, i, m_max, generator, dim, is_single(precision)))
qmc_embedded_lattice_point_u64 <- function(i, m_max, generator, dim = length(generator))
  chk(.Call(w_embedded_lattice_point_u64, i, m_max, generator, dim))

discrepancy <- function(routine) {
  force(routine)
  function(points, dim = NULL, precision = "double") {
    p <- flat(points, dim)
    chk(.Call(routine(), p$points, p$dim, is_single(precision)))
  }
}
qmc_l2_star_discrepancy_squared <- discrepancy(function() w_l2_star_discrepancy_squared)
qmc_centered_discrepancy_squared <- discrepancy(function() w_centered_discrepancy_squared)
qmc_wrap_around_discrepancy_squared <- discrepancy(function() w_wrap_around_discrepancy_squared)
qmc_mixture_discrepancy_squared <- discrepancy(function() w_mixture_discrepancy_squared)
qmc_symmetric_discrepancy_squared <- discrepancy(function() w_symmetric_discrepancy_squared)
qmc_unanchored_discrepancy_squared <- discrepancy(function() w_unanchored_discrepancy_squared)

qmc_weighted_l2_star_discrepancy_squared <- function(points, weights, dim = NULL,
                                                     precision = "double") {
  p <- flat(points, dim)
  chk(.Call(w_weighted_l2_star_discrepancy_squared, p$points, p$dim, as.double(weights),
            is_single(precision)))
}
qmc_weighted_centered_discrepancy_squared <- function(points, weights, dim = NULL,
                                                      precision = "double") {
  p <- flat(points, dim)
  chk(.Call(w_weighted_centered_discrepancy_squared, p$points, p$dim, as.double(weights),
            is_single(precision)))
}
qmc_star_discrepancy_1d <- function(points, precision = "double", work_len = length(points))
  chk(.Call(w_star_discrepancy_1d, as.double(points), work_len, is_single(precision)))
qmc_star_discrepancy_2d <- function(points, precision = "double", work_len = length(points)) {
  if (is.matrix(points)) points <- as.vector(t(points))
  chk(.Call(w_star_discrepancy_2d, as.double(points), work_len, is_single(precision)))
}
