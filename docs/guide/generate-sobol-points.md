# Generate Sobol points

Generate dimensionless Sobol sequence coordinates in `[0, 1)` with `sobol_point`, or retain 64-bit fixed-point numerators with `sobol_point_u64`.
The Sobol (1967) sequence uses the Bratley and Fox (1988) direction-number recurrence and this crate's own direction numbers.
These are not Joe–Kuo numbers; high-dimensional quality is not tuned ([design point Q8](../../PLAN.md)).

## Convert fixed-point Sobol coordinates to floats

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.
It prints both the fixed-point integers and the dimensionless float coordinates.

```rust
use ricemath_qmc::{sobol_point, sobol_point_u64, unit_from_u64};
use std::io::Write;
let n = 6_u64; // Dimensionless, natural-order index.
let mut fixed = [0_u64; 2]; // Each integer represents coordinate * 2^64.
let mut point = [0.0_f64; 2];
sobol_point_u64(n, &mut fixed)?;
sobol_point(n, &mut point)?;
for (bits, x) in fixed.iter().zip(point.iter()) {
    assert_eq!(unit_from_u64::<f64>(*bits).to_bits(), x.to_bits());
}
assert!(sobol_point::<f64>(n, &mut []).is_err());
assert!(unit_from_u64::<f32>(u64::MAX) < 1.0);
let mut output = std::io::stdout().lock();
writeln!(
    output,
    "Sobol fixed = {fixed:?}; coordinates = {point:?} (dimensionless)"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose valid inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` | Index, dimensionless | Any `u64`, including zero | Larger integers do not fit the API type |
| `out.len()` | Coordinates per point | `1..=1000` | `InvalidInput` |
| `unit_from_u64` input | Fixed-point ticks of `2^-64` | Any `u64` | Larger integers do not fit the API type |
| Float output | Dimensionless coordinates | `f32` or `f64` | Other types do not implement `Float` |

## Handle invalid dimensions

Propagate errors with `?`, or match `Error::InvalidInput { name, .. }` and provide a nonempty slice of at most 1000 coordinates.
Input checks finish before output mutation; `unit_from_u64` cannot fail.

## Understand direction numbers and float limits

The [validation report](../validation-report.json) records `worst = 0` for 3242 `sobol_point_u64` integer rows and 3242 `sobol_point` rows per float type.
These measurements validate the crate's definitions, not agreement with other libraries' direction numbers.
The index is in natural order, not Gray-code order; coordinate zero equals `van_der_corput(n)` and index zero is the origin.
Convert fixed-point values with `unit_from_u64`, rather than ordinary integer-to-float division.
The conversion truncates; the maximum `u64` becomes `1 - 2^-24` in `f32` or `1 - 2^-53` in `f64`, never 1 ([Q2](../../PLAN.md)).
Cached table variants have separate tests and no separate accuracy measurements in this report.

## Related

- [Compute radical inverses and van der Corput](compute-radical-inverse.md).
- [Generate Halton and Hammersley points](generate-halton-and-hammersley-points.md).
- [Function index](../../README.md#find-a-function) for `owen_sobol_point`, `sobol_point_with`, and `sobol_points_with`; specs: [float](../../spec/sobol.yaml), [fixed-point](../../spec/sobol_u64.yaml), [cached tables](../../spec/sobol_table.yaml).
