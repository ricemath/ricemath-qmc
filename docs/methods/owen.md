# Methods of src/owen.rs

## owen_scramble_u64

**Calculates:** a nested scramble of a 64-bit fixed-point number `x` (the binary digits of a number in `[0, 1)`).

**Equation:** let `x_1 x_2 ... x_64` be the bits of `x`, from the most significant. For `j = 0, ..., 63` the output bit `j+1` is `x_(j+1) xor f_j`, with `f_j = mix64(seed ^ mix64(key_j)) >> 63`, and `key_j = P_j | 2^j`, where `P_j` is the integer made of the first `j` bits of `x` (`P_0 = 0`). So the flip of a bit depends on the bits above it, and on nothing else of `x`. Each `key_j` is different for each pair `(j, P_j)`, because `P_j < 2^j`.

**Steps in the code:** a loop of 64 turns, with `y = x` at the start. In turn `j`: form `P_j` as `x >> (64 - j)` (0 when `j = 0`), form `key`, hash it, take the top bit of the hash, and xor it into bit `63 - j` of `y`.

**Range and errors:** every `x` and `seed` is valid. It never fails. For a fixed seed the map is a bijection of `u64` (each bit is flipped by a value that depends on the bits above it only).

**Source:** the definition of this crate. Owen (1995) names the nested uniform scrambling; it was not read for this entry. This entry makes no claim about the distribution of the output.

## owen_van_der_corput

**Calculates:** a van der Corput point with nested scrambling.

**Equation:** `y = owen_scramble_u64(rev64(n), seed) / 2^64`, truncated toward zero to `T`, with `rev64` as in `van_der_corput`.

**Steps in the code:** reverse the bits of `n`, scramble, convert with `unit_from_fixed`.

**Range and errors:** every `n` and `seed` is valid. It never fails. The result is in `[0, 1)`.

**Source:** the definition of this crate; it composes `van_der_corput` and `owen_scramble_u64`.
