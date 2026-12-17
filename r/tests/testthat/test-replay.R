# Copyright (c) 2026 Kevin J. Rice
# Replay the rows that the Rust library writes from the repository fixtures, bit for bit.
# RICEMATH_QMC_RESULTS names that file; its function numbers follow wasm/src/lib.rs.
# The first tests show that rejected input gives an R error, and R goes on.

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

# The values of the hex digits of equal-width words, one word in each column.
nibbles <- function(h) {
  v <- as.integer(charToRaw(paste(h, collapse = "")))
  matrix(v - 48L - 39L * (v > 57L), nrow = 16)
}

hex_double <- function(h) {
  if (length(h) == 0) return(numeric(0))
  m <- nibbles(h)
  bytes <- m[c(TRUE, FALSE), , drop = FALSE] * 16L + m[c(FALSE, TRUE), , drop = FALSE]
  readBin(as.raw(bytes), "double", n = length(h), size = 8, endian = "big")
}

# Decimal text of whole numbers written as 16 or 32 hex digits (R has no 64-bit whole number).
# Each number is held as limbs of six decimal digits.
hex_dec <- function(h) {
  if (length(h) == 0) return(character(0))
  words <- nchar(h[1]) / 16
  m <- nibbles(h)
  m <- matrix(m, nrow = 16 * words)
  limbs <- matrix(0, nrow = 7, ncol = length(h))
  for (row in seq_len(nrow(m))) {
    limbs <- limbs * 16
    limbs[1, ] <- limbs[1, ] + m[row, ]
    for (i in 1:6) {
      carry <- limbs[i, ] %/% 1e6
      limbs[i, ] <- limbs[i, ] - carry * 1e6
      limbs[i + 1, ] <- limbs[i + 1, ] + carry
    }
  }
  parts <- lapply(7:1, function(i) sprintf("%06d", as.integer(limbs[i, ])))
  sub("^0+(?=[0-9])", "", do.call(paste0, parts), perl = TRUE)
}

catalog <- function() {
  text <- paste(readLines(file.path(Sys.getenv("RICEMATH_QMC_ROOT"), "wasm/src/lib.rs")),
                collapse = "\n")
  block <- sub("\\}.*", "", sub(".*?names! \\{", "", text))
  found <- regmatches(block, gregexpr("c\"[a-z0-9_]+\"", block))[[1]]
  gsub("^c\"|\"$", "", found)
}

tables <- new.env()
table_for <- function(d) {
  key <- as.character(d)
  if (is.null(tables[[key]])) tables[[key]] <- qmc_sobol_table(d)
  tables[[key]]
}

# Call one function with the wire arguments. `raw(i)` is a 64-bit input, `num(i)` a float.
run_row <- function(name, slots, p) {
  raw <- function(i) if (length(i) == 0) character(0) else paste0("0x", slots[i])
  num <- function(i) hex_double(slots[i])
  rest <- function(from) if (from > length(slots)) integer(0) else from:length(slots)
  between <- function(from, count) if (count == 0) integer(0) else from + seq_len(count) - 1
  f <- get(paste0("qmc_", name))
  pr <- function(...) f(..., precision = p)
  switch(name,
    radical_inverse = pr(raw(1), num(2)),
    van_der_corput = pr(raw(1)),
    unit_from_u64 = pr(raw(1)),
    owen_van_der_corput = pr(raw(1), raw(2)),
    nth_prime = f(num(1)),
    mix64 = f(raw(1)),
    dimension_seed = f(raw(1), num(2)),
    owen_scramble_u64 = f(raw(1), raw(2)),
    radical_inverse_exact = f(raw(1), num(2)),
    halton_point = , sobol_point = pr(raw(1), num(2)),
    sobol_point_u64 = f(raw(1), num(2)),
    scrambled_radical_inverse = , permuted_radical_inverse = pr(raw(1), num(2), raw(3)),
    scrambled_halton_point = , permuted_halton_point = , leaped_halton_point = ,
    owen_sobol_point = , digital_shift_sobol_point = , lms_sobol_point = ,
    hammersley_point = pr(raw(1), raw(2), num(3)),
    lms_sobol_point_u64 = f(raw(1), raw(2), num(3)),
    interlaced_sobol_point = pr(raw(1), num(2), num(3)),
    interlaced_sobol_point_u64 = f(raw(1), num(2), num(3)),
    halton_points = as.vector(t(pr(raw(1), num(2), 1, out_len = num(3)))),
    korobov_generator = f(raw(1), raw(2), num(3)),
    lattice_point = pr(raw(1), raw(2), raw(rest(4)), dim = num(3)),
    embedded_lattice_point = pr(raw(1), num(2), raw(rest(4)), dim = num(3)),
    embedded_lattice_point_u64 = f(raw(1), num(2), raw(rest(4)), dim = num(3)),
    shifted_lattice_point = pr(raw(1), raw(2), raw(between(5, num(4))),
                               num(rest(5 + num(4))), dim = num(3)),
    sobol_point_u64_with = f(table_for(num(1)), raw(2), dim = num(3)),
    sobol_point_with = pr(table_for(num(1)), raw(2), dim = num(3)),
    sobol_points_with = as.vector(t(pr(table_for(num(1)), raw(2), num(3), out_len = num(4)))),
    weighted_l2_star_discrepancy_squared = , weighted_centered_discrepancy_squared =
      pr(num(between(3, num(2))), num(rest(3 + num(2))), dim = num(1)),
    star_discrepancy_1d = , star_discrepancy_2d = pr(num(rest(2)), work_len = num(1)),
    cbc_generator = pr(raw(1), num(rest(4)), dim = num(2), work_len = num(3)),
    lattice_criterion = pr(raw(1), raw(between(3, num(2))), num(rest(3 + num(2)))),
    pr(num(rest(2)), dim = num(1))
  )
}

split_slots <- function(s) if (s == "-") character(0) else strsplit(s, ",", fixed = TRUE)[[1]]

same <- function(name, got, want) {
  integer_out <- grepl("_u64(_with)?$", name) && name != "unit_from_u64"
  if (name %in% c("mix64", "dimension_seed", "korobov_generator")) integer_out <- TRUE
  if (name == "radical_inverse_exact") {
    got <- c(got$numerator, got$denominator)
    integer_out <- TRUE
  }
  if (name == "cbc_generator") {
    n <- length(want) - 1
    return(identical(got$generator, hex_dec(want[seq_len(n)])) &&
           identical(got$criterion, hex_double(want[n + 1]), num.eq = FALSE))
  }
  if (integer_out) {
    identical(unname(got), hex_dec(want))
  } else {
    identical(as.double(got), as.double(hex_double(want)), num.eq = FALSE)
  }
}

test_that("every fixture row has the same bits, status and field as the C library", {
  path <- Sys.getenv("RICEMATH_QMC_RESULTS")
  skip_if(path == "", "RICEMATH_QMC_RESULTS is not set")
  names_of <- catalog()
  # Successful rows that repeat a call with the same result are called once.
  cache <- utils::hashtab("identical")
  seen <- character(0)
  bad <- character(0)
  count <- 0
  end <- NA
  con <- file(path, "r")
  on.exit(close(con))
  repeat {
    lines <- readLines(con, n = 200)
    if (length(lines) == 0) break
    if (startsWith(lines[length(lines)], "END ")) {
      end <- as.numeric(substring(lines[length(lines)], 5))
      lines <- lines[-length(lines)]
    }
    count <- count + length(lines)
  for (r in strsplit(lines, "\t", fixed = TRUE)) {
    name <- names_of[as.integer(r[3]) + 1]
    seen <- union(seen, name)
    key <- paste(r[2], r[3], r[5], r[6], r[7])
    if (!is.null(utils::gethash(cache, key))) next
    precision <- if (r[2] == "f32" && name != "nth_prime") "single" else "double"
    status <- as.integer(r[7])
    result <- tryCatch(
      list(value = run_row(name, split_slots(r[5]), precision)),
      qmc_error = function(e) list(error = e),
      error = function(e) list(other = conditionMessage(e)))
    ok <- if (!is.null(result$other)) {
      FALSE
    } else if (status == 0) {
      is.null(result$error) && same(name, result$value, split_slots(r[6]))
    } else {
      !is.null(result$error) && result$error$code == status && result$error$field == r[8]
    }
    if (ok) {
      if (status == 0) utils::sethash(cache, key, TRUE)
    } else if (length(bad) < 10) {
      bad <- c(bad, paste(r[4], r[2], name, result$other))
    }
  }
  }
  expect_identical(end, count)
  expect_identical(bad, character(0))
  expect_setequal(seen, names_of)
})
