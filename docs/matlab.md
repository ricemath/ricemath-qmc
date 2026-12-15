# MATLAB and Octave

The discrepancy batch functions and `batch_kernel` are in the Rust library only.

## Status

The MATLAB/Octave binding and Octave binary package are not published.
The wrappers in `ricemath.qmc` call the C library for every numeric result.
Octave 8.0.0 or later is required. The gate builds and tests Octave; MATLAB
requires an owner's installation and licence and is not run by the gate.

## Build with Octave

Run these commands from the checkout root. Rust, Python 3, Octave development
headers and `mkoctfile` must be installed. The static library is linked into
the MEX gateway, so no separate ricemath shared library is needed at runtime.
These are the gate's Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-qmc-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_qmc_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_qmc_mex.mex
```

In Octave, from the checkout root:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
eval(fileread('matlab/examples/example.m'));
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_qmc_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-qmc');
```

`build_pkg(out_dir, mex_file)` returns the full path to
`ricemath-qmc-<version>.tar.gz`. It requires an output directory outside the
checkout, stages files beneath it, and removes its staging directory on return.
The archive contains the namespace, dispatch helper, compiled MEX gateway,
DESCRIPTION, generated INDEX and both licences. It is a binary package for the
Octave ABI and platform used to build the MEX file; rebuild for another platform.
After installation, start a fresh Octave session and use `pkg load ricemath-qmc`
to use the installed functions without checkout paths. To remove the package,
use `pkg uninstall -local ricemath-qmc`.

## Build with MATLAB

Build the same C static library with Cargo, then run this Linux example in
MATLAB from the checkout root (a configured C compiler is required):

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_qmc_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_qmc_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Use the platform's Rust static library and linker flags on other systems.
The Octave package builder uses Octave's package tools; MATLAB uses `addpath`
directly. No MATLAB licence is available to the gate. MATLAB `checkcode` and
execution of the example are owner steps (D54), not verified by this gate.

## API

All calls are in `ricemath.qmc`. Arguments below are positional; an optional
final `'single'` selects f32 for functions with a floating result. Any `single`
numeric input also selects f32; otherwise floating results are `double` (f64).
The `_f32` C export is used in single precision where one exists. Integer and
structure results retain their integer fields. Indices, seeds, bases and counts
must be nonnegative integers in the corresponding C range. Use `uint64` for
integers above `2^53`; constructing them first as `double` loses bits.

`out_len` is an element count, not an output buffer. A point's `out_len` is its
dimension (1 to 1000). Batch output is a flat column with each point's coordinates
adjacent, and its length must agree with count and dimension. Pass discrepancy
points in the same order, e.g. `reshape(point_rows.', [], 1)` for an N-by-d matrix.
Scratch buffers and C slice lengths are supplied automatically. Optional scratch
lengths for star discrepancy can be supplied before the final precision selector.
Scalar functions broadcast compatible singleton dimensions and return that shape;
buffer functions return columns. All quantities are dimensionless.

| C export (plus `_f32` where available) | MATLAB call and arguments | Result / fields |
|---|---|---|
| `rm_qmc_cbc_generator` | `ricemath.qmc.cbc_generator(n_points, weights)` | Structure: `generator` (uint64 column), `criterion` (float scalar) |
| `rm_qmc_centered_discrepancy_squared` | `ricemath.qmc.centered_discrepancy_squared(points, dim)` | Float scalar; `_squared` returns the square |
| `rm_qmc_digital_shift_sobol_point` | `ricemath.qmc.digital_shift_sobol_point(n, seed, out_len)` | Float column of coordinates |
| `rm_qmc_dimension_seed` | `ricemath.qmc.dimension_seed(seed, j)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_embedded_lattice_point` | `ricemath.qmc.embedded_lattice_point(i, m_max, generator)` | Float column of coordinates |
| `rm_qmc_embedded_lattice_point_u64` | `ricemath.qmc.embedded_lattice_point_u64(i, m_max, generator)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_halton_point` | `ricemath.qmc.halton_point(n, out_len)` | Float column of coordinates |
| `rm_qmc_halton_points` | `ricemath.qmc.halton_points(start, dim, out_len)` | Float column of coordinates |
| `rm_qmc_hammersley_point` | `ricemath.qmc.hammersley_point(i, n_points, out_len)` | Float column of coordinates |
| `rm_qmc_interlaced_sobol_point` | `ricemath.qmc.interlaced_sobol_point(n, alpha, out_len)` | Float column of coordinates |
| `rm_qmc_interlaced_sobol_point_u64` | `ricemath.qmc.interlaced_sobol_point_u64(n, alpha, out_len)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_korobov_generator` | `ricemath.qmc.korobov_generator(a, n_points, out_len)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_l2_star_discrepancy_squared` | `ricemath.qmc.l2_star_discrepancy_squared(points, dim)` | Float scalar; `_squared` returns the square |
| `rm_qmc_lattice_criterion` | `ricemath.qmc.lattice_criterion(n_points, generator, weights)` | Float scalar; `_squared` returns the square |
| `rm_qmc_lattice_point` | `ricemath.qmc.lattice_point(n, n_points, generator)` | Float column of coordinates |
| `rm_qmc_leaped_halton_point` | `ricemath.qmc.leaped_halton_point(n, leap, out_len)` | Float column of coordinates |
| `rm_qmc_lms_sobol_point` | `ricemath.qmc.lms_sobol_point(n, seed, out_len)` | Float column of coordinates |
| `rm_qmc_lms_sobol_point_u64` | `ricemath.qmc.lms_sobol_point_u64(n, seed, out_len)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_mix64` | `ricemath.qmc.mix64(x)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_mixture_discrepancy_squared` | `ricemath.qmc.mixture_discrepancy_squared(points, dim)` | Float scalar; `_squared` returns the square |
| `rm_qmc_nth_prime` | `ricemath.qmc.nth_prime(j)` | uint32 prime, broadcast shape |
| `rm_qmc_owen_scramble_u64` | `ricemath.qmc.owen_scramble_u64(x, seed)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_owen_sobol_point` | `ricemath.qmc.owen_sobol_point(n, seed, out_len)` | Float column of coordinates |
| `rm_qmc_owen_van_der_corput` | `ricemath.qmc.owen_van_der_corput(n, seed)` | Float, broadcast shape |
| `rm_qmc_permuted_halton_point` | `ricemath.qmc.permuted_halton_point(n, seed, out_len)` | Float column of coordinates |
| `rm_qmc_permuted_radical_inverse` | `ricemath.qmc.permuted_radical_inverse(n, base, seed)` | Float, broadcast shape |
| `rm_qmc_radical_inverse` | `ricemath.qmc.radical_inverse(n, base)` | Float, broadcast shape |
| `rm_qmc_radical_inverse_exact` | `ricemath.qmc.radical_inverse_exact(n, base)` | Structure: `num_lo`, `num_hi`, `den_lo`, `den_hi` (uint64 halves) |
| `rm_qmc_scrambled_halton_point` | `ricemath.qmc.scrambled_halton_point(n, seed, out_len)` | Float column of coordinates |
| `rm_qmc_scrambled_radical_inverse` | `ricemath.qmc.scrambled_radical_inverse(n, base, seed)` | Float, broadcast shape |
| `rm_qmc_shifted_lattice_point` | `ricemath.qmc.shifted_lattice_point(n, n_points, generator, shift)` | Float column of coordinates |
| `rm_qmc_sobol_point` | `ricemath.qmc.sobol_point(n, out_len)` | Float column of coordinates |
| `rm_qmc_sobol_point_u64` | `ricemath.qmc.sobol_point_u64(n, out_len)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_sobol_point_u64_with` | `ricemath.qmc.sobol_point_u64_with(table, n, out_len)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_sobol_point_with` | `ricemath.qmc.sobol_point_with(table, n, out_len)` | Float column of coordinates |
| `rm_qmc_sobol_points_with` | `ricemath.qmc.sobol_points_with(table, start, count, out_len)` | Float column of coordinates |
| `rm_qmc_sobol_table_init` | `ricemath.qmc.sobol_table_init(dim)` | Table structure: `dim`, `storage` (uint64); pass unchanged to `_with` calls |
| `rm_qmc_star_discrepancy_1d` | `ricemath.qmc.star_discrepancy_1d(points)` | Float scalar; `_squared` returns the square |
| `rm_qmc_star_discrepancy_2d` | `ricemath.qmc.star_discrepancy_2d(points)` | Float scalar; `_squared` returns the square |
| `rm_qmc_symmetric_discrepancy_squared` | `ricemath.qmc.symmetric_discrepancy_squared(points, dim)` | Float scalar; `_squared` returns the square |
| `rm_qmc_unanchored_discrepancy_squared` | `ricemath.qmc.unanchored_discrepancy_squared(points, dim)` | Float scalar; `_squared` returns the square |
| `rm_qmc_unit_from_u64` | `ricemath.qmc.unit_from_u64(x)` | uint64 values; column for buffer calls, broadcast shape for scalar calls |
| `rm_qmc_van_der_corput` | `ricemath.qmc.van_der_corput(n)` | Float, broadcast shape |
| `rm_qmc_version` | `ricemath.qmc.version()` | Version character vector |
| `rm_qmc_weighted_centered_discrepancy_squared` | `ricemath.qmc.weighted_centered_discrepancy_squared(points, dim, weights)` | Float scalar; `_squared` returns the square |
| `rm_qmc_weighted_l2_star_discrepancy_squared` | `ricemath.qmc.weighted_l2_star_discrepancy_squared(points, dim, weights)` | Float scalar; `_squared` returns the square |
| `rm_qmc_wrap_around_discrepancy_squared` | `ricemath.qmc.wrap_around_discrepancy_squared(points, dim)` | Float scalar; `_squared` returns the square |

See [the C API](c-api.md) for integer bounds, argument checks and methods.
`radical_inverse_exact` represents numerator and denominator as
`hi * 2^64 + lo`; it does not round them to a MATLAB double.
`cbc_generator` allocates its generator and scratch storage in the gateway.
`sobol_table_init` returns owned storage, not an opaque pointer; keep it unchanged.
`version()` returns text and has only one output.

Every other wrapper supports two forms:

```matlab
result = ricemath.qmc.radical_inverse(uint64(5), 3);
[result, err] = ricemath.qmc.radical_inverse(uint64(5), 1);
```

One output throws on a C error, with identifier `ricemath:qmc:<kind>`:
`invalid_input`, `length_mismatch`, `null_pointer`, `panic`, or `unknown_error`.
Two outputs give `result = []` and an error structure instead. Success gives
`err = []`. Error fields are `status` (the full int32 C status, including the
function code), `kind_name`, `field`, `reason`, and `message`. The C detail set
bits control the presence of `expected`, `found`, `index`, `expected_value` and
`found_value`; unset fields are absent. Integer detail fields are uint64.
Gateway argument/type/shape errors throw `ricemath:qmc:invalid_input` even with
two outputs; only C status errors use the error structure.

## Bits

Point functions truncate exact fractions downward to the chosen float type.
For example, `unit_from_u64(intmax('uint64'))` stays below one in both precisions.
Sobol `_u64` values represent coordinates multiplied by `2^64`; embedded lattice
integers instead have denominator `2^m_max`. Integer results keep all 64 bits.
Discrepancies use floating arithmetic and the fixture tolerances; they are not
promised to be bit-identical across arbitrary compiler optimizations.
The Sobol direction numbers are generated by this crate, not Joe and Kuo's
numbers, and high-dimensional quality is not tuned. Affine Halton digit
scrambling is not a uniformly chosen permutation among all base-factorial choices.

## Lint and tests

The gate checks generated wrappers with
`python3 -I tools/matlab/gen_mex.py --check`, then runs `mh_style matlab/`,
`mh_lint matlab/` and `mh_metric --ci matlab/` (MISS_HIT). The MEX C gateway is
checked by GCC warnings and analyzer, clang-tidy and cppcheck. Required tools
must be installed; missing tools fail the gate.

Only justified lint exceptions are permitted:
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. MATLAB `checkcode` remains an owner step.

The gate runs every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`.
The replay compares every native fixture result for both precisions, including
bits and full C status/detail. To reproduce that step after building the MEX:

```sh
CARGO_PROFILE_DEV_OPT_LEVEL=2 nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-qmc-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_QMC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` compares the script and captured output to this document and names
the differing line. It checks every generated public name is documented.
`test_pkg.m` builds and installs in a temporary prefix with a temporary package
list, removes checkout binding paths, loads and calls the installed package,
then uninstalls it with `onCleanup`. Installation runs in a fresh child Octave
process, so the parent package settings and user package list are untouched.

## Example

```matlab
% EXAMPLE Generate points and calculate a discrepancy through the C library.
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.qmc.radical_inverse(uint64(5), 3);
fprintf('radical inverse: %.12g\n', x);
p = ricemath.qmc.halton_point(uint64(5), 2);
fprintf('Halton point: %.12g %.12g\n', p);
s = ricemath.qmc.sobol_point(uint64(5), 2, 'single');
fprintf('Sobol point (single): %.12g %.12g\n', s);
l = ricemath.qmc.lattice_point(uint64(5), uint64(8), uint64([1, 3]));
fprintf('lattice point: %.12g %.12g\n', l);
d = ricemath.qmc.centered_discrepancy_squared(p, 2);
fprintf('centered discrepancy squared: %.12g\n', d);
[result, err] = ricemath.qmc.radical_inverse(uint64(5), 1);
assert(isempty(result));
fprintf('error (%s, %.12g): %s\n', err.kind_name, err.status, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
radical inverse: 0.777777777778
Halton point: 0.625 0.777777777778
Sobol point (single): 0.625 0.125
lattice point: 0.625 0.875
centered discrepancy squared: 0.290147569444
error (invalid_input, 513): invalid input base: must be at least 2
```
