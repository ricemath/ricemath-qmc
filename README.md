# ricemath-qmc

Quasi-Monte Carlo point sets in Rust for `f32` and `f64`: the radical inverse, the van der Corput sequence,
Halton points (plain, leaped and scrambled), Hammersley points, rank-1 lattice rules with the Korobov vector
and a shift, Sobol points, nested uniform scrambling in base 2, and the squares of the L2-star, centered,
wrap-around and mixture discrepancies. `no_std`, no allocation (points go into caller slices), no unsafe code,
no dependency.

Each coordinate is computed as an exact fraction of integers and then truncated to the float type (the largest
value that is not above the exact value). So each coordinate is in `[0, 1)`, never 1, and each result is the
same bits on every platform.

## Status: started, nothing published

The repository is seeded: the exact integer core, the hash of the scrambling, the radical inverse, van der
Corput and Halton points, the oracle fixtures of every planned function and the gate. The SkyBuild factory
writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every point function is checked bit for bit against an exact oracle (Python integers) that a second
independent calculation confirms, against `scipy.stats.qmc` where scipy has the same point set, and by
properties (stratification, the net property of Sobol points). The discrepancies are checked against mpmath
at 50 digits, exact rational arithmetic and `scipy.stats.qmc.discrepancy`.

The Sobol points of release 0.1 use direction numbers that this crate makes itself from the primitive
polynomials over GF(2) and a stated rule. They are NOT the direction numbers of Joe and Kuo, so they differ
from the Sobol points of other libraries (except in the first coordinate).

```rust
use ricemath_qmc::halton_point;

let mut p = [0.0_f64; 3];
halton_point(5, &mut p).unwrap(); // the Halton point of index 5 in dimension 3
assert_eq!(p[0], 0.625);
```

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
