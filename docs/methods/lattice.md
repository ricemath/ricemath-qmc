# Methods of src/lattice.rs

Common rule: `res(n, N, g) = ((n mod N) * (g mod N)) mod N`, computed in `u128`. The checks of `check_lattice` are: `N >= 1` (`InvalidInput` named `n_points`), `out.len() >= 1` (`InvalidInput` named `out`), `generator.len() == out.len()` (`LengthMismatch` named `generator`).

## lattice_point

**Calculates:** point `n` of the rank-1 lattice rule with `N` points and generating vector `g`.

**Equation:** `x_j = res(n, N, g_j) / N`, which is `frac(n g_j / N)`, truncated toward zero to `T`.

**Steps in the code:** run the checks, then for each coordinate compute the residue and `truncate_ratio(residue, N)`.

**Range and errors:** as in the common rule. The period in `n` is `N`.

**Source:** the definition of a rank-1 lattice rule. Hlawka (1962) and Sloan and Joe (1994) treat lattice rules; they were not read for this entry.

## korobov_generator

**Calculates:** the Korobov generating vector `(1, a, a^2, ..., a^(s-1))` modulo `N`.

**Equation:** `g_0 = 1 mod N`; `g_(j+1) = (g_j * a) mod N`; so `g_j = a^j mod N`.

**Steps in the code:** check `N >= 1`. Loop over the slots of `out`: store the current value (it is below `N`, so it fits in `u64`), then multiply by `a` in `u128` and reduce modulo `N`.

**Range and errors:** every `a` is valid. Error: `InvalidInput` named `n_points` when `N = 0`. An empty `out` is allowed.

**Source:** the definition of the Korobov form of the vector. Korobov (1959) is named in the spec; no publication data were checked for it and it was not read.

## shifted_lattice_point

**Calculates:** a lattice point with a Cranley-Patterson random shift.

**Equation:** `x_j = frac(res(n, N, g_j) / N + D_j)`, with `D_j = floor(shift_j * 2^64) / 2^64`, truncated toward zero to `T`.

**Steps in the code:** run the checks; check `shift.len() == out.len()` (`LengthMismatch` named `shift`); check that each shift is finite and in `[0, 1)` (`InvalidInput` named `shift`). The sum is made in units of `1/(N 2^64)`: `A = res << 64`, `B = D * N` where `D` is read from the bits of `shift` as a `u128` integer count of `2^-64` (a shift below `2^-64` gives 0), and the sum `A + B` is reduced modulo `N 2^64`. The result is truncated.

**Range and errors:** as described.

**Source:** the definition of the shift. Cranley and Patterson (1976) is the work where the random shift is published; it was not read for this entry.

## cbc_generator

**Calculates:** a generating vector built one coordinate at a time (component by component), and the value of the criterion.

**Equation:** `q(r) = 1 - 6 r (N - r) / N^2` (this is `6 B_2(r/N)`). For the product weights `w_j`, the criterion is `(1/N) * sum over k of prod over j of (1 + w_j q(k g_j mod N)) - 1`. The function chooses `g_0 = 1` and each `g_j` among `z` in `1..=N/2` with `gcd(z, N) = 1` that makes `sum over k of W_k q(k z mod N)` smallest, where `W_k` is the product over the earlier coordinates; a new `z` replaces the best only when its score is smaller by more than `32 eps` times the sum of the absolute terms. A coordinate with weight 0 gets `g_j = 1`.

**Steps in the code:** check `2 <= N <= 2^20`, `1 <= dim <= 1000`, `out.len() == dim`, `work.len() == N`, weights finite and not negative. Set `work` to 1. For each `j`, search as above, store `g_j`, and multiply `work[k]` by `1 + w_j q(k g_j mod N)`. Return the mean of `work` minus 1.

**Range and errors:** `InvalidInput` named `n_points` or `weights`; `LengthMismatch` named `out` or `work`.

**Source:** no source was read, and no derivation is written. The function stays in the gap list.

## lattice_criterion

**Calculates:** the criterion of `cbc_generator` for a given generating vector.

**Equation:** `(1/N) * sum over k = 0..N-1 of prod over j of (1 + w_j q(k (g_j mod N) mod N)) - 1`, with `q` as above.

**Steps in the code:** check `2 <= N <= 2^20`, the dimension, the length of `weights` (`LengthMismatch` named `weights`), and the weights. Then sum the products in a double loop.

**Range and errors:** as described.

**Source:** no source was read, and no derivation is written. The function stays in the gap list.

## embedded_lattice_point

**Calculates:** point `i` of a lattice sequence of `2^m` points in the order of bit reversal.

**Equation:** `N = 2^m`, `k = rev_m(i)`, where `rev_m` reverses the lowest `m` bits of `i` and drops the higher bits. Then `x_j = res(k, N, g_j) / N`, truncated toward zero to `T`.

**Steps in the code:** check `1 <= m <= 63` (`InvalidInput` named `m_max`), then the checks of the common rule with `N = 2^m`. Compute `k = i.reverse_bits() >> (64 - m)` and the residue for each coordinate.

**Range and errors:** as described. Every `u64` `i` is valid; the period in `i` is `2^m`.

**Source:** the definition of this crate (the lattice rule of design point Q6 with a bit-reversed index).
