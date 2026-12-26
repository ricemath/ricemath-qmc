# Methods of src/hash.rs

All arithmetic is on `u64`, modulo 2^64. Neither function can fail.

## mix64

**Calculates:** a 64-bit mixer. It maps each `u64` key to another `u64` value. It is a bijection and not a cryptographic hash.

**Equation** (all values are `u64`, wrapping):

```text
z0 = x + 0x9E3779B97F4A7C15
z1 = (z0 ^ (z0 >> 30)) * 0xBF58476D1CE4E5B9
z2 = (z1 ^ (z1 >> 27)) * 0x94D049BB133111EB
mix64(x) = z2 ^ (z2 >> 31)
```

**Steps in the code:** one wrapping add, then two rounds of "xor with a right shift, wrapping multiply", then a last xor with a right shift. There is no branch and no loop.

**Range and errors:** every `u64` is valid. Each step is a bijection of `u64` (the added constant and both multipliers are odd, xor with a shift is invertible), so the whole function is a bijection.

**Source:** these are the constants of the output step of the SplitMix64 generator as they are commonly given. The paper of Steele, Lea and Flood (2014) names the generator. It was not read, so the constants are not traced to a source: the function stays in the gap list.

## dimension_seed

**Calculates:** the seed of coordinate `j` from the caller seed.

**Equation:** `dimension_seed(seed, j) = mix64(seed ^ mix64(j + 1))`, with `j` as a `u64` and `j + 1` wrapping.

**Steps in the code:** one `mix64` of `j + 1`, one xor with `seed`, one more `mix64`. The offset 1 makes the inner key nonzero for `j = 0`.

**Range and errors:** every `seed` and every `j` is valid. It never fails.

**Source:** the definition of this crate (design point Q3 of `PLAN.md`). The quality of the result rests on `mix64`.
