# ricemath-qmc

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> d52e36ee00c0f0ba36cfdec48bbeb2f7622c17ec

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly than random points. These points are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. For example, a builder wants to test a roof design. The builder picks 1000 combinations of span, slope and load. The points cover the range of combinations without big gaps. A person who writes software uses the library, for example an engineer, a scientist or a data analyst. The library gives the same points on every computer. It needs no other library.

This Rust crate calculates quasi-Monte Carlo (QMC) points and point-set discrepancies.
It uses the van der Corput, Halton, Hammersley, Sobol and rank-1 lattice methods.
It also scrambles points and calculates squared L2 discrepancies.
All results are dimensionless.

- `no_std` without the default `std` feature.
- No dependencies, no allocation and no unsafe code.
- `f32` and `f64`.
- Point coordinates have the same bits on every platform.
- MATLAB/Octave functions: [docs/matlab.md](docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)
- [Excel add-in](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md)
- Ada package (Alire `ricemath_qmc`): [docs/ada.md](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md).

## Install

Run this command in your project:

```sh
cargo add ricemath-qmc
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-qmc = "0.1"
```

For `no_std`, use `ricemath-qmc = { version = "0.1", default-features = false }`.

For Perl, install [Math::RiceMath::Qmc](https://metacpan.org/pod/Math::RiceMath::Qmc) with `cpanm Math::RiceMath::Qmc`.
See the [Perl install guide](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) for the required C library.

- Supported Rust: version 1.85 or newer (edition 2024).
- Released versions on crates.io: 0.1.0 and 0.1.1 (both 2026-12-08).
- Platforms: the point functions give the same bits on every platform. The release tests run on Linux x86_64 and aarch64, macOS arm64 and Windows x86_64. They also run on the big-endian s390x and the riscv64 targets. The crate builds for `thumbv7em-none-eabihf` (no operating system).

The package name has a hyphen. Rust code imports `ricemath_qmc`:

```text
use ricemath_qmc::halton_points;
```

## Quick start

Each example is the body of a function that returns `Result<(), Error>`.
The `?` sign passes an error to the caller.
A test in [tests/doc_examples.rs](https://github.com/ricemath/ricemath-qmc/blob/main/tests/doc_examples.rs) runs each example and compares its printed result with the text below it.

This example writes consecutive Halton points into your slice.
Then it calculates their centered discrepancy.

```rust
use ricemath_qmc::{Error, centered_discrepancy_squared, halton_points};
let dim = 2;
let mut points = [0.0_f64; 16];
halton_points(0, dim, &mut points)?;
assert!(points.iter().all(|x| (0.0..1.0).contains(x)));
let squared = centered_discrepancy_squared(&points, dim)?;
assert!(squared.is_finite());
assert!(squared >= 0.0);
let count = points.len() / dim;
assert_eq!(count, 8);
println!("{count} points, squared discrepancy {squared:.6}");
Ok::<(), Error>(())
```

```text
8 points, squared discrepancy 0.024197
```

This example shows an error.
A base of 1 is not valid, so the function gives an error and no value.

```rust
use ricemath_qmc::{Error, radical_inverse};
match radical_inverse::<f64>(5, 1) {
    Ok(x) => println!("value {x}"),
    Err(error) => println!("error: {error}"),
}
Ok::<(), Error>(())
```

```text
error: invalid input base: must be at least 2
```

## What you can calculate

- [Compute radical inverses and van der Corput sequences](https://github.com/ricemath/ricemath-qmc/blob/main/docs/guide/compute-radical-inverse.md), including exact integer fractions.
- [Generate Halton and Hammersley points](https://github.com/ricemath/ricemath-qmc/blob/main/docs/guide/generate-halton-and-hammersley-points.md), including leaped Halton and batches.
- [Generate Sobol points](https://github.com/ricemath/ricemath-qmc/blob/main/docs/guide/generate-sobol-points.md), including fixed-point values and caller-owned cached tables.
- [Generate rank-1 lattice points](https://github.com/ricemath/ricemath-qmc/blob/main/docs/guide/generate-rank-1-lattice-points.md) with Korobov vectors and Cranley–Patterson shifts.
- [Scramble quasi-Monte Carlo points](https://github.com/ricemath/ricemath-qmc/blob/main/docs/guide/scramble-quasi-monte-carlo-points.md) with affine Halton digits or hash-based Owen scrambling.
- [Compute point-set discrepancy](https://github.com/ricemath/ricemath-qmc/blob/main/docs/guide/compute-point-set-discrepancy.md): squared L2-star (Warnock), centered, wrap-around and mixture discrepancies.

To select a page, use the [guide index and "Which function do I need?" map](https://github.com/ricemath/ricemath-qmc/blob/main/docs/guide/index.md).

## Functions

This table is the index of the public functions that the crate root re-exports.
Each name links to its section below.
All quantities are dimensionless. Indices, counts, bases, seeds and generator entries are integers.
Float coordinates are in `[0, 1)`. A fixed-point integer represents its value divided by `2^64`.
Point functions that write a slice return `Result<(), Error>`.
Discrepancy batches return `Result<(), BatchError>` and write one `Result<T, Error>` per lane. The table gives the content of the output.
Other functions that can fail return `Result<value, Error>`.

- [`batch_kernel`](#batch_kernel): returns Kernel name; inputs None. Returns `"scalar"`.
- [`l2_star_discrepancy_squared_batch`](#l2_star_discrepancy_squared_batch): returns Per-lane squared discrepancy or error; inputs Point-set slices and dimensions; output results. Equal slice lengths; no allocation.
- [`centered_discrepancy_squared_batch`](#centered_discrepancy_squared_batch): returns Per-lane squared discrepancy or error; inputs Point-set slices and dimensions; output results. Equal slice lengths; no allocation.
- [`wrap_around_discrepancy_squared_batch`](#wrap_around_discrepancy_squared_batch): returns Per-lane squared discrepancy or error; inputs Point-set slices and dimensions; output results. Equal slice lengths; no allocation.
- [`mixture_discrepancy_squared_batch`](#mixture_discrepancy_squared_batch): returns Per-lane squared discrepancy or error; inputs Point-set slices and dimensions; output results. Equal slice lengths; no allocation.
- [`radical_inverse_exact`](#radical_inverse_exact): returns `(num, den)`, exact unitless fraction; inputs `n`: index; `base`: integer radix. Reverses base digits; base at least 2.
- [`radical_inverse`](#radical_inverse): returns Unitless radical inverse; inputs `n`: index; `base`: integer radix. Exact fraction truncated to `f32` or `f64`.
- [`van_der_corput`](#van_der_corput): returns Unitless base-2 radical inverse; inputs `n`: index. Infallible; includes index zero.
- [`unit_from_u64`](#unit_from_u64): returns Unitless float `x / 2^64`, truncated; inputs `x`: fixed-point integer. Infallible; even the maximum input stays below 1.
- [`nth_prime`](#nth_prime): returns Integer prime base; inputs `j`: zero-based coordinate index. First 1000 primes, from 2 to 7919.
- [`halton_point`](#halton_point): returns Unitless coordinates in `out`; inputs `n`: index; `out.len()`: dimension. Prime bases; point zero is the origin.
- [`halton_points`](#halton_points): returns Unitless coordinates, row by row; inputs `start`: index; `dim`: coordinate count; `out`: slice. Consecutive points; empty output allowed.
- [`hammersley_point`](#hammersley_point): returns Unitless coordinates in `out`; inputs `i`: index; `n_points`: count; `out.len()`: dimension. First coordinate is `i / n_points`.
- [`scrambled_radical_inverse`](#scrambled_radical_inverse): returns Unitless scrambled radical inverse; inputs `n`: index; `base`: prime radix; `seed`: integer. Affine digit permutations; first 1000 prime bases only.
- [`scrambled_halton_point`](#scrambled_halton_point): returns Unitless coordinates in `out`; inputs `n`: index; `seed`: integer; `out.len()`: dimension. Per-coordinate seeds; affine digit permutations.
- [`leaped_halton_point`](#leaped_halton_point): returns Unitless coordinates in `out`; inputs `n`: index; `leap`: positive integer; `out.len()`: dimension. Halton at `n * leap`; denominator bounds apply.
- [`lattice_point`](#lattice_point): returns Unitless coordinates in `out`; inputs `n`: index; `n_points`: count; `generator`: integer vector. Rank-1 rule; index has period `n_points`.
- [`korobov_generator`](#korobov_generator): returns Integer residues in `out`; inputs `a`: integer multiplier; `n_points`: modulus/count. Powers of `a` modulo `n_points`; empty output allowed.
- [`shifted_lattice_point`](#shifted_lattice_point): returns Unitless shifted coordinates in `out`; inputs Lattice inputs; `shift`: unitless coordinate offsets. Shifts quantized down to multiples of `2^-64`, then added modulo 1.
- [`mix64`](#mix64): returns Mixed 64-bit integer; inputs `x`: integer. SplitMix64 output step; not a cryptographic hash.
- [`dimension_seed`](#dimension_seed): returns 64-bit integer seed; inputs `seed`: integer; `j`: coordinate index. Infallible coordinate seed derivation.
- [`owen_scramble_u64`](#owen_scramble_u64): returns Scrambled fixed-point integer; inputs `x`: fixed-point integer; `seed`: integer. Infallible hash-based nested uniform scrambling.
- [`owen_van_der_corput`](#owen_van_der_corput): returns Unitless scrambled base-2 radical inverse; inputs `n`: index; `seed`: integer. Infallible; nested uniform scrambling.
- [`sobol_point_u64`](#sobol_point_u64): returns Fixed-point integers in `out`; inputs `n`: index; `out.len()`: dimension. Natural index order; crate-defined direction numbers.
- [`sobol_point`](#sobol_point): returns Unitless coordinates in `out`; inputs `n`: index; `out.len()`: dimension. Truncated floats from the fixed-point Sobol values.
- [`SobolTable::new`](#soboltablenew): returns A `SobolTable` (direction numbers you own); inputs `dim`: active dimension. Needed by the cached Sobol functions; `1 <= dim <= min(D, 1000)`.
- [`sobol_point_u64_with`](#sobol_point_u64_with): returns Fixed-point integers in `out`; inputs `table`: cached directions; `n`: index; `out`: slice. Nonempty coordinate prefix of the table.
- [`sobol_point_with`](#sobol_point_with): returns Unitless coordinates in `out`; inputs `table`: cached directions; `n`: index; `out`: slice. Same natural-order values as `sobol_point`.
- [`sobol_points_with`](#sobol_points_with): returns Unitless coordinates, row by row; inputs `table`: cached directions; `start`: index; `count`: points. Output length must equal `count * table dimension`.
- [`owen_sobol_point`](#owen_sobol_point): returns Unitless scrambled coordinates in `out`; inputs `n`: index; `seed`: integer; `out.len()`: dimension. Per-coordinate hash-based Owen scrambling.
- [`l2_star_discrepancy_squared`](#l2_star_discrepancy_squared): returns Squared L2-star discrepancy (unitless); inputs `points`: unitless coordinates; `dim`: coordinate count. Warnock formula; returns the square.
- [`centered_discrepancy_squared`](#centered_discrepancy_squared): returns Squared centered L2 discrepancy (unitless); inputs `points`: unitless coordinates; `dim`: coordinate count. Hickernell centered discrepancy.
- [`wrap_around_discrepancy_squared`](#wrap_around_discrepancy_squared): returns Squared wrap-around L2 discrepancy (unitless); inputs `points`: unitless coordinates; `dim`: coordinate count. Hickernell periodic discrepancy.
- [`mixture_discrepancy_squared`](#mixture_discrepancy_squared): returns Squared mixture discrepancy (unitless); inputs `points`: unitless coordinates; `dim`: coordinate count. Zhou, Fang and Ning mixture discrepancy.

For the cached Sobol functions, make a table with `ricemath_qmc::sobol_table::SobolTable::<D>::new(dim)`.
It requires `1 <= dim <= min(D, 1000)`.
The type is public in its module. The crate root does not re-export it.

Sobol uses the direction numbers of this crate, in natural index order. Coordinate zero is van der Corput.
These numbers differ from the Joe–Kuo direction numbers in other libraries. The quality in high dimensions is not tuned.
Halton scrambling uses affine permutations of digits. It does not select uniformly from all digit permutations.

### `radical_inverse`

- **In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

- **Call:**

```rust,ignore
pub fn radical_inverse<T: Float>(n: u64, base: u32) -> Result<T, Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index. Limits: a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1).
  - `base` (`u32`, unit none (digit base)): the base of the digits. Limits: a whole number from 2 to 4294967295.

- **Result:** type `Result<T, Error>`. A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 gives 0.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `base` is below 2.
  - What to correct: change the input to fit the limits in the Inputs table.
  - `T` is `f32` or `f64`. The sealed trait `Float` is implemented for these two types only.

- **Example:**

```rust
use ricemath_qmc::{Error, radical_inverse};
let x = radical_inverse::<f64>(5, 3)?;
println!("{x}");
Ok::<(), Error>(())
```

```text
0.7777777777777777
```

- **Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### `radical_inverse_exact`

- **In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

- **Call:**

```rust,ignore
pub fn radical_inverse_exact(
    n: u64,
    base: u32,
) -> Result<(u128, u128), Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index. Limits: a whole number from 0 to 18446744073709551615.
  - `base` (`u32`, unit none (digit base)): the base of the digits. Limits: a whole number from 2 to 4294967295.

- **Result:** type `Result<(u128, u128), Error>`. A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.
  The pair `(u128, u128)` has no named fields: the first number is the numerator and the second is the denominator.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `base` is below 2.
  - What to correct: change the input to fit the limits in the Inputs table.
  - `Error` is `#[non_exhaustive]`. `InvalidInput { name: &'static str, reason: &'static str }` gives the input name and the reason. `LengthMismatch { name: &'static str, expected: usize, got: usize }` gives the slice name, the length that it must have and the length that it has. All fields are public. `Error` implements `Display`, `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `core::error::Error`.

- **Example:**

```rust
use ricemath_qmc::{Error, radical_inverse_exact};
let (num, den) = radical_inverse_exact(5, 3)?;
println!("{num}/{den}");
Ok::<(), Error>(())
```

```text
7/9
```

- **Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### `van_der_corput`

- **In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

- **Call:**

```rust,ignore
pub fn van_der_corput<T: Float>(n: u64) -> T
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index. Limits: a whole number from 0 to 18446744073709551615.

- **Result:** type `T`. A float (`f32` or `f64`) from 0 up to, but not including, 1.

- **Errors:** none. The function cannot fail.

- **Example:**

```rust
use ricemath_qmc::{Error, van_der_corput};
let x: f64 = van_der_corput(5);
println!("{x}");
Ok::<(), Error>(())
```

```text
0.625
```

- **Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### `unit_from_u64`

- **In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

- **Call:**

```rust,ignore
pub fn unit_from_u64<T: Float>(x: u64) -> T
```

- **Inputs:**

  - `x` (`u64`, unit fixed point: value times 2^64): a fixed-point number. Limits: a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64.

- **Result:** type `T`. A float (`f32` or `f64`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.

- **Errors:** none. The function cannot fail.

- **Example:**

```rust
use ricemath_qmc::{Error, unit_from_u64};
let x: f64 = unit_from_u64(1 << 63);
println!("{x}");
Ok::<(), Error>(())
```

```text
0.5
```

- **Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

### `nth_prime`

- **In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

- **Call:**

```rust,ignore
pub fn nth_prime(j: usize) -> Result<u32, Error>
```

- **Inputs:**

  - `j` (`usize`, unit count): place in the list. Limits: counted from 0, a whole number from 0 to 999.

- **Result:** type `Result<u32, Error>`. A prime number. Place 0 gives 2 and place 999 gives 7919.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `j` is 1000 or more.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, nth_prime};
let prime = nth_prime(9)?;
println!("{prime}");
Ok::<(), Error>(())
```

```text
29
```

- **Method:** It reads the number from a fixed table of the first 1000 primes.

### `halton_point`

- **In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

- **Call:**

```rust,ignore
pub fn halton_point<T: Float>(
    n: u64,
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: a whole number from 0 to 18446744073709551615.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the point. Its length is the dimension. Limits: from 1 to 1000.

- **Result:** type `Result<(), Error>`. The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: The length of `out` is 0 or above 1000. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, halton_point};
let mut point = [0.0_f64; 3];
halton_point(5, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.625, 0.7777777777777777, 0.039999999999999994]
```

- **Method:** It takes the radical inverse of the index in the prime base of each place.

### `halton_points`

- **In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

- **Call:**

```rust,ignore
pub fn halton_points<T: Float>(
    start: u64,
    dim: usize,
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `start` (`u64`, unit index (count from 0)): index of the first point. Limits: a whole number. The index of the last point must not pass 18446744073709551615.
  - `dim` (`usize`, unit count): the count of numbers in one point. Limits: from 1 to 1000.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the points. Limits: one point after another. Its length must be a multiple of `dim`. It can be empty.

- **Result:** type `Result<(), Error>`. The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, halton_points};
let mut points = [0.0_f64; 6];
halton_points(0, 2, &mut points)?;
println!("{points:?}");
Ok::<(), Error>(())
```

```text
[0.0, 0.0, 0.5, 0.3333333333333333, 0.25, 0.6666666666666666]
```

- **Method:** It calls the single-point rule for each row.

### `hammersley_point`

- **In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

- **Call:**

```rust,ignore
pub fn hammersley_point<T: Float>(
    i: u64,
    n_points: u64,
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `i` (`u64`, unit index (count from 0)): index of the point. Limits: a whole number below `n_points`.
  - `n_points` (`u64`, unit count): the total count of points in the set. Limits: a whole number from 1 to 18446744073709551615.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the point. Its length is the dimension. Limits: from 1 to 1000.

- **Result:** type `Result<(), Error>`. The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: The length of `out` is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, hammersley_point};
let mut point = [0.0_f64; 2];
hammersley_point(3, 8, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.375, 0.75]
```

- **Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### `leaped_halton_point`

- **In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

- **Call:**

```rust,ignore
pub fn leaped_halton_point<T: Float>(
    n: u64,
    leap: u64,
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: a whole number. The product of `n` and `leap` must not pass 18446744073709551615.
  - `leap` (`u64`, unit none (whole number)): the step. Limits: a whole number from 1 to 18446744073709551615.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the point. Its length is the dimension. Limits: from 1 to 1000.

- **Result:** type `Result<(), Error>`. The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, leaped_halton_point};
let mut point = [0.0_f64; 2];
leaped_halton_point(3, 5, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.9375, 0.25925925925925924]
```

- **Method:** It multiplies the index by the step and takes the Halton point at that index.

### `sobol_point_u64`

- **In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

- **Call:**

```rust,ignore
pub fn sobol_point_u64(n: u64, out: &mut [u64]) -> Result<(), Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: a whole number from 0 to 18446744073709551615.
  - `out` (`&mut [u64]`, unit same as the result): the list that receives the point. Its length is the dimension. Limits: from 1 to 1000.

- **Result:** type `Result<(), Error>`. One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: The length of `out` is 0 or above 1000. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, sobol_point_u64};
let mut point = [0_u64; 2];
sobol_point_u64(3, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[13835058055282163712, 4611686018427387904]
```

- **Method:** It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.

### `sobol_point`

- **In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

- **Call:**

```rust,ignore
pub fn sobol_point<T: Float>(n: u64, out: &mut [T]) -> Result<(), Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: a whole number from 0 to 18446744073709551615.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the point. Its length is the dimension. Limits: from 1 to 1000.

- **Result:** type `Result<(), Error>`. One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: The length of `out` is 0 or above 1000. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, sobol_point};
let mut point = [0.0_f64; 2];
sobol_point(3, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.75, 0.25]
```

- **Method:** It makes the fixed-point point and cuts it to the float type.

### `SobolTable::new`

- **In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

- **Call:**

```rust,ignore
pub fn new(dim: usize) -> Result<SobolTable<D>, Error>
```

- **Inputs:**

  - `dim` (`usize`, unit count): the count of active dimensions. Limits: a whole number from 1 to 1000. It must not be above the capacity `D` that you pick when you write the code.

- **Result:** type `Result<SobolTable<D>, Error>`. A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.
  `SobolTable<D>` is a public struct in the module `ricemath_qmc::sobol_table`. Its fields are private. It stores the direction numbers for up to `D` dimensions and the active dimension `dim`. The crate root does not re-export it.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `dim` is 0, or above 1000, or above the capacity `D`.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, sobol_point_with, sobol_table::SobolTable};
let table = SobolTable::<4>::new(3)?;
let mut point = [0.0_f64; 3];
sobol_point_with(&table, 3, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.75, 0.25, 0.75]
```

- **Method:** It computes the direction numbers once and stores them in an array.

### `sobol_point_u64_with`

- **In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

- **Call:**

```rust,ignore
pub fn sobol_point_u64_with<const D: usize>(
    table: &SobolTable<D>,
    n: u64,
    out: &mut [u64],
) -> Result<(), Error>
```

- **Inputs:**

  - `table` (`&SobolTable<D>`, unit none (whole number)): a table from `SobolTable::new`. Limits: see the meaning.
  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: a whole number from 0 to 18446744073709551615.
  - `out` (`&mut [u64]`, unit same as the result): the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `out` is empty or longer than the active dimension of the table. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{
    Error, sobol_point_u64_with, sobol_table::SobolTable,
};
let table = SobolTable::<4>::new(3)?;
let mut point = [0_u64; 3];
sobol_point_u64_with(&table, 3, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[13835058055282163712, 4611686018427387904, 13835058055282163712]
```

- **Method:** It combines the stored direction numbers with the exclusive-or operation.

### `sobol_point_with`

- **In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

- **Call:**

```rust,ignore
pub fn sobol_point_with<T: Float, const D: usize>(
    table: &SobolTable<D>,
    n: u64,
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `table` (`&SobolTable<D>`, unit none (whole number)): a table from `SobolTable::new`. Limits: see the meaning.
  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: a whole number from 0 to 18446744073709551615.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the point. Its length is from 1 to the active dimension of the table. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. One float (`f32` or `f64`) for each place of `out`, each from 0 up to, but not including, 1.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `out` is empty or longer than the active dimension of the table. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, sobol_point_with, sobol_table::SobolTable};
let table = SobolTable::<4>::new(3)?;
let mut point = [0.0_f64; 2];
sobol_point_with(&table, 5, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.625, 0.125]
```

- **Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### `sobol_points_with`

- **In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

- **Call:**

```rust,ignore
pub fn sobol_points_with<T: Float, const D: usize>(
    table: &SobolTable<D>,
    start: u64,
    count: usize,
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `table` (`&SobolTable<D>`, unit none (whole number)): a table from `SobolTable::new`. Limits: see the meaning.
  - `start` (`u64`, unit index (count from 0)): index of the first point. Limits: a whole number. The index of the last point must not pass 18446744073709551615.
  - `count` (`usize`, unit none (whole number)): how many points to make. Limits: a whole number.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the points. Limits: one point after another. Its length must be `count` times the active dimension of the table.

- **Result:** type `Result<(), Error>`. The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

- **Errors:** the function returns `Error::InvalidInput { name, reason }` or `Error::LengthMismatch { name, expected, got }`.
  - Cause: `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, sobol_points_with, sobol_table::SobolTable};
let table = SobolTable::<2>::new(2)?;
let mut points = [0.0_f64; 8];
sobol_points_with(&table, 0, 4, &mut points)?;
println!("{points:?}");
Ok::<(), Error>(())
```

```text
[0.0, 0.0, 0.5, 0.5, 0.25, 0.75, 0.75, 0.25]
```

- **Method:** It makes each point from the stored numbers and cuts it to the float type.

### `lattice_point`

- **In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

- **Call:**

```rust,ignore
pub fn lattice_point<T: Float>(
    n: u64,
    n_points: u64,
    generator: &[u64],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points.
  - `n_points` (`u64`, unit count): the count of points in the rule. Limits: a whole number from 1 to 18446744073709551615.
  - `generator` (`&[u64]`, unit none (whole number)): the generating vector. Limits: a list of whole numbers. Its length must equal the length of `out`.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the point. It must not be empty. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. One number for each dimension, each from 0 up to, but not including, 1.

- **Errors:** the function returns `Error::InvalidInput { name, reason }` or `Error::LengthMismatch { name, expected, got }`.
  - Cause: `n_points` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, lattice_point};
let mut point = [0.0_f64; 2];
lattice_point(3, 8, &[1, 3], &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.375, 0.125]
```

- **Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### `korobov_generator`

- **In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

- **Call:**

```rust,ignore
pub fn korobov_generator(
    a: u64,
    n_points: u64,
    out: &mut [u64],
) -> Result<(), Error>
```

- **Inputs:**

  - `a` (`u64`, unit none (whole number)): the base number. Limits: a whole number from 0 to 18446744073709551615.
  - `n_points` (`u64`, unit count): the count of points in the rule. Limits: a whole number from 1 to 18446744073709551615.
  - `out` (`&mut [u64]`, unit same as the result): the list that receives the vector. Its length is the dimension. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `n_points` is 0. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, korobov_generator};
let mut generator = [0_u64; 4];
korobov_generator(3, 17, &mut generator)?;
println!("{generator:?}");
Ok::<(), Error>(())
```

```text
[1, 3, 9, 10]
```

- **Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### `shifted_lattice_point`

- **In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

- **Call:**

```rust,ignore
pub fn shifted_lattice_point<T: Float>(
    n: u64,
    n_points: u64,
    generator: &[u64],
    shift: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: any whole number from 0 to 18446744073709551615.
  - `n_points` (`u64`, unit count): the count of points in the rule. Limits: a whole number from 1 to 18446744073709551615.
  - `generator` (`&[u64]`, unit none (whole number)): the generating vector. Limits: a list of whole numbers. Its length must equal the length of `out`.
  - `shift` (`&[T]`, unit none (unitless)): the shifts. Limits: a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out`.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the point. It must not be empty. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point.

- **Errors:** the function returns `Error::InvalidInput { name, reason }` or `Error::LengthMismatch { name, expected, got }`.
  - Cause: `n_points` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, shifted_lattice_point};
let mut point = [0.0_f64; 2];
shifted_lattice_point(3, 8, &[1, 3], &[0.25, 0.5], &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.625, 0.625]
```

- **Method:** It takes the lattice point, adds the shift and drops the whole part.

### `mix64`

- **In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

- **Call:**

```rust,ignore
pub fn mix64(x: u64) -> u64
```

- **Inputs:**

  - `x` (`u64`, unit fixed point: value times 2^64): any whole number from 0 to 18446744073709551615. Limits: see the meaning.

- **Result:** type `u64`. A whole number from 0 to 18446744073709551615. The same input always gives the same result.

- **Errors:** none. The function cannot fail.

- **Example:**

```rust
use ricemath_qmc::{Error, mix64};
let mixed = mix64(1);
println!("{mixed}");
Ok::<(), Error>(())
```

```text
10451216379200822465
```

- **Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### `dimension_seed`

- **In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

- **Call:**

```rust,ignore
pub fn dimension_seed(seed: u64, j: usize) -> u64
```

- **Inputs:**

  - `seed` (`u64`, unit none (seed)): the main key. Limits: any whole number from 0 to 18446744073709551615.
  - `j` (`usize`, unit count): the place of the dimension. Limits: counted from 0. Any whole number that fits the type `usize`.

- **Result:** type `u64`. A whole number from 0 to 18446744073709551615.

- **Errors:** none. The function cannot fail.

- **Example:**

```rust
use ricemath_qmc::{Error, dimension_seed};
let seed = dimension_seed(42, 2);
println!("{seed}");
Ok::<(), Error>(())
```

```text
4875857236239627170
```

- **Method:** It mixes the main key with the mixed place number.

### `scrambled_radical_inverse`

- **In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

- **Call:**

```rust,ignore
pub fn scrambled_radical_inverse<T: Float>(
    n: u64,
    base: u32,
    seed: u64,
) -> Result<T, Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index. Limits: a whole number from 0 to 18446744073709551615.
  - `base` (`u32`, unit none (digit base)): a prime number from 2 to 7919. It must be one of the first 1000 primes. Limits: see the meaning.
  - `seed` (`u64`, unit none (seed)): the key. Limits: any whole number from 0 to 18446744073709551615.

- **Result:** type `Result<T, Error>`. A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 does not always give 0.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `base` is not one of the first 1000 primes.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, scrambled_radical_inverse};
let x = scrambled_radical_inverse::<f64>(5, 3, 42)?;
println!("{x}");
Ok::<(), Error>(())
```

```text
0.8261569444167128
```

- **Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### `scrambled_halton_point`

- **In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

- **Call:**

```rust,ignore
pub fn scrambled_halton_point<T: Float>(
    n: u64,
    seed: u64,
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: a whole number from 0 to 18446744073709551615.
  - `seed` (`u64`, unit none (seed)): the key. Limits: any whole number from 0 to 18446744073709551615.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the point. Its length is the dimension. Limits: from 1 to 1000.

- **Result:** type `Result<(), Error>`. One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: The length of `out` is 0 or above 1000. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, scrambled_halton_point};
let mut point = [0.0_f64; 3];
scrambled_halton_point(5, 42, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.6725459585211794, 0.8466541897583731, 0.5533560245475613]
```

- **Method:** It scrambles each number with its own key from `dimension_seed`.

### `owen_scramble_u64`

- **In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

- **Call:**

```rust,ignore
pub fn owen_scramble_u64(x: u64, seed: u64) -> u64
```

- **Inputs:**

  - `x` (`u64`, unit fixed point: value times 2^64): a fixed-point number. Limits: any whole number from 0 to 18446744073709551615.
  - `seed` (`u64`, unit none (seed)): the key. Limits: any whole number from 0 to 18446744073709551615.

- **Result:** type `u64`. A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.

- **Errors:** none. The function cannot fail.

- **Example:**

```rust
use ricemath_qmc::{Error, owen_scramble_u64};
let scrambled = owen_scramble_u64(1 << 63, 42);
println!("{scrambled}");
Ok::<(), Error>(())
```

```text
9460108544052354054
```

- **Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### `owen_van_der_corput`

- **In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

- **Call:**

```rust,ignore
pub fn owen_van_der_corput<T: Float>(n: u64, seed: u64) -> T
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index. Limits: a whole number from 0 to 18446744073709551615.
  - `seed` (`u64`, unit none (seed)): the key. Limits: any whole number from 0 to 18446744073709551615.

- **Result:** type `T`. A float (`f32` or `f64`) from 0 up to, but not including, 1.

- **Errors:** none. The function cannot fail.

- **Example:**

```rust
use ricemath_qmc::{Error, owen_van_der_corput};
let x: f64 = owen_van_der_corput(5, 42);
println!("{x}");
Ok::<(), Error>(())
```

```text
0.647769116199957
```

- **Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### `owen_sobol_point`

- **In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

- **Call:**

```rust,ignore
pub fn owen_sobol_point<T: Float>(
    n: u64,
    seed: u64,
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `n` (`u64`, unit index (count from 0)): index of the point. Limits: a whole number from 0 to 18446744073709551615.
  - `seed` (`u64`, unit none (seed)): the key. Limits: any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set.
  - `out` (`&mut [T]`, unit none (unitless)): the list that receives the point. Its length is the dimension. Limits: from 1 to 1000.

- **Result:** type `Result<(), Error>`. One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: The length of `out` is 0 or above 1000. The list stays as it was.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, owen_sobol_point};
let mut point = [0.0_f64; 3];
owen_sobol_point(5, 42, &mut point)?;
println!("{point:?}");
Ok::<(), Error>(())
```

```text
[0.2611369196839805, 0.4799621676976476, 0.935005526001998]
```

- **Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

### `l2_star_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

- **Call:**

```rust,ignore
pub fn l2_star_discrepancy_squared<T: Float>(
    points: &[T],
    dim: usize,
) -> Result<T, Error>
```

- **Inputs:**

  - `points` (`&[T]`, unit none (unitless)): a list of floats. Limits: one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
  - `dim` (`usize`, unit count): the count of numbers in one point. Limits: a whole number of 1 or more.

- **Result:** type `Result<T, Error>`. A float that is 0 or more. It is the square of the discrepancy.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, l2_star_discrepancy_squared};
let points = [
    0.125_f64, 0.125, 0.625, 0.375, 0.375, 0.875, 0.875, 0.625,
];
let squared = l2_star_discrepancy_squared(&points, 2)?;
println!("{squared:.6}");
Ok::<(), Error>(())
```

```text
0.010403
```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `centered_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

- **Call:**

```rust,ignore
pub fn centered_discrepancy_squared<T: Float>(
    points: &[T],
    dim: usize,
) -> Result<T, Error>
```

- **Inputs:**

  - `points` (`&[T]`, unit none (unitless)): a list of floats. Limits: one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
  - `dim` (`usize`, unit count): the count of numbers in one point. Limits: a whole number of 1 or more.

- **Result:** type `Result<T, Error>`. A float that is 0 or more. It is the square of the discrepancy.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, centered_discrepancy_squared};
let points = [
    0.125_f64, 0.125, 0.625, 0.375, 0.375, 0.875, 0.875, 0.625,
];
let squared = centered_discrepancy_squared(&points, 2)?;
println!("{squared:.6}");
Ok::<(), Error>(())
```

```text
0.018216
```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `wrap_around_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

- **Call:**

```rust,ignore
pub fn wrap_around_discrepancy_squared<T: Float>(
    points: &[T],
    dim: usize,
) -> Result<T, Error>
```

- **Inputs:**

  - `points` (`&[T]`, unit none (unitless)): a list of floats. Limits: one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
  - `dim` (`usize`, unit count): the count of numbers in one point. Limits: a whole number of 1 or more.

- **Result:** type `Result<T, Error>`. A float that is 0 or more. It is the square of the discrepancy.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, wrap_around_discrepancy_squared};
let points = [
    0.125_f64, 0.125, 0.625, 0.375, 0.375, 0.875, 0.875, 0.625,
];
let squared = wrap_around_discrepancy_squared(&points, 2)?;
println!("{squared:.6}");
Ok::<(), Error>(())
```

```text
0.035699
```

- **Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### `mixture_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

- **Call:**

```rust,ignore
pub fn mixture_discrepancy_squared<T: Float>(
    points: &[T],
    dim: usize,
) -> Result<T, Error>
```

- **Inputs:**

  - `points` (`&[T]`, unit none (unitless)): a list of floats. Limits: one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
  - `dim` (`usize`, unit count): the count of numbers in one point. Limits: a whole number of 1 or more.

- **Result:** type `Result<T, Error>`. A float that is 0 or more. It is the square of the discrepancy.

- **Errors:** the function returns `Error::InvalidInput { name, reason }`.
  - Cause: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.
  - What to correct: change the input to fit the limits in the Inputs table.

- **Example:**

```rust
use ricemath_qmc::{Error, mixture_discrepancy_squared};
let points = [
    0.125_f64, 0.125, 0.625, 0.375, 0.375, 0.875, 0.875, 0.625,
];
let squared = mixture_discrepancy_squared(&points, 2)?;
println!("{squared:.6}");
Ok::<(), Error>(())
```

```text
0.032413
```

- **Method:** It sums closed-form terms over all points and all pairs of points.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `batch_kernel`

- **In plain words:** Show the batch method in use. This release uses the scalar method.

- **Call:** `batch_kernel() -> &'static str`.
- **Inputs:** None.

  - None (None, no unit): No input. Limits: None.

- **Result:** The name `"scalar"`.
- **Errors:** None.
- **Example:** `assert_eq!(ricemath_qmc::batch_kernel(), "scalar");`
- **Method:** Return the active kernel name.

### `l2_star_discrepancy_squared_batch`

- **In plain words:** Compute l2 star discrepancy squared for each point set. Each result has the same bits or error as a single call.

- **Call:** `l2_star_discrepancy_squared_batch<T: Float>(points: &[&[T]], dims: &[usize], out: &mut [Result<T, Error>]) -> Result<(), BatchError>`.
- **Inputs:** A point set and dimension per lane, and a caller output slice.

  - `points` (`&[&[T]]`, unit Unitless): Row-major point sets. Limits: Each scalar input rule applies.
  - `dims` (`&[usize]`, unit Coordinate count): Dimension per lane. Limits: Length equals `points.len()`.
  - `out` (`&mut [Result<T, Error>]`, unit Unitless square): Result per lane. Limits: Length equals `points.len()`.

- **Result:** Each lane has the scalar bits or error, for `f32` and `f64`. Empty batches are valid.
- **Errors:** `BatchError::LengthMismatch` checks `dims`, then `out`, before any write. Scalar errors stay in their lanes.
- **Example:** `let mut out = [Ok(0.0_f64)]; ricemath_qmc::l2_star_discrepancy_squared_batch(&[&[0.5]], &[1], &mut out).unwrap();`
- **Method:** Call the scalar function in chunks of at most 64 lanes. Use no allocation.

### `centered_discrepancy_squared_batch`

- **In plain words:** Compute centered discrepancy squared for each point set. Each result has the same bits or error as a single call.

- **Call:** `centered_discrepancy_squared_batch<T: Float>(points: &[&[T]], dims: &[usize], out: &mut [Result<T, Error>]) -> Result<(), BatchError>`.
- **Inputs:** A point set and dimension per lane, and a caller output slice.

  - `points` (`&[&[T]]`, unit Unitless): Row-major point sets. Limits: Each scalar input rule applies.
  - `dims` (`&[usize]`, unit Coordinate count): Dimension per lane. Limits: Length equals `points.len()`.
  - `out` (`&mut [Result<T, Error>]`, unit Unitless square): Result per lane. Limits: Length equals `points.len()`.

- **Result:** Each lane has the scalar bits or error, for `f32` and `f64`. Empty batches are valid.
- **Errors:** `BatchError::LengthMismatch` checks `dims`, then `out`, before any write. Scalar errors stay in their lanes.
- **Example:** `let mut out = [Ok(0.0_f64)]; ricemath_qmc::centered_discrepancy_squared_batch(&[&[0.5]], &[1], &mut out).unwrap();`
- **Method:** Call the scalar function in chunks of at most 64 lanes. Use no allocation.

### `wrap_around_discrepancy_squared_batch`

- **In plain words:** Compute wrap around discrepancy squared for each point set. Each result has the same bits or error as a single call.

- **Call:** `wrap_around_discrepancy_squared_batch<T: Float>(points: &[&[T]], dims: &[usize], out: &mut [Result<T, Error>]) -> Result<(), BatchError>`.
- **Inputs:** A point set and dimension per lane, and a caller output slice.

  - `points` (`&[&[T]]`, unit Unitless): Row-major point sets. Limits: Each scalar input rule applies.
  - `dims` (`&[usize]`, unit Coordinate count): Dimension per lane. Limits: Length equals `points.len()`.
  - `out` (`&mut [Result<T, Error>]`, unit Unitless square): Result per lane. Limits: Length equals `points.len()`.

- **Result:** Each lane has the scalar bits or error, for `f32` and `f64`. Empty batches are valid.
- **Errors:** `BatchError::LengthMismatch` checks `dims`, then `out`, before any write. Scalar errors stay in their lanes.
- **Example:** `let mut out = [Ok(0.0_f64)]; ricemath_qmc::wrap_around_discrepancy_squared_batch(&[&[0.5]], &[1], &mut out).unwrap();`
- **Method:** Call the scalar function in chunks of at most 64 lanes. Use no allocation.

### `mixture_discrepancy_squared_batch`

- **In plain words:** Compute mixture discrepancy squared for each point set. Each result has the same bits or error as a single call.

- **Call:** `mixture_discrepancy_squared_batch<T: Float>(points: &[&[T]], dims: &[usize], out: &mut [Result<T, Error>]) -> Result<(), BatchError>`.
- **Inputs:** A point set and dimension per lane, and a caller output slice.

  - `points` (`&[&[T]]`, unit Unitless): Row-major point sets. Limits: Each scalar input rule applies.
  - `dims` (`&[usize]`, unit Coordinate count): Dimension per lane. Limits: Length equals `points.len()`.
  - `out` (`&mut [Result<T, Error>]`, unit Unitless square): Result per lane. Limits: Length equals `points.len()`.

- **Result:** Each lane has the scalar bits or error, for `f32` and `f64`. Empty batches are valid.
- **Errors:** `BatchError::LengthMismatch` checks `dims`, then `out`, before any write. Scalar errors stay in their lanes.
- **Example:** `let mut out = [Ok(0.0_f64)]; ricemath_qmc::mixture_discrepancy_squared_batch(&[&[0.5]], &[1], &mut out).unwrap();`
- **Method:** Call the scalar function in chunks of at most 64 lanes. Use no allocation.

## SIMD kernels

The batch functions have optional processor kernels: AVX2 on x86-64 and NEON on ARM64.
The cargo feature `simd` turns them on. It is off by default.

```sh
cargo add ricemath-qmc --features simd
cargo test --features simd
```

The feature gives a faster batch. [`docs/benchmarks.md`](https://github.com/ricemath/ricemath-qmc/blob/main/docs/benchmarks.md) has the measured times.
The results do not change. Each batch result has the same bits as the scalar function for that element.
Without the feature, the crate has no `unsafe` code.

## Errors

The root type `Error` is non-exhaustive. It implements `Display` and `core::error::Error`.
`Error::InvalidInput { name, reason }` identifies a domain or shape error.
`Error::LengthMismatch { name, expected, got }` identifies a slice with the wrong length.
Each function checks its input before it changes the output. For the order of the checks, see its rustdoc.

| Functions | Rejected input and error |
|---|---|
| `radical_inverse`, `radical_inverse_exact` | `InvalidInput` for `base < 2`. |
| `nth_prime` | `InvalidInput` for `j >= MAX_DIMENSION` (1000). |
| Halton single points, Hammersley, Sobol single points, Owen Sobol | `InvalidInput` for output dimension outside 1–1000. |
| `scrambled_radical_inverse` | `InvalidInput` for a base outside the first 1000 primes. |
| `leaped_halton_point` | Also `InvalidInput` for zero leap or a product whose coordinate denominator exceeds `base * 2^64`; some products above `u64::MAX` are accepted. |
| `halton_points` | `InvalidInput` for dimension outside 1–1000, incomplete rows, or last-index overflow; empty output is valid. |
| `hammersley_point` | Also `InvalidInput` for zero `n_points` or `i >= n_points`. |
| `lattice_point`, `shifted_lattice_point` | `InvalidInput` for zero count or empty output; `LengthMismatch` for generator length. |
| `korobov_generator` | `InvalidInput` for zero count; empty output is valid. |
| `shifted_lattice_point` | Also `LengthMismatch` for shift length; `InvalidInput` for nonfinite shifts or shifts outside `[0, 1)`. |
| `sobol_point_u64_with`, `sobol_point_with` | `InvalidInput` for empty output or dimension above the table's active dimension. |
| `sobol_points_with` | `InvalidInput` for `count * dim` overflow or last-index overflow; `LengthMismatch` for output length. Zero count is valid. |
| All four discrepancy functions | `InvalidInput` for zero dimension, empty/incomplete rows, nonfinite coordinates or coordinates outside `[0, 1]`. |

`mix64`, `dimension_seed`, `owen_scramble_u64`, `owen_van_der_corput`, `van_der_corput` and `unit_from_u64` cannot fail.
Discrepancy functions accept boundary coordinates, which include 1.
They have no limit on point count or dimension. Their work is proportional to `n * n * dim`.

## Number types

Float functions use the sealed `Float` trait. Only `f32` and `f64` implement it.
To select the type, give a typed output slice or a type parameter such as `van_der_corput::<f32>(n)`.
Point functions truncate exact fractions toward zero. Thus coordinates stay below 1 and have platform-independent bits.
Discrepancy arithmetic uses the selected float type. Its tests use tolerances.
Fixed-point values are `u64` integers. A value `x` stands for `x / 2^64`.
Indices, counts and seeds are `u64` or `usize`. Bases are `u32`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-qmc/blob/main/docs/validation-report.json) lists what the tests compared.

- It records 27,980 test cases for 25 functions, with `f32` and `f64` counted apart.
- 64 of the cases check that a wrong input gives an error.
- 2,404 cases compare the result with the scipy reference library where both methods match.
- Point and integer results agree bit for bit with exact integer fractions.
- Discrepancy results are compared with exact values that mpmath calculates at 50 digits.
- The largest error is 147.8 in units of `epsilon * scale`, for `wrap_around_discrepancy_squared` with `f64`. Here `epsilon` is the rounding step of the float type, and `scale` is the size of the exact value.
- Other checks test mathematical properties in Rust tests.

These numbers describe the test cases only. They are not an accuracy bound for other inputs.
[tests/sobol_table.rs](https://github.com/ricemath/ricemath-qmc/blob/main/tests/sobol_table.rs) checks the three cached Sobol functions separately.
The report has no separate measurements for them.

## Sources

The code is new. It is written from the mathematical definitions. No code of another library is ported.
The methods and their authors:

- Radical inverse and point sets: van der Corput (1935), Halton (1960), Hammersley (1960). Leaped Halton: Kocis and Whiten (1997).
- Lattice rules: Korobov (1959), Hlawka (1962), Sloan and Joe (1994). Shifts: Cranley and Patterson (1976).
- Nested uniform scrambling: Owen (1995). Sobol sequence and recurrence: Sobol (1967), Bratley and Fox (1988).
- Discrepancies: Warnock (1972), Hickernell (1998), Zhou, Fang and Ning (2013).
- SplitMix64 output step: Steele, Lea and Flood (2014).
- Test software: mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 (BSD-3-Clause each). The tests use scipy for reference values only. Its source was not read.

The works above are named by author and year. This page gives no page or equation number.
The direction numbers of Joe and Kuo are not used.
For the full list with the licence and the reading status of each source, see [PROVENANCE.md](https://github.com/ricemath/ricemath-qmc/blob/main/PROVENANCE.md).

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-qmc/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-08)

- Release 0.1.1 of the crate on crates.io.

### 0.1.0 (2026-12-08)

- First release on crates.io.
- Radical inverses and conversions: `radical_inverse`, `radical_inverse_exact`, `van_der_corput`, `unit_from_u64`.
- Halton and Hammersley points: `nth_prime`, `halton_point`, `halton_points`, `hammersley_point`, `scrambled_radical_inverse`, `scrambled_halton_point`, `leaped_halton_point`.
- Rank-1 lattice rules: `lattice_point`, `korobov_generator`, `shifted_lattice_point`.
- Scrambling and coordinate seeds: `mix64`, `dimension_seed`, `owen_scramble_u64`, `owen_van_der_corput`, `owen_sobol_point`.
- Sobol points with the direction numbers of this crate: `sobol_point_u64`, `sobol_point`. Caller-owned cached directions: `SobolTable::new`, `sobol_point_u64_with`, `sobol_point_with`, `sobol_points_with`.
- Squared discrepancies: `l2_star_discrepancy_squared`, `centered_discrepancy_squared`, `wrap_around_discrepancy_squared`, `mixture_discrepancy_squared`.
- Every function works with `f32` and `f64`. The crate has no dependencies, uses no unsafe code, works without the standard library and does not allocate memory. Results are the same on every platform.

## Help

To report a problem or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-qmc/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
