# Methods of src/radical.rs

## radical_inverse_exact

**Calculates:** the radical inverse of `n` in base `b` as an exact fraction `num/den`.

**Equation:** write `n = d_0 + d_1 b + ... + d_(k-1) b^(k-1)` with digits `0 <= d_i < b`. Then `phi_b(n) = d_0/b + d_1/b^2 + ... + d_(k-1)/b^k`. The result is `(num, den)` with `den = b^k` and `num = d_0 b^(k-1) + d_1 b^(k-2) + ... + d_(k-1)`. There is no reduction to lowest terms. For `n = 0`, `k = 0` and the result is `(0, 1)`.

**Steps in the code:** if `base < 2`, return `InvalidInput` for `base`. Then loop while `m > 0`: take `d = m mod b`, set `m = m / b`, set `num = num * b + d` and `den = den * b`, with `u128` values. The loop runs once for each digit of `n`. It stops when the quotient is 0. For a `u64` `n` and base 2 or more, `den <= b * 2^64`, so `u128` does not overflow for a base below 2^32.

**Range and errors:** `n` is any `u64`; `base` is any `u32` of 2 or more. Error: `InvalidInput` named `base` when `base < 2`.

**Source:** the definition. After the first step, `num` equals the sum above by Horner's rule: each digit is multiplied by `b` once for each digit that follows it.

## radical_inverse

**Calculates:** `phi_b(n)` as a float of type `T`.

**Equation:** the fraction of `radical_inverse_exact`, `num/den`, truncated toward zero to `T` (design point Q2): the result is the largest `T` value not above `num/den`. It lies in `[0, 1)`.

**Steps in the code:** call `radical_inverse_exact`, then `truncate_ratio(num, den)`. Errors come from the first call.

**Range and errors:** the same as `radical_inverse_exact`.

**Source:** the definition; the truncation rule is design point Q2 of `PLAN.md`.

## van_der_corput

**Calculates:** the van der Corput number of `n`: the radical inverse in base 2.

**Equation:** `x = rev64(n) / 2^64`, truncated toward zero to `T`. Here `rev64` reverses the 64 bits of `n`: bit `i` goes to bit `63 - i`. If `n = sum b_i 2^i`, then `rev64(n) / 2^64 = sum b_i 2^(63 - i) / 2^64 = sum b_i 2^(-i-1)`, which is `phi_2(n)`.

**Steps in the code:** `n.reverse_bits()`, then the conversion of a fixed-point 64-bit value to `T` (`unit_from_fixed`).

**Range and errors:** every `u64` `n` is valid. It never fails. The result is in `[0, 1)`.

**Source:** the derivation above from the definition of `phi_2`.

## unit_from_u64

**Calculates:** the number `x / 2^64` for a `u64` `x`.

**Equation:** `u = x / 2^64`, truncated toward zero to `T` (`f32` or `f64`).

**Steps in the code:** one call to `unit_from_fixed(x)`; it forms the exact fraction and truncates it, with no rounding.

**Range and errors:** every `u64` is valid and the result is in `[0, 1)`. It never fails.

**Source:** the definition of this crate (design point Q2).
