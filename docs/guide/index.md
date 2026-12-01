# Quasi-Monte Carlo how-to guides

Choose a Rust quasi-Monte Carlo (QMC) function to generate dimensionless low-discrepancy points or measure squared L2 discrepancy.
The groups below follow [What you can compute](../../README.md#what-you-can-compute) in the README.

## What you can compute

- [Compute radical inverses and van der Corput sequences](compute-radical-inverse.md): reverse base digits into an exact fraction or a truncated float coordinate.
- [Generate Halton and Hammersley points](generate-halton-and-hammersley-points.md): fill prime-base sequence points, leaped Halton points, consecutive batches or fixed-size Hammersley sets.
- [Generate Sobol points](generate-sobol-points.md): compute natural-order points as fixed-point integers or floats with the crate's own direction numbers.
- [Generate rank-1 lattice points](generate-rank-1-lattice-points.md): supply a generating vector, build a Korobov vector or apply a Cranley–Patterson shift.
- [Scramble quasi-Monte Carlo points](scramble-quasi-monte-carlo-points.md): apply affine Halton digit permutations or hash-based Owen nested uniform scrambling with a seed.
- [Compute point-set discrepancy](compute-point-set-discrepancy.md): measure squared L2-star, centered, wrap-around or mixture discrepancy of row-major points.

## Which function do I need?

| Question or synonym | Function | Guide |
|---|---|---|
| How do I reverse base digits or keep an exact radical inverse fraction? | `radical_inverse`, `radical_inverse_exact` | [Radical inverse](compute-radical-inverse.md) |
| How do I generate a base-2 van der Corput (VDC) sequence? | `van_der_corput` | [Van der Corput](compute-radical-inverse.md) |
| How do I generate prime-base Halton points or fill a batch? | `halton_point`, `halton_points` | [Halton](generate-halton-and-hammersley-points.md) |
| How do I skip indices with a Halton stride or leap? | `leaped_halton_point` | [Leaped Halton](generate-halton-and-hammersley-points.md) |
| How do I make a fixed-size Hammersley point set? | `hammersley_point` | [Hammersley](generate-halton-and-hammersley-points.md) |
| How do I generate Sobol sequence points or keep fixed-point coordinates? | `sobol_point`, `sobol_point_u64` | [Sobol](generate-sobol-points.md) |
| How do I convert fixed-point ticks into a float below one? | `unit_from_u64` | [Fixed-point conversion](generate-sobol-points.md) |
| How do I use a cached Sobol direction table or fill a cached batch? | `sobol_point_with`, `sobol_point_u64_with`, `sobol_points_with` | [Sobol and cached-table references](generate-sobol-points.md) |
| How do I generate a rank-1 lattice rule or Korobov vector? | `lattice_point`, `korobov_generator` | [Lattice rules](generate-rank-1-lattice-points.md) |
| How do I shift a lattice modulo one (Cranley–Patterson shift)? | `shifted_lattice_point` | [Shifted lattice](generate-rank-1-lattice-points.md) |
| How do I scramble Halton digits with a reproducible seed? | `scrambled_radical_inverse`, `scrambled_halton_point` | [Affine digit scrambling](scramble-quasi-monte-carlo-points.md) |
| How do I apply Owen nested uniform scrambling to base-2 coordinates or Sobol points? | `owen_scramble_u64`, `owen_van_der_corput`, `owen_sobol_point` | [Owen scrambling](scramble-quasi-monte-carlo-points.md) |
| How do I measure uniformity using Warnock L2-star or centered discrepancy (CD)? | `l2_star_discrepancy_squared`, `centered_discrepancy_squared` | [Squared discrepancy](compute-point-set-discrepancy.md) |
| How do I measure periodic or wrap-around discrepancy (WD), or mixture discrepancy (MD)? | `wrap_around_discrepancy_squared`, `mixture_discrepancy_squared` | [Periodic and mixture discrepancy](compute-point-set-discrepancy.md) |

All README task groups have a guide page. See the [function index](../../README.md#find-a-function) for the full API and [validation report](../validation-report.json) for fixture measurements.
