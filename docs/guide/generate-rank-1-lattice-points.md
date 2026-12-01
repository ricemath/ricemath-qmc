# Generate rank-1 lattice points

Generate dimensionless rank-1 lattice rule points in `[0, 1)` with `lattice_point`, using a caller-supplied integer generating vector.
Use `korobov_generator` for powers of a multiplier modulo the point count, and `shifted_lattice_point` for a Cranley–Patterson shift modulo 1.
The specs name Korobov (1959), Hlawka (1962), Sloan and Joe (1994), and Cranley and Patterson (1976).

## Build a Korobov vector and shift a lattice point

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.
It prints the integer vector and the dimensionless unshifted and shifted coordinates.

```rust
use ricemath_qmc::{korobov_generator, lattice_point, shifted_lattice_point};
use std::io::Write;
let n_points = 8_u64; // Dimensionless point count and modulus.
let a = 3_u64; // Dimensionless Korobov multiplier.
let mut generator = [0_u64; 2];
korobov_generator(a, n_points, &mut generator)?;
let mut point = [0.0_f64; 2];
let mut shifted = [0.0_f64; 2];
lattice_point(1, n_points, &generator, &mut point)?;
lattice_point(1 + n_points, n_points, &generator, &mut shifted)?;
assert_eq!(point, shifted);
shifted_lattice_point(1, n_points, &generator, &[0.5, 0.25], &mut shifted)?;
assert!(shifted.iter().all(|x| (0.0..1.0).contains(x)));
assert!(lattice_point(1, 0, &generator, &mut point).is_err());
let mut output = std::io::stdout().lock();
writeln!(
    output,
    "generator = {generator:?}; lattice = {point:?}; shifted = {shifted:?}"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose valid inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` | Index, dimensionless | Any `u64`; repeats modulo `n_points` | Larger integers do not fit the API type |
| `n_points` | Count and modulus | `1..=u64::MAX` | Zero: `InvalidInput` |
| `a`, generator entries | Integers, dimensionless | Any `u64`; reduced modulo `n_points` | Larger integers do not fit the API type |
| Point `out` | Dimensionless coordinates | Nonempty; length equals generator length | Empty: `InvalidInput`; unequal: `LengthMismatch` |
| `shift` | Dimensionless offsets | Finite values in `[0, 1)`; length equals `out.len()` | `InvalidInput` for values; `LengthMismatch` for length |
| Korobov `out` | Integer residues | Any slice length, including zero | No length rejection |

## Handle invalid counts, lengths and shifts

Propagate `Error` with `?`, or match `InvalidInput { name, .. }` and `LengthMismatch { name, expected, got }` through `Error`.
Correct the named input; all checks finish before output mutation.
A shift of 1, NaN or infinity is invalid. Generate shifts outside this crate and supply them explicitly.

## Understand accuracy and avoid float mistakes

The [validation report](../validation-report.json) records `worst = 0` for 124 `lattice_point` and 90 `shifted_lattice_point` rows per float type, and 24 integer `korobov_generator` rows.
[Design points Q2 and Q6](../../PLAN.md) specify exact fractions truncated to `f32` or `f64`; `f32` retains fewer bits.
Shifts are first quantized down to multiples of `2^-64`, then added modulo 1; shifts below `2^-64` vanish.
Do not replace this with rounded float addition. Unitless point coordinates stay below 1.
A generating vector is supplied or built by powers, not searched for quality; coordinate residues are distinct when the generator entry is coprime to the modulus.

## Related

- [Generate Halton and Hammersley points](generate-halton-and-hammersley-points.md); [generate Sobol points](generate-sobol-points.md).
- [Function index](../../README.md#find-a-function) for squared discrepancy measurements.
- Specs: [rank-1 lattice](../../spec/lattice.yaml), [Korobov vector](../../spec/korobov.yaml), [Cranley–Patterson shift](../../spec/shifted_lattice.yaml).
