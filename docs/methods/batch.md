# Methods of src/batch.rs

## hammersley_point

**Calculates:** point `i` of the Hammersley set of `N` points in dimension `s = out.len()`.

**Equation:** `x_0 = i / N` and `x_j = phi_(p_(j-1))(i)` for `j = 1, ..., s - 1`, where `p_0, p_1, ...` are the primes 2, 3, 5, and so on, and `phi_b` is the radical inverse of `radical_inverse_exact`. Every value is an exact fraction, truncated toward zero to `T`.

**Steps in the code:** check `1 <= out.len() <= 1000`, then `N > 0`, then `i < N`. Set the first coordinate to `truncate_ratio(i, N)`. For each other slot, reverse the digits of `i` in the next prime base and truncate.

**Range and errors:** errors, in this order: `InvalidInput` named `out` (length 0 or above 1000), `n_points` (0), `i` (`i >= n_points`). `out` is not changed on error.

**Source:** the definition of the Hammersley point set: a first coordinate `i/N` and radical inverses in the first primes. Hammersley (1960) is the work where it is published; it was not read for this entry.

## batch_kernel

**Calculates:** the name of the code that the batch discrepancy functions use now.

**Steps in the code:** if the feature `simd` is on and the run-time check `simd::available()` is true, the result is `"neon"` on `aarch64` and `"avx2"` otherwise. In every other case the result is `"scalar"`.

**Range and errors:** no arguments, no errors. The result is one of three fixed texts.

**Source:** the definition of this crate; it is a status report and has no formula.
