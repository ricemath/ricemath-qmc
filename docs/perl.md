# Perl

## Status

`Math::RiceMath::Qmc` in `perl/` is not on CPAN. The Rust core and C
library are also unpublished. Use this checkout; keep the Perl module and
shared library from the same revision. The licence is MIT OR Apache-2.0.

## Why this route

FFI::Platypus calls the existing C library, so Perl uses the Rust numerical
methods without a second implementation or an XS extension. FFI::Platypus
2.00 or later is the only runtime dependency beyond Perl 5.20 and its core
modules. Perl owns packed input copies, output buffers and a separate error
detail for each call. The Rust core allocates no memory; the Perl wrapper does.

## Setup

With Perl, FFI::Platypus and the Rust toolchain available, run from the
repository root:

```sh
nice -n 10 cargo build --offline --locked --release -j 2 -p ricemath-qmc-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader opens the library on the first function call. Its repository
default is `target/release/libricemath_qmc_capi.so` on Linux and
`target/release/libricemath_qmc_capi.dylib` on macOS. To select another build,
set `RICEMATH_QMC_LIB` before the first call, for example:

```sh
RICEMATH_QMC_LIB="$PWD/target/release/libricemath_qmc_capi.so" perl -Iperl/lib perl/examples/example.pl
```

An installed dist also needs the C shared library: set `RICEMATH_QMC_LIB`
to its path. Building the Perl tarball does not build or bundle that library.
Test2::V0 is required for tests; Perl::Critic and Perl::Tidy provide lint checks.
No CPAN upload is part of setup or validation.

## API

Import selected names with `use Math::RiceMath::Qmc qw(halton_point);`.
Nothing is exported by default. The table lists every name in `@EXPORT_OK`,
with positional arguments and successful results. For detailed input bounds
and methods, see [the C API](c-api.md) and
[the module POD](../perl/lib/Math/RiceMath/Qmc.pm).

Slices (`points`, `generator`, `weights`, `shift`, `out`, `work`) are array
references. Allocate `out` and `work` to their required element counts before
calling; successful calls replace their elements. Point and integer generator
functions return no value. CBC updates `out` and `work` and returns a scalar
criterion. Inputs are copied; the wrapper copies outputs back only on success.
Batches and discrepancy points are flat arrays in row order. `dim` is the
number of coordinates per point. `work` sizes follow the C API: for example,
CBC needs `n_points` elements; star discrepancy in 1D needs one per point,
and in 2D needs one per coordinate.

Use nonnegative integers within the corresponding C ranges: indices, seeds
and generators use `uint64_t`; `base`, `alpha` and `m_max` use `uint32_t`;
dimensions, counts and `j` use `size_t`. Preserve integer precision in Perl;
a 64-bit integer Perl is needed for the full `uint64_t` range. Do not convert
large integers to floating point before passing them.

Unadorned floating functions use f64; `_f32` functions compute in f32 and
return Perl numbers holding those values. Point coordinates truncate exact
fractions into `[0, 1)`. Discrepancies accept coordinates in `[0, 1]` and names
ending in `_squared` return the square. Star discrepancy returns the discrepancy
itself. Fixed-point Sobol integers represent the coordinate times `2^64`;
embedded lattice integers instead have denominator `2^m_max`.

Most point dimensions are 1 through 1000. Permuted Halton supports the first
54 prime bases and at most 54 coordinates. Interlacing accepts `alpha` from
1 through 4. `nth_prime` uses a zero-based index. Sobol uses the crate's own
direction numbers in natural index order; its high-dimensional quality is
not tuned. These are not the Joe–Kuo direction numbers.

`radical_inverse_exact` returns a Fraction record with `num_lo`, `num_hi`,
`den_lo` and `den_hi` accessors. Each integer is `lo + 2^64 * hi`.
`sobol_table_init` returns an owned opaque Table for 1 through 64 dimensions.
Pass it unchanged to the `_with` functions and reuse it across calls. Single
points accept a nonempty coordinate prefix; `sobol_points_with` requires
exactly `count * table dimension` outputs. A zero-count batch is allowed.

| Function | Arguments in order | Result on success |
|---|---|---|
| `weighted_l2_star_discrepancy_squared` | `points, dim, weights` | Scalar number |
| `weighted_l2_star_discrepancy_squared_f32` | `points, dim, weights` | Scalar number |
| `weighted_centered_discrepancy_squared` | `points, dim, weights` | Scalar number |
| `weighted_centered_discrepancy_squared_f32` | `points, dim, weights` | Scalar number |
| `symmetric_discrepancy_squared` | `points, dim` | Scalar number |
| `symmetric_discrepancy_squared_f32` | `points, dim` | Scalar number |
| `unanchored_discrepancy_squared` | `points, dim` | Scalar number |
| `unanchored_discrepancy_squared_f32` | `points, dim` | Scalar number |
| `l2_star_discrepancy_squared` | `points, dim` | Scalar number |
| `l2_star_discrepancy_squared_f32` | `points, dim` | Scalar number |
| `centered_discrepancy_squared` | `points, dim` | Scalar number |
| `centered_discrepancy_squared_f32` | `points, dim` | Scalar number |
| `wrap_around_discrepancy_squared` | `points, dim` | Scalar number |
| `wrap_around_discrepancy_squared_f32` | `points, dim` | Scalar number |
| `mixture_discrepancy_squared` | `points, dim` | Scalar number |
| `mixture_discrepancy_squared_f32` | `points, dim` | Scalar number |
| `star_discrepancy_1d` | `points, work` | Scalar number; updates `work` |
| `star_discrepancy_1d_f32` | `points, work` | Scalar number; updates `work` |
| `star_discrepancy_2d` | `points, work` | Scalar number; updates `work` |
| `star_discrepancy_2d_f32` | `points, work` | Scalar number; updates `work` |
| `mix64` | `x` | Unsigned integer |
| `dimension_seed` | `seed, j` | Unsigned integer |
| `lattice_point` | `n, n_points, generator, out` | No value; updates `out` |
| `lattice_point_f32` | `n, n_points, generator, out` | No value; updates `out` |
| `korobov_generator` | `a, n_points, out` | No value; updates `out` |
| `shifted_lattice_point` | `n, n_points, generator, shift, out` | No value; updates `out` |
| `shifted_lattice_point_f32` | `n, n_points, generator, shift, out` | No value; updates `out` |
| `cbc_generator` | `n_points, weights, out, work` | Scalar criterion; updates `out` and `work` |
| `cbc_generator_f32` | `n_points, weights, out, work` | Scalar criterion; updates `out` and `work` |
| `lattice_criterion` | `n_points, generator, weights` | Scalar number |
| `lattice_criterion_f32` | `n_points, generator, weights` | Scalar number |
| `embedded_lattice_point` | `i, m_max, generator, out` | No value; updates `out` |
| `embedded_lattice_point_f32` | `i, m_max, generator, out` | No value; updates `out` |
| `embedded_lattice_point_u64` | `i, m_max, generator, out` | No value; updates `out` |
| `owen_scramble_u64` | `x, seed` | Unsigned integer |
| `owen_van_der_corput` | `n, seed` | Scalar number |
| `owen_van_der_corput_f32` | `n, seed` | Scalar number |
| `radical_inverse_exact` | `n, base` | Fraction record |
| `radical_inverse` | `n, base` | Scalar number |
| `radical_inverse_f32` | `n, base` | Scalar number |
| `van_der_corput` | `n` | Scalar number |
| `van_der_corput_f32` | `n` | Scalar number |
| `unit_from_u64` | `x` | Scalar number |
| `unit_from_u64_f32` | `x` | Scalar number |
| `nth_prime` | `j` | Unsigned integer |
| `halton_point` | `n, out` | No value; updates `out` |
| `halton_point_f32` | `n, out` | No value; updates `out` |
| `hammersley_point` | `i, n_points, out` | No value; updates `out` |
| `hammersley_point_f32` | `i, n_points, out` | No value; updates `out` |
| `halton_points` | `start, dim, out` | No value; updates `out` |
| `halton_points_f32` | `start, dim, out` | No value; updates `out` |
| `scrambled_radical_inverse` | `n, base, seed` | Scalar number |
| `scrambled_radical_inverse_f32` | `n, base, seed` | Scalar number |
| `scrambled_halton_point` | `n, seed, out` | No value; updates `out` |
| `scrambled_halton_point_f32` | `n, seed, out` | No value; updates `out` |
| `leaped_halton_point` | `n, leap, out` | No value; updates `out` |
| `leaped_halton_point_f32` | `n, leap, out` | No value; updates `out` |
| `permuted_radical_inverse` | `n, base, seed` | Scalar number |
| `permuted_radical_inverse_f32` | `n, base, seed` | Scalar number |
| `permuted_halton_point` | `n, seed, out` | No value; updates `out` |
| `permuted_halton_point_f32` | `n, seed, out` | No value; updates `out` |
| `owen_sobol_point` | `n, seed, out` | No value; updates `out` |
| `owen_sobol_point_f32` | `n, seed, out` | No value; updates `out` |
| `digital_shift_sobol_point` | `n, seed, out` | No value; updates `out` |
| `digital_shift_sobol_point_f32` | `n, seed, out` | No value; updates `out` |
| `lms_sobol_point_u64` | `n, seed, out` | No value; updates `out` |
| `lms_sobol_point` | `n, seed, out` | No value; updates `out` |
| `lms_sobol_point_f32` | `n, seed, out` | No value; updates `out` |
| `sobol_point_u64` | `n, out` | No value; updates `out` |
| `sobol_point` | `n, out` | No value; updates `out` |
| `sobol_point_f32` | `n, out` | No value; updates `out` |
| `interlaced_sobol_point_u64` | `n, alpha, out` | No value; updates `out` |
| `interlaced_sobol_point` | `n, alpha, out` | No value; updates `out` |
| `interlaced_sobol_point_f32` | `n, alpha, out` | No value; updates `out` |
| `sobol_point_u64_with` | `table, n, out` | No value; updates `out` |
| `sobol_point_with` | `table, n, out` | No value; updates `out` |
| `sobol_point_with_f32` | `table, n, out` | No value; updates `out` |
| `sobol_points_with` | `table, start, count, out` | No value; updates `out` |
| `sobol_points_with_f32` | `table, start, count, out` | No value; updates `out` |
| `sobol_table_init` | `dim` | Owned Table record |

## Errors

A nonzero C status throws a `Math::RiceMath::Qmc::Error` object. Its subclasses
are `Math::RiceMath::Qmc::Error::InvalidInput`, `LengthMismatch`, `NullPointer`,
`Panic` and `UnknownError` (all with the same namespace prefix). Catch with
`eval`, save `$@` immediately, and check the object with `->isa`, as below.
Unexpected errors should be rethrown.

Accessors `status`, `kind`, `kind_name`, `field`, `reason` and `position`
identify the C failure. `position` is the zero-based C argument position,
or undefined when absent; `field` preserves the core argument name.
`expected`, `found`, `index`, `expected_value` and `found_value` are undefined
unless the corresponding detail field is set. Exceptions stringify to a
message. Each call owns its error detail; the binding stores no shared error
state. Wrong argument counts or non-array slice arguments raise Perl errors
before entering C; pass valid numeric values in the C ranges.

A missing shared library throws `Math::RiceMath::Qmc::Error::LibraryNotFound`.
Its message names `RICEMATH_QMC_LIB` and the repository default. This loading
error has a message rather than the numeric C detail fields.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -Iperl/lib -c` on each module, test, example and `Makefile.PL`, plus
  `podchecker -warnings -warnings` on modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3. A justified exception
  must use `## no critic (Policy::Name) -- reason`, naming the specific policy.
- `perltidy --profile=perl/.perltidyrc -st` with output compared to each source.
- Build the C shared library and Rust fixture results, then run
  `prove -I perl/lib -r perl/t` with `RICEMATH_QMC_LIB` and
  `RICEMATH_QMC_RESULTS` pointing to those builds.

The gate skips optional Perl lint or test tools with a reason if unavailable.
With FFI::Platypus and Test2::V0 installed, the documentation test runs the
example, compares each output line with this guide, checks the script block
and checks every export name. The distribution test copies `perl/` to a
temporary directory outside the checkout, runs `perl Makefile.PL`,
`make distcheck` and `make dist`, and checks the compressed tarball members.
It skips with a reason when make is missing. Temporary build files are cleaned
up; distribution commands never run in the checkout. Nothing is uploaded.

For a focused check after building the C library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

## Example

Run `perl -Iperl/lib perl/examples/example.pl` from the repository root.
The checked script is:

```perl
package main;
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Qmc qw(
    van_der_corput halton_point lattice_point sobol_point
    centered_discrepancy_squared radical_inverse
);

printf "van der Corput: %.6f\n", van_der_corput(3);
my $halton = [ 0, 0 ];
halton_point( 3, $halton );
printf "Halton: %.6f %.6f\n", @{$halton};
my $lattice = [ 0, 0 ];
lattice_point( 1, 8, [ 1, 3 ], $lattice );
printf "lattice: %.6f %.6f\n", @{$lattice};
my $sobol = [ 0, 0 ];
sobol_point( 1, $sobol );
printf "Sobol: %.6f %.6f\n", @{$sobol};
printf "centered discrepancy squared: %.6f\n",
    centered_discrepancy_squared( [ @{$halton}, @{$sobol} ], 2 );

my $success = eval { radical_inverse( 1, 1 ); 1 };
my $error   = $@;
if ( !$success ) {
    if ( ref $error && $error->isa('Math::RiceMath::Qmc::Error::InvalidInput') ) {
        printf "caught: %s (%s)\n", $error->kind_name, $error->field;
    }
    else {
        ## no critic (ErrorHandling::RequireCarping) -- Rethrow unexpected exceptions with their original type.
        die $error;
    }
}
1;
```

<!-- expected output of perl/examples/example.pl -->

```text
van der Corput: 0.750000
Halton: 0.750000 0.111111
lattice: 0.125000 0.375000
Sobol: 0.500000 0.500000
centered discrepancy squared: 0.133922
caught: invalid_input (base)
```
