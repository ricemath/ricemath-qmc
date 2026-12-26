# Methods of src/permuted.rs

Let `J` be the least integer with `base^J >= 2^64`. Digit `i` of `n` in base `b` is `d_i = floor(n / b^i) mod b`, for `i = 0, ..., J - 1`. Digits above the last digit of `n` are 0 and are permuted too.

## scrambled_radical_inverse

**Calculates:** the radical inverse of `n` in the prime base `b`, with an affine permutation of each digit.

**Equation:** for each position `i`: `h_i = mix64(seed ^ mix64(i))`; `a_i = 1 + (h_i mod (b - 1))` when `b > 2`, and `a_i = 1` when `b = 2`; `c_i = (h_i >> 32) mod b`; the permuted digit is `e_i = (a_i d_i + c_i) mod b`. The result is `(sum over i of e_i b^(J-1-i)) / b^J`, truncated toward zero to `T`. Because `b` is prime and `1 <= a_i < b`, each map `d -> (a d + c) mod b` is a permutation of the digits.

**Steps in the code:** check that `b` is in the table of the first 1000 primes (binary search). Find `J` by a loop that multiplies `den` by `b` until `den >= 2^64`. Then loop over `i = 0, ..., J - 1`: split off the lowest digit of the index, compute `h`, `a`, `c`, and the permuted digit, and set `num = num * b + e_i`. Truncate `num / den`.

**Range and errors:** `InvalidInput` named `base` when `b` is not one of the first 1000 primes (2 to 7919). Every `n` and `seed` is valid.

**Source:** the definition of this crate (design point Q5). The affine rule is its own choice.

## scrambled_halton_point

**Calculates:** the scrambled Halton point of index `n`, in dimension `s = out.len()`.

**Equation:** `x_j = scrambled_radical_inverse(n, p_j, dimension_seed(seed, j))`, with `p_j = nth_prime(j)`.

**Steps in the code:** check `1 <= out.len() <= 1000`, then fill each slot in order.

**Range and errors:** `InvalidInput` named `out` when `out.len()` is 0 or above 1000; `out` is not changed then.

**Source:** the definition of this crate.

## leaped_halton_point

**Calculates:** the Halton point of index `n * leap`.

**Equation:** `m = n * leap` (a `u128` product), and `x_j = phi_(p_j)(m)`, truncated toward zero to `T`.

**Steps in the code:** check `1 <= out.len() <= 1000`, then `leap >= 1`. If `m` fits in `u64`, return `halton_point(m)`. Otherwise compute the exact radical inverse of `m` in each base `p_j`, in `u128`; the digit loop stops with failure when the denominator would exceed `p_j * 2^64`. If any coordinate fails, return an error before `out` is written.

**Range and errors:** in this order: `InvalidInput` named `out` (length), `leap` (0), `n` (when `n * leap` is too large for the denominator bound).

**Source:** the definition. The leap `n * leap` is the one of Kocis and Whiten (1997), who name a prime leap; it was not read for this entry, and this function does not require a prime leap.

## permuted_radical_inverse

**Calculates:** the radical inverse of `n` in a prime base `b <= 251`, with a Fisher-Yates permutation of each digit.

**Equation:** for the digit position `i`, start with the identity table `T[0..b-1]`. Let `s = mix64(seed ^ mix64(i))`. For `t = b - 1` down to 1: `h = mix64(s ^ t)`, `r = floor(h (t + 1) / 2^64)`, and swap `T[t]` and `T[r]` (so `0 <= r <= t`). The permuted digit is `T[d_i]`. The result is `(sum over i of T_i[d_i] b^(J-1-i)) / b^J`, truncated toward zero to `T`.

**Steps in the code:** check that `b` is at most 251 and in the prime table. Loop over the positions while `den < 2^64`: build the table, take the lowest digit of the index, add its image to `num` as `num * b + digit`.

**Range and errors:** `InvalidInput` named `base` for any other base. Every `n` and `seed` is valid. The table has 256 entries, so `b <= 251` fits.

**Source:** the definition of this crate. The mapping from a hash to `r` is its own choice; no claim is made about the exact uniformity of the permutations.

## permuted_halton_point

**Calculates:** the Halton point with Fisher-Yates digit permutations.

**Equation:** `x_j = permuted_radical_inverse(n, p_j, dimension_seed(seed, j))`.

**Steps in the code:** check `1 <= out.len() <= 54`, then fill each slot in order.

**Range and errors:** `InvalidInput` named `out` when `out.len()` is 0 or above 54.

**Source:** the definition of this crate.
