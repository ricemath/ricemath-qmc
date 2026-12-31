# Excel XLL

## Install

The XLL is a native add-in for 64-bit Excel for Windows only. It is not signed and not published. The add-in is never code-signed.

Do these steps by hand on your computer.

1. Copy `ricemath_qmc.xll` to a trusted folder.
2. Right-click the downloaded file, choose Properties, tick Unblock and press OK.
3. In Excel choose File > Options > Add-ins > Excel Add-ins > Go > Browse, select the file and add it.

Windows SmartScreen or Excel may warn about an unsigned add-in. This is expected.

## Which route

- The Office.js add-in works on the web, on Mac and on Windows.
- The XLL works on the Windows desktop only. It needs no web server and is faster on large sheets.
- Both use the same names `QMC.<ID>`. Load only one of them.

## Functions

Every function is one user-defined function (UDF) of the category `ricemath qmc`. All results are dimensionless.
A range argument is a worksheet range of numbers, read in row order. Point sets are rows of points; a spill result is one row.
Integer inputs must be whole numbers from 0 through 2^53. Integer outputs can lose precision when Excel converts them to doubles.
Table arguments create a C Sobol table of the given dimension (at most 64); they are not table handles.
The output length of `SOBOL_POINTS_WITH` is point count times table dimension (at most 16384).

| Excel name | Arguments (dimensionless; indices and lengths are whole numbers) | C function |
| --- | --- | --- |
| `QMC.RADICAL_INVERSE` | index, base | `rm_qmc_radical_inverse` |
| `QMC.VAN_DER_CORPUT` | index | `rm_qmc_van_der_corput` |
| `QMC.UNIT_FROM_U64` | integer | `rm_qmc_unit_from_u64` |
| `QMC.OWEN_VAN_DER_CORPUT` | index, seed | `rm_qmc_owen_van_der_corput` |
| `QMC.NTH_PRIME` | prime index (zero-based) | `rm_qmc_nth_prime` |
| `QMC.MIX64` | integer | `rm_qmc_mix64` |
| `QMC.DIMENSION_SEED` | seed, coordinate index | `rm_qmc_dimension_seed` |
| `QMC.OWEN_SCRAMBLE_U64` | integer, seed | `rm_qmc_owen_scramble_u64` |
| `QMC.HALTON_POINT` | index, dimension | `rm_qmc_halton_point` |
| `QMC.SCRAMBLED_RADICAL_INVERSE` | index, base, seed | `rm_qmc_scrambled_radical_inverse` |
| `QMC.SCRAMBLED_HALTON_POINT` | index, seed, dimension | `rm_qmc_scrambled_halton_point` |
| `QMC.LEAPED_HALTON_POINT` | index, leap, dimension | `rm_qmc_leaped_halton_point` |
| `QMC.OWEN_SOBOL_POINT` | index, seed, dimension | `rm_qmc_owen_sobol_point` |
| `QMC.KOROBOV_GENERATOR` | modulus, multiplier, dimension | `rm_qmc_korobov_generator` |
| `QMC.LATTICE_POINT` | index, modulus, generator range, dimension | `rm_qmc_lattice_point` |
| `QMC.SHIFTED_LATTICE_POINT` | index, modulus, generator range, shift range, dimension | `rm_qmc_shifted_lattice_point` |
| `QMC.SOBOL_POINT` | index, dimension | `rm_qmc_sobol_point` |
| `QMC.SOBOL_POINT_U64` | index, dimension | `rm_qmc_sobol_point_u64` |
| `QMC.SOBOL_POINT_U64_WITH` | table dimension, index, output length | `rm_qmc_sobol_point_u64_with` |
| `QMC.SOBOL_POINT_WITH` | table dimension, index, output length | `rm_qmc_sobol_point_with` |
| `QMC.SOBOL_POINTS_WITH` | table dimension, start index, point count, output length | `rm_qmc_sobol_points_with` |
| `QMC.HALTON_POINTS` | start index, dimension, output length | `rm_qmc_halton_points` |
| `QMC.HAMMERSLEY_POINT` | index, point count, output length | `rm_qmc_hammersley_point` |
| `QMC.VERSION` | none | `rm_qmc_version` |
| `QMC.L2_STAR_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_l2_star_discrepancy_squared` |
| `QMC.CENTERED_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_centered_discrepancy_squared` |
| `QMC.WRAP_AROUND_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_wrap_around_discrepancy_squared` |
| `QMC.MIXTURE_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_mixture_discrepancy_squared` |
| `QMC.SYMMETRIC_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_symmetric_discrepancy_squared` |
| `QMC.UNANCHORED_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_unanchored_discrepancy_squared` |
| `QMC.WEIGHTED_L2_STAR_DISCREPANCY_SQUARED` | a range of points, dimension, a range of weights | `rm_qmc_weighted_l2_star_discrepancy_squared` |
| `QMC.WEIGHTED_CENTERED_DISCREPANCY_SQUARED` | a range of points, dimension, a range of weights | `rm_qmc_weighted_centered_discrepancy_squared` |
| `QMC.STAR_DISCREPANCY_1D` | point range, point count | `rm_qmc_star_discrepancy_1d` |
| `QMC.STAR_DISCREPANCY_2D` | point range, point count | `rm_qmc_star_discrepancy_2d` |
| `QMC.CBC_GENERATOR` | modulus, weight range, dimension, workspace length | `rm_qmc_cbc_generator` |
| `QMC.LATTICE_CRITERION` | modulus, generator range, weight range | `rm_qmc_lattice_criterion` |
| `QMC.EMBEDDED_LATTICE_POINT` | index, maximum level, generator range, dimension | `rm_qmc_embedded_lattice_point` |
| `QMC.RADICAL_INVERSE_EXACT` | index, base | `rm_qmc_radical_inverse_exact` |
| `QMC.EMBEDDED_LATTICE_POINT_U64` | index, maximum level, generator range, dimension | `rm_qmc_embedded_lattice_point_u64` |
| `QMC.PERMUTED_RADICAL_INVERSE` | index, base, seed | `rm_qmc_permuted_radical_inverse` |
| `QMC.PERMUTED_HALTON_POINT` | index, seed, dimension | `rm_qmc_permuted_halton_point` |
| `QMC.DIGITAL_SHIFT_SOBOL_POINT` | index, seed, dimension | `rm_qmc_digital_shift_sobol_point` |
| `QMC.LMS_SOBOL_POINT_U64` | index, seed, dimension | `rm_qmc_lms_sobol_point_u64` |
| `QMC.LMS_SOBOL_POINT` | index, seed, dimension | `rm_qmc_lms_sobol_point` |
| `QMC.INTERLACED_SOBOL_POINT_U64` | index, interlacing factor, dimension | `rm_qmc_interlaced_sobol_point_u64` |
| `QMC.INTERLACED_SOBOL_POINT` | index, interlacing factor, dimension | `rm_qmc_interlaced_sobol_point` |

Enum numbers: the add-in registers each UDF with the Excel function number 149 (`xlfRegister`) and
frees results with `xlFree` (0x4000); the status codes are the C ABI codes `RM_QMC_OK` 0,
`RM_QMC_INVALID_INPUT` 1, `RM_QMC_LENGTH_MISMATCH` 2, `RM_QMC_NULL_POINTER` 3, `RM_QMC_PANIC` 4 and
`RM_QMC_UNKNOWN_ERROR` 5 (see `docs/c-api.md`).

## Errors

- `#NUM!`: the C library rejects the input (invalid input), or an integer argument is above 2^53 or not whole.
- `#VALUE!`: a range is empty or holds a cell that is not a number, or the C library reports another failure.

## The declarations

The Excel declarations in `excel-xll/src/xll_abi.h` are original interoperability declarations for the public reference ABI.
They carry the repository licence, MIT OR Apache-2.0. The provenance records that no reference source text was read in the offline row.
No Microsoft SDK file is in the tree or fetched. Static size checks pin 8-byte pointers, 2-byte characters, a 32-byte `XLOPER12` and its type field at offset 24.

## Example

The harness prints three results of different modules and one `#NUM!` case with 12 significant digits.
It fails and prints the first different line when this block differs.

<!-- expected output of the XLL harness example -->
```text
QMC.VAN_DER_CORPUT(5) = 0.625
QMC.HALTON_POINT(3, 1) = 0.75
QMC.OWEN_VAN_DER_CORPUT(5, 7) = 0.966552177723
QMC.NTH_PRIME(-1) = #NUM!
```

## Technical notes

### Build

From the repository root run:

```sh
nice -n 10 tools/gate.sh
```

The gate limits Cargo builds to two jobs and requires mingw-w64, wine and the installed Rust Windows GNU target. The XLL steps build the C library for the Rust `x86_64-pc-windows-gnu` target and
compile `excel-xll/src/xll.c` with mingw-w64. The output is `target/xll/ricemath_qmc.xll`.
The build has no signing step and no certificate placeholder.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror` and the other flags of `XLL_FLAGS` in `tools/gate.sh`.
- `clang-tidy` and `cppcheck` check the XLL source and the harness.
- The wine harness `target/xll/harness.exe` loads the XLL, checks every registration, the bit results, the
  errors, the replay of the fixture rows and this document.
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine loads no Mono or Gecko.
- Lint exceptions use `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
- The gate links `-static-libgcc`, so the XLL needs no libgcc DLL.
