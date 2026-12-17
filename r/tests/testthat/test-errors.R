# Copyright (c) 2026 Kevin J. Rice
# Input that the library rejects gives an R error, and R goes on.

test_that("a rejected input raises qmc_error with its code and field", {
  e <- expect_error(qmc_radical_inverse(1, 1), class = "qmc_error")
  expect_identical(e$kind, "invalid_input")
  expect_identical(e$field, "base")
  expect_error(qmc_halton_point(1, 0), class = "qmc_error")
  expect_error(qmc_sobol_point(1, 1001), class = "qmc_error")
  expect_error(qmc_sobol_table(65), class = "qmc_error")
  expect_error(qmc_l2_star_discrepancy_squared(c(0.5, NaN), 2), class = "qmc_error")
  expect_error(qmc_lattice_point(1, 0, c(1, 3)), class = "qmc_error")
})

test_that("a value of the wrong form raises an R error", {
  expect_error(qmc_van_der_corput(-1), "whole number")
  expect_error(qmc_van_der_corput(0.5), "whole number")
  expect_error(qmc_van_der_corput("18446744073709551616"), "whole number")
  expect_error(qmc_van_der_corput(NA_integer_), "whole number")
  expect_error(qmc_sobol_point_with(raw(3), 1, 1), "table")
  expect_equal(qmc_van_der_corput(1), 0.5)
})

test_that("64-bit values and matrices of points work", {
  expect_identical(qmc_nth_prime(999), 7919)
  expect_type(qmc_mix64("18446744073709551615"), "character")
  points <- qmc_halton_points(0, 2, 4)
  expect_identical(dim(points), c(4L, 2L))
  expect_identical(points[2, ], qmc_halton_point(1, 2))
  expect_identical(qmc_l2_star_discrepancy_squared(points),
                   qmc_l2_star_discrepancy_squared(as.vector(t(points)), 2))
})
