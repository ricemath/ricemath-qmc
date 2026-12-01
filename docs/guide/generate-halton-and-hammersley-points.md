# Generate Halton and Hammersley points

Generate dimensionless Halton sequence points or a fixed-size Hammersley point set in `[0, 1)` using caller-owned slices.
Halton (1960) uses successive prime bases; Hammersley (1960) starts with the index divided by the set size.
Use `halton_points` for consecutive rows and `leaped_halton_point` for the Kocis and Whiten (1997) leaped sequence.

## Fill Halton rows and compute a Hammersley point

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.
It prints the row-major batch and the Hammersley point.

```rust
use ricemath_qmc::{halton_point, halton_points, hammersley_point, leaped_halton_point};
use std::io::Write;
let dim = 2; // Coordinates per point, dimensionless.
let mut points = [0.0_f64; 8]; // Four rows of two coordinates.
halton_points(0, dim, &mut points)?;
let mut point = [0.0_f64; 2];
halton_point(1, &mut point)?;
assert_eq!(points.get(2..4), Some(point.as_slice()));
leaped_halton_point(1, 1, &mut point)?;
assert_eq!(points.get(2..4), Some(point.as_slice()));
hammersley_point(1, 4, &mut point)?;
assert!(hammersley_point(4, 4, &mut point).is_err());
halton_points::<f64>(u64::MAX, dim, &mut [])?;
let mut output = std::io::stdout().lock();
writeln!(
    output,
    "Halton rows = {points:?}; Hammersley = {point:?} (dimensionless)"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose valid inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| Halton `n`, batch `start` | Index, dimensionless | Any `u64`; batch last index must fit | Batch overflow: `InvalidInput` |
| Dimension | Coordinates per point | `1..=1000` | `InvalidInput` |
| Batch `out` | Dimensionless coordinates | Length divisible by `dim`; empty allowed | Incomplete rows: `InvalidInput` |
| Hammersley `n_points`, `i` | Count, index | `1..=u64::MAX`, `i < n_points` | `InvalidInput` |
| Leaped `n`, `leap` | Index, integer stride | Any `u64` index; positive `u64` leap; coordinate denominators must fit the documented bound | `InvalidInput` |

## Handle invalid shapes and indices

Propagate `Error` with `?`, or match `Error::InvalidInput { name, .. }` to correct the named input.
Checks finish before output mutation. Resize incomplete batch rows or reduce the starting index if the last index overflows.
For leaped Halton, each reversed-digit denominator must be at most `base * 2^64`; some index products above `u64::MAX` are accepted (see [rustdoc](../../src/permuted.rs)).

## Understand accuracy and avoid layout mistakes

The [validation report](../validation-report.json) records `worst = 0` in both float types: 4962 rows each for `halton_point`, 52 for `halton_points`, 94 for `hammersley_point`, and 192 for `leaped_halton_point`.
[Design point Q2](../../PLAN.md) requires exact fractions truncated to the chosen float type; `f32` retains fewer bits than `f64`.
The batch is row-major; `dim` is not the point count. Halton index zero is the origin.
Changing a Hammersley set size changes its first coordinate; in dimension one it is only `i / n_points`.

## Related

- [Compute radical inverses](compute-radical-inverse.md) with `radical_inverse` or `van_der_corput`.
- [Generate Sobol points](generate-sobol-points.md); [function index](../../README.md#find-a-function) for `scrambled_halton_point`.
- Specs: [Halton](../../spec/halton.yaml), [batches](../../spec/halton_points.yaml), [Hammersley](../../spec/hammersley.yaml), [leaped Halton](../../spec/leaped_halton.yaml).
