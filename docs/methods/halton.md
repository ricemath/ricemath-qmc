# Methods of src/halton.rs

## nth_prime

**Calculates:** the prime of index `j`, counting from 0: 2, 3, 5, 7, and so on.

**Steps in the code:** one lookup in the table of the first 1000 primes, `src/generated/primes.rs`. The generator `tools/oracle/gen_fixtures.py` writes the table.

**Range and errors:** `0 <= j < 1000` (`MAX_DIMENSION`). Error: `InvalidInput` named `j` when `j >= 1000`.

**Source:** the definition of the prime numbers. The table is generated code and is checked against the fixture manifest.

## halton_point

**Calculates:** the Halton point with index `n`, in dimension `s = out.len()`.

**Equation:** `x_j = phi_(p_j)(n)` for `j = 0, ..., s - 1`, where `p_j` is `nth_prime(j)` and `phi_b` is the radical inverse (see `radical_inverse_exact`). Each `x_j` is the exact fraction `num/den`, truncated toward zero to `T`.

**Steps in the code:** check that `1 <= out.len() <= 1000`. Then, for each coordinate, reverse the digits of `n` in base `p_j` (the same loop as `radical_inverse_exact`) and truncate the fraction.

**Range and errors:** every `u64` `n`. Error: `InvalidInput` named `out` when `out.len()` is 0 or above 1000. `out` is not changed on error.

**Source:** the definition of the Halton sequence as a vector of radical inverses in distinct prime bases. Halton (1960) is the work where this sequence is published; it was not read for this entry.
