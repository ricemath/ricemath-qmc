# Benchmarks of the batch functions

This page shows the time of the four batch discrepancy functions.
Each table cell is the best of five rounds, in nanoseconds for one element.
One element is one point set of 8 points and 2 dimensions, in `f64`.

- Processor family: Intel Xeon E5-2699 v4 (Broadwell, x86-64 with AVX2).
- Compiler: rustc 1.100.1, release profile.
- The `avx2` column uses the optional feature `simd`.

The gain is smaller than a count of lanes suggests.
The batch with the AVX2 kernel is 1.2 to 1.9 times faster than the loop.
The batch with the scalar kernel is not faster than the loop.
It has the same speed, within the noise of the run.
The ARM64 (NEON) kernel was not measured here.

| function | elements | scalar loop | batch scalar kernel | batch avx2 kernel |
| --- | --- | --- | --- | --- |
| l2_star_discrepancy_squared | 64 | 314.9 | 319.9 | 172.3 |
| l2_star_discrepancy_squared | 1000 | 322.2 | 330.0 | 170.0 |
| l2_star_discrepancy_squared | 100000 | 340.8 | 321.7 | 177.7 |
| centered_discrepancy_squared | 64 | 367.1 | 401.2 | 213.5 |
| centered_discrepancy_squared | 1000 | 371.1 | 388.5 | 213.6 |
| centered_discrepancy_squared | 100000 | 374.5 | 392.1 | 216.4 |
| wrap_around_discrepancy_squared | 64 | 269.8 | 266.1 | 194.8 |
| wrap_around_discrepancy_squared | 1000 | 270.9 | 270.4 | 196.0 |
| wrap_around_discrepancy_squared | 100000 | 273.1 | 269.2 | 198.1 |
| mixture_discrepancy_squared | 64 | 421.0 | 430.7 | 233.1 |
| mixture_discrepancy_squared | 1000 | 420.4 | 432.7 | 237.0 |
| mixture_discrepancy_squared | 100000 | 457.6 | 434.3 | 246.7 |

## Repeat the measurement

Run these two commands. The first gives the scalar columns. The second gives the `avx2` column.

```sh
cargo bench --offline --bench batch
cargo bench --offline --bench batch --features simd
```

Each output line is `function | elements | loop | batch | kernel`.
Results change with the processor and the load. Run on a quiet system.
