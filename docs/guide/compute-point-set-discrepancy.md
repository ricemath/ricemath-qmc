# Compute point-set discrepancy

Compute dimensionless squared L2-star, centered L2, wrap-around L2 or mixture discrepancy to measure the uniformity of a quasi-Monte Carlo point set.
The methods are Warnock's L2-star formula (1972), Hickernell's centered and wrap-around discrepancies (1998), and Zhou, Fang and Ning's mixture discrepancy (2013).
Every function here returns a square.

## Measure four discrepancies of row-major Halton points

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.
It prints all four dimensionless squared discrepancies for the same point set.

```rust
use ricemath_qmc::{
    centered_discrepancy_squared, halton_points, l2_star_discrepancy_squared,
    mixture_discrepancy_squared, wrap_around_discrepancy_squared,
};
use std::io::Write;
let dim = 2; // Coordinates per point, not the number of points.
let mut points = [0.0_f64; 16]; // Eight contiguous rows.
halton_points(0, dim, &mut points)?;
let l2_star = l2_star_discrepancy_squared(&points, dim)?;
let centered = centered_discrepancy_squared(&points, dim)?;
let wrap_around = wrap_around_discrepancy_squared(&points, dim)?;
let mixture = mixture_discrepancy_squared(&points, dim)?;
assert!([l2_star, centered, wrap_around, mixture].iter().all(|x| x.is_finite()));
assert!(l2_star_discrepancy_squared(&points, 0).is_err());
assert!(centered_discrepancy_squared(&points[..3], dim).is_err());
assert!(wrap_around_discrepancy_squared(&[f64::NAN], 1).is_err());
assert!(mixture_discrepancy_squared(&[0.0_f64, 1.0], 1)?.is_finite());
let mut output = std::io::stdout().lock();
writeln!(output, "squared discrepancies: L2-star={l2_star}, centered={centered}, wrap-around={wrap_around}, mixture={mixture}")?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose valid inputs and a discrepancy

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `dim` | Coordinates per point | Positive `usize`; no dimension cap | Zero: `InvalidInput` |
| `points` length | Coordinate count | Nonzero multiple of `dim`; no point-count cap | Empty or incomplete rows: `InvalidInput` |
| Coordinates | Dimensionless | Finite `f32` or `f64` in `[0, 1]`, including both endpoints | `InvalidInput` |

Use `l2_star_discrepancy_squared` for L2-star, `centered_discrepancy_squared` for centered uniformity, `wrap_around_discrepancy_squared` for periodic uniformity, or `mixture_discrepancy_squared` for mixture discrepancy.
The scipy method names in the specs are `L2-star`, `CD`, `WD` and `MD` respectively.
Scipy returns the root for `L2-star`; this crate returns its square. For the other three, both return squares.

## Handle invalid coordinates and shapes

Propagate `Error` with `?`, or match `Error::InvalidInput { name, .. }`.
Checks reject zero dimension first, then invalid slice length, then invalid coordinates.
Store point `i` in `points[i * dim..(i + 1) * dim]`; a column-major slice measures a different set.
These functions accept coordinate 1 even though the point generators return values below 1.

## Understand float error and work limits

The [validation report](../validation-report.json) measures 12 rows per function and float type, with route X comparisons for each.
Its `worst` values are error divided by `epsilon * scale`, not absolute error or a bound for arbitrary inputs.
[Design point Q9](../../PLAN.md) and the specs use row bounds `k * epsilon * scale`, comparing with mpmath at 50 digits and scipy reference values.
Float cancellation can produce a small negative result; the formulas do not clamp it to zero. Do not require exact nonnegativity for arbitrary inputs.
Work is proportional to `n * n * dim` for `n` points. No size cap does not imply bounded work or a finite result for every dimension.
The values measure point-set uniformity, not a measured integration-error bound.

## Related

- [Generate Halton and Hammersley points](generate-halton-and-hammersley-points.md); [generate rank-1 lattice points](generate-rank-1-lattice-points.md).
- [Guide index](index.md); [function index](../../README.md#find-a-function).
- Specs: [L2-star](../../spec/l2_star_discrepancy.yaml), [centered](../../spec/centered_discrepancy.yaml), [wrap-around](../../spec/wrap_around_discrepancy.yaml), [mixture](../../spec/mixture_discrepancy.yaml).
