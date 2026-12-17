# Copyright (c) 2026 Kevin J. Rice
# Replay the rows that the Rust library writes from the repository fixtures, bit for bit.
# RICEMATH_QMC_RESULTS names that file; its function numbers follow wasm/src/lib.rs.

hex_double <- function(h) {
  vapply(h, function(s) {
    b <- strtoi(substring(s, seq(1, 15, 2), seq(2, 16, 2)), 16L)
    readBin(as.raw(b), "double", size = 8, endian = "big")
  }, 0, USE.NAMES = FALSE)
}

# Decimal text of a whole number written in hex (R has no 64-bit whole number).
hex_dec <- function(h) {
  digits <- 0
  for (d in strtoi(strsplit(h, "")[[1]], 16L)) {
    digits <- digits * 16
    digits[1] <- digits[1] + d
    i <- 1
    while (i <= length(digits)) {
      carry <- digits[i] %/% 10
      digits[i] <- digits[i] %% 10
      if (carry > 0) {
        if (i == length(digits)) digits <- c(digits, 0)
        digits[i + 1] <- digits[i + 1] + carry
      }
      i <- i + 1
    }
  }
  paste(rev(digits), collapse = "")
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
  raw <- function(i) paste0("0x", slots[i])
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
    return(identical(got$generator, vapply(want[seq_len(n)], hex_dec, "", USE.NAMES = FALSE)) &&
           identical(got$criterion, hex_double(want[n + 1]), num.eq = FALSE))
  }
  if (integer_out) {
    identical(unname(got), vapply(want, hex_dec, "", USE.NAMES = FALSE))
  } else {
    identical(as.double(got), as.double(hex_double(want)), num.eq = FALSE)
  }
}

test_that("every fixture row has the same bits, status and field as the C library", {
  path <- Sys.getenv("RICEMATH_QMC_RESULTS")
  skip_if(path == "", "RICEMATH_QMC_RESULTS is not set")
  lines <- readLines(path)
  expect_identical(lines[length(lines)], paste("END", length(lines) - 1))
  rows <- strsplit(lines[-length(lines)], "\t", fixed = TRUE)
  names_of <- catalog()
  cache <- new.env(hash = TRUE)
  seen <- character(0)
  bad <- character(0)
  for (r in rows) {
    name <- names_of[as.integer(r[3]) + 1]
    seen <- union(seen, name)
    key <- paste(r[2], r[3], r[5], r[6], r[7])
    if (!is.null(cache[[substr(key, 1, 9000)]]) && nchar(key) <= 9000) next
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
      if (status == 0 && nchar(key) <= 9000) cache[[key]] <- TRUE
    } else if (length(bad) < 10) {
      bad <- c(bad, paste(r[4], r[2], name, result$other))
    }
  }
  expect_identical(bad, character(0))
  expect_setequal(seen, names_of)
})
