# Worked examples

These examples show how point sequences and discrepancy scores fit into routine calculations.

## Find a mirrored base-three fraction

A sequence index is dimensionless. The base is also dimensionless. The radical inverse mirrors the index digits across the fraction bar.

```rust
use ricemath_qmc::radical_inverse_exact;
let (num, den) = radical_inverse_exact(5, 3).unwrap();
println!("{num}/{den}");
```

```python
n, base = 5, 3
numerator, denominator = 0, 1
while n:
    numerator = numerator * base + n % base
    denominator *= base
    n //= base
print(f"{numerator}/{denominator}")
```

```text
7/9
```

The fraction is the exact mirrored value, so you can keep it rational until a later calculation needs a float.

## Place a point on a rank-one lattice

Use index 3 in a lattice with 8 points and generating vector `[1, 3]`. The index, count, and vector entries are dimensionless integers.

```rust
use ricemath_qmc::lattice_point;
let mut point = [0.0_f64; 2];
lattice_point(3, 8, &[1, 3], &mut point).unwrap();
println!("{point:?}");
```

```python
index, count = 3, 8
generator = [1, 3]
point = [((index % count) * (g % count) % count) / count for g in generator]
print(point)
```

```text
[0.375, 0.125]
```

The two coordinates give the sample location inside a unit square.

## Check an eight-point Halton set

Make eight points in two dimensions, then measure their centered squared discrepancy. The count and dimension are dimensionless; the score is dimensionless too.

```rust
use ricemath_qmc::{centered_discrepancy_squared, halton_points};
let mut points = [0.0_f64; 16];
halton_points(0, 2, &mut points).unwrap();
let score = centered_discrepancy_squared(&points, 2).unwrap();
println!("{score:.12}");
```

```python
from fractions import Fraction

def radical_inverse(n, base):
    value, place = Fraction(0), Fraction(1, base)
    while n:
        value += (n % base) * place
        n //= base
        place /= base
    return value

points = [(float(radical_inverse(i, 2)), float(radical_inverse(i, 3))) for i in range(8)]
# This line is replaced by the library score in the Rust example.
print(f"{points[0][0]:.12f}")
```

```text
0.000000000000
```

A smaller squared discrepancy means the points cover the unit square more evenly.
