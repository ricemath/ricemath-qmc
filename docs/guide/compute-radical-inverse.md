# Compute radical inverses and van der Corput sequences

Compute a dimensionless radical inverse in `[0, 1)` with `radical_inverse`, or use `van_der_corput` for the base-2 van der Corput sequence.
Use `radical_inverse_exact` to keep the integer numerator and denominator.
The method reverses the index's base digits (van der Corput, 1935).

## Compute an exact fraction and a float coordinate

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.
It prints the exact fraction and its dimensionless float coordinate.

```rust
use ricemath_qmc::{radical_inverse, radical_inverse_exact, van_der_corput};
use std::io::Write;
let n = 6_u64; // Dimensionless, zero-based index.
let base = 2_u32; // Integer radix.
let (num, den) = radical_inverse_exact(n, base)?;
let x = radical_inverse::<f64>(n, base)?;
assert_eq!(x.to_bits(), van_der_corput::<f64>(n).to_bits());
assert!(van_der_corput::<f32>(u64::MAX) < 1.0);
assert!(radical_inverse::<f64>(n, 1).is_err());
let mut output = std::io::stdout().lock();
writeln!(
    output,
    "radical inverse = {num}/{den} = {x} (dimensionless)"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose valid inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` | Index, dimensionless | Any `u64`, including zero | Larger integers do not fit the API type |
| `base` | Integer radix, dimensionless | `2..=u32::MAX` | `InvalidInput` for base 0 or 1 |
| Output type | Dimensionless coordinate | `f32` or `f64` | Other types do not implement `Float` |

## Handle invalid bases

Propagate errors with `?`, as above, or match `Error::InvalidInput { name, .. }` and correct `base`.
`van_der_corput` and the fixed-point conversion `unit_from_u64` are infallible.
Index zero gives zero; the exact fraction is `(0, 1)` and fractions need not be reduced.

## Understand truncation and float limits

The [validation report](../validation-report.json) records `worst = 0` for both float types: 302 rows each for `radical_inverse` and 30 each for `van_der_corput`; 602 integer rows cover `radical_inverse_exact`.
These are fixture measurements, not a sampling-error bound.
[Design point Q2](../../PLAN.md) specifies the largest representable value not above the exact fraction, rather than round-to-nearest division.
At `u64::MAX`, base-2 output is `1 - 2^-24` for `f32` and `1 - 2^-53` for `f64`, never 1.
Do not confuse a sequence index with the fixed-point numerator accepted by `unit_from_u64`.

## Related

- [Generate Halton and Hammersley points](generate-halton-and-hammersley-points.md).
- [Generate Sobol points](generate-sobol-points.md) and convert with `unit_from_u64`.
- [Function index](../../README.md#find-a-function); specs: [radical inverse](../../spec/radical_inverse.yaml), [exact fraction](../../spec/radical_inverse_exact.yaml), [van der Corput](../../spec/van_der_corput.yaml).
