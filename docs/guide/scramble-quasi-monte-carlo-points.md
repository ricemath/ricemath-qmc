# Scramble quasi-Monte Carlo points

Scramble dimensionless Halton, van der Corput or Sobol points in `[0, 1)` with affine digit permutations or hash-based Owen nested uniform scrambling.
The Halton affine rule is this crate's own; Owen (1995) names the nested uniform method.
Keep the same seed across indices of one sequence.

## Generate seeded Halton and Owen-scrambled Sobol points

Run this body in a function returning `Result<(), Box<dyn core::error::Error>>`.
It prints dimensionless scrambled coordinates and checks the fixed-point conversion.

```rust
use ricemath_qmc::{
    dimension_seed, owen_scramble_u64, owen_sobol_point, owen_van_der_corput,
    scrambled_halton_point, scrambled_radical_inverse, unit_from_u64,
};
use std::io::Write;
let n = 6_u64; // Dimensionless sequence index.
let seed = 77_u64; // Reuse this key across the sequence.
let mut halton = [0.0_f64; 2];
let mut sobol = [0.0_f64; 2];
scrambled_halton_point(n, seed, &mut halton)?;
owen_sobol_point(n, seed, &mut sobol)?;
let first = scrambled_radical_inverse::<f64>(n, 2, dimension_seed(seed, 0))?;
assert_eq!(halton[0].to_bits(), first.to_bits());
let fixed = owen_scramble_u64(n.reverse_bits(), seed);
let x = unit_from_u64::<f64>(fixed);
assert_eq!(x.to_bits(), owen_van_der_corput::<f64>(n, seed).to_bits());
assert!(halton.iter().all(|x| (0.0..1.0).contains(x)));
assert!(sobol.iter().all(|x| (0.0..1.0).contains(x)));
assert!(scrambled_radical_inverse::<f64>(n, 4, seed).is_err());
let mut output = std::io::stdout().lock();
writeln!(
    output,
    "scrambled Halton = {halton:?}; Owen Sobol = {sobol:?}; Owen VDC = {x}"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Choose valid inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `n`, `seed` | Index, integer key; dimensionless | Any `u64`, including zero | Larger integers do not fit the API type |
| Scrambled radical inverse `base` | Integer radix | First 1000 primes, 2 through 7919 | `InvalidInput` |
| Halton or Sobol `out.len()` | Coordinates per point | `1..=1000` | `InvalidInput` |
| `owen_scramble_u64` input | Fixed-point ticks of `2^-64` | Any `u64`; represents a coordinate, not an index | Infallible |
| Float output | Dimensionless coordinate | `f32` or `f64` | Other types do not implement `Float` |

## Handle invalid bases and dimensions

Propagate `Error` with `?`, or match `Error::InvalidInput { name, .. }` and correct the named input.
Fallible functions check inputs before changing output. Both scalar Owen functions are infallible.
Use `dimension_seed(seed, j)` when scrambling separate fixed-point coordinates; point functions derive coordinate seeds themselves.

## Understand scrambling and truncation

The [validation report](../validation-report.json) records `worst = 0`: 364 scrambled radical inverse, 1282 scrambled Halton, 90 Owen van der Corput and 1142 Owen Sobol rows per float type, plus 36 integer Owen scrambling rows.
These fixtures validate the crate's rules, not agreement with another library's scrambling or an integration-error bound.
[Design points Q2, Q5, Q7 and Q8](../../PLAN.md) define exact fractions and truncation; use `unit_from_u64` rather than rounded float division.
Halton uses affine permutations, not a uniform choice among all digit permutations; leading zero digits are scrambled too.
Owen scrambling uses the crate's own hash rule and is not cryptographic. Index zero need not give the origin.
Sobol uses the crate's own direction numbers, not Joe–Kuo numbers; high-dimensional quality is not tuned.

## Related

- [Generate plain Halton points](generate-halton-and-hammersley-points.md); [generate plain Sobol points](generate-sobol-points.md).
- [Guide index](index.md); [function index](../../README.md#find-a-function).
- Specs: [affine Halton](../../spec/scrambled_halton.yaml), [Owen fixed-point](../../spec/owen_scramble.yaml), [Owen van der Corput](../../spec/owen_van_der_corput.yaml), [Owen Sobol](../../spec/owen_sobol.yaml).
