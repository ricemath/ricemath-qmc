# Methods of src/owen_sobol.rs

These functions start from the Sobol point `x_j = sobol_point_u64(n)[j]` of `src/sobol.rs`. That function is in the next part of the bibliography; it is a gap, and so are these functions that depend on it.

Common checks: `1 <= out.len() <= 1000`, else `InvalidInput` named `out`. The seed of coordinate `j` is `s_j = dimension_seed(seed, j)`.

## owen_sobol_point

**Calculates:** a Sobol point with a nested scramble in each coordinate.

**Equation:** `y_j = owen_scramble_u64(x_j, s_j) / 2^64`, truncated toward zero to `T`.

**Steps in the code:** check the length, fill a stack buffer of `u64` with the Sobol point, scramble each value with its own seed, convert with `unit_from_fixed`.

**Range and errors:** errors of the length check, and the errors of `sobol_point_u64`.

**Source:** the definition of this crate (design points Q7 and Q8). Owen (1995) is named; it was not read for this entry.

## digital_shift_sobol_point

**Calculates:** a Sobol point with a random digital shift in each coordinate.

**Equation:** `y_j = (x_j xor mix64(s_j)) / 2^64`, truncated toward zero to `T`.

**Steps in the code:** as for `owen_sobol_point`, but the scramble is one xor with `mix64(s_j)`.

**Range and errors:** as for `owen_sobol_point`.

**Source:** the definition of this crate.

## lms_sobol_point

**Calculates:** a Sobol point with a random linear matrix scramble and a digital shift.

**Equation:** let `x` have bits `x_0, ..., x_63`, with `x_0` the most significant. For each bit position `r = 0, ..., 63` let `w_r = mix64(s ^ mix64(r + 1))` masked to its top `r` bits. The scrambled bit is `y_r = x_r xor parity(popcount(x & w_r))`. The result is `(y xor mix64(s)) / 2^64`, truncated toward zero to `T`. The matrix is lower triangular with a unit diagonal, so the map is a bijection of `u64`.

**Steps in the code:** `lms_sobol_point_u64` fills a `u64` buffer with the scrambled integers; `lms_sobol_point` converts them with `unit_from_fixed`. Each integer takes a loop of 64 turns.

**Range and errors:** as for `owen_sobol_point`.

**Source:** the definition of this crate (the matrix and the hash keys are its own choice).
