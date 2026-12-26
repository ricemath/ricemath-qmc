# Methods of src/sobol.rs and src/sobol_table.rs

Notation: `v_k` (`k = 1 .. 64`) are the direction numbers of one coordinate, `v_k = m_k * 2^(64-k)` with `m_k` odd and below `2^k`. In the code the slice index is `k - 1`. A coordinate value is a `u64` `x`, the fraction `x / 2^64`. The direction numbers are this crate's own (no Joe-Kuo data). Sobol (1967) and Bratley and Fox (1988) name the method; neither was read for this entry.

Direction numbers (crate-private `direction_numbers(j)`): coordinate 0 has `m_k = 1` for all `k`. Coordinate `j >= 1` reads `(s, p, init)` from the generated table row `j - 1`; `m_1 .. m_s` are `init`, and for `k = s + 1 .. 64`: `m_k = m_(k-s) xor (m_(k-s) << s) xor` the XOR of `m_(k-i) << i` over each `i` in `1 .. s-1` where bit `s - i` of `p` is set. Then `v_k = m_k << (64 - k)`.

## sobol_point_u64

**Calculates:** the Sobol point of index `n`, as 64-bit fixed-point numbers.

**Equation:** `x_j = XOR of v_k(j)` over each bit `k` of `n` that is set (`k = 1` is the lowest bit). The value is `x_j / 2^64`.

**Steps in the code:** check `1 <= out.len() <= 1000`; for each coordinate build the 64 direction numbers; loop over the set bits of `n` (lowest first, by trailing-zero count) and XOR the matching direction number into the result.

**Range and errors:** every `u64` `n`; `InvalidInput` named `out` if the length is 0 or above 1000; `out` is not changed then. Index 0 gives 0.

**Source:** the Sobol sequence is published in Sobol (1967), and the direction-number recurrence in Bratley and Fox (1988); neither was read, so the entry stays in the gap list. Coordinate 0 is the van der Corput sequence in base 2. The primitive polynomials and initial numbers are this crate's own choice.

## sobol_point

Same as `sobol_point_u64`; each `x_j` is converted with `unit_from_fixed`, which truncates `x_j / 2^64` toward zero to `T`.

## interlaced_sobol_point_u64

**Calculates:** a digit-interlaced Sobol point.

**Equation:** let `alpha` be 1 to 4. Output coordinate `j` uses the Sobol coordinates `j*alpha + i` (`i = 0 .. alpha-1`) of point `n`, `x^(i)`. Bit `b` (0 = most significant) of `x^(i)` goes to bit `alpha*b + i` counted from the most significant end of the result; the top 64 bits are kept.

**Steps in the code:** check `alpha` in 1..=4, then `1 <= out.len()` and `out.len() * alpha <= 1000` (`InvalidInput` named `alpha` or `out`, `out` not changed); compute the `alpha` Sobol coordinates by `sobol_point_u64` rules; take the bits in the order `b = 0, 1, ...`, component `0 .. alpha-1` each, and stop after 64 bits.

**Range and errors:** as above. For `alpha = 1` the result is the Sobol point.

**Source:** the definition of this crate. It uses the Sobol coordinates, so it depends on the entry of `sobol_point_u64`.

## interlaced_sobol_point

Same as `interlaced_sobol_point_u64`, converted with `unit_from_fixed`.

## sobol_table_new

**Calculates:** a table of Gray-code direction bases for the first `dim` coordinates.

**Equation:** `w_k = v_1 xor ... xor v_k` (prefix XOR of the direction numbers of a coordinate).

**Steps in the code:** check `dim`; for each of the first `dim` coordinates build the 64 direction numbers and store their running XOR; rows not in use stay 0.

**Range and errors:** `1 <= dim <= min(D, 1000)`, else `InvalidInput` named `dim`.

**Derivation:** the table only stores a fixed transformation of `direction_numbers`; the identity that uses it is proved in `sobol_point_u64_with`. The directions depend on the entry of `sobol_point_u64`.

## sobol_point_u64_with

**Calculates:** the same point as `sobol_point_u64`, from a table.

**Equation:** `x_j = XOR of w_k(j)` over each set bit `k` of `g = n xor (n >> 1)`.

**Derivation:** write `n_k` for bit `k` of `n` (with `n_k = 0` above bit 63), `w_0 = 0`. Bit `k` of `g` is `n_k xor n_(k+1)`. So the XOR of `w_k` over set bits of `g` equals the XOR over `k` of `n_k w_k` and `n_(k+1) w_k`, and, moving the index of the second part, the XOR over `k` of `n_k (w_k xor w_(k-1)) = n_k v_k`. This is the XOR of `v_k` over the set bits of `n`, as in `sobol_point_u64`. The equality holds in `u64` and needs no assumption about `v_k`.

**Steps in the code:** check `out.len()` is in `1 ..= table.dim` (`InvalidInput` named `out` otherwise); for each coordinate XOR the table entries selected by the bits of `n xor (n >> 1)`.

**Range and errors:** every `u64` `n`; a prefix of the active coordinates.

## sobol_point_with

Same as `sobol_point_u64_with`, converted with `unit_from_fixed`.

## sobol_points_with

**Calculates:** `count` consecutive float points from index `start`, row by row, `table.dim` values per row.

**Equation:** let `g(n) = n xor (n >> 1)` and `X(n)_j = XOR of w_k(j)` over set bits of `g(n)`. Then `g(n+1) = g(n) xor 2^t` where `t` is the number of trailing one bits of `n`, so `X(n+1)_j = X(n)_j xor w_t(j)`.

**Derivation:** `n xor (n+1)` has its lowest `t + 1` bits set, because `n+1` turns the `t` trailing ones of `n` into zeros and bit `t` from 0 into 1. Let `d = n xor (n+1) = 2^(t+1) - 1`. Since `x -> x xor (x >> 1)` is linear over XOR, `g(n+1) xor g(n) = d xor (d >> 1) = (2^(t+1) - 1) xor (2^t - 1) = 2^t`. So `g(n+1) = g(n) xor 2^t`, and `X(n+1)_j = X(n)_j xor w_t(j)`.

**Steps in the code:** check `count * dim` does not overflow (`InvalidInput` named `count`), `out.len()` equals it (`LengthMismatch` named `out`), and `start + count - 1` fits in `u64` (`InvalidInput` named `start`); `count = 0` returns at once. Compute the state for `start` in full, then for each later row XOR the table entry `w_t` into the state and convert with `unit_from_fixed`.

**Range and errors:** as above; `out` is not changed on an error.
