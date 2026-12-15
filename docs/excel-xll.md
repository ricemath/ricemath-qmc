# Excel XLL

## Status

The XLL is a native add-in for 64-bit Excel for Windows only. It is not signed and not published.
Owner decision D55: the XLL is never code-signed.

## Which route

- The Office.js add-in works on the web, on Mac and on Windows.
- The XLL works on the Windows desktop only. It needs no web server and is faster on large sheets.
- Both use the same names `QMC.<ID>`. Load only one of them.

## Functions

Every function is one user-defined function (UDF) of the category `ricemath qmc`. All results are dimensionless.
A range argument is a worksheet range of numbers. Point sets are rows of points; a spill result is one row.

| Excel name | Arguments (dimensionless; indices and lengths are whole numbers) | C function |
| --- | --- | --- |
| `QMC.RADICAL_INVERSE` | 2 numbers | `rm_qmc_radical_inverse` |
| `QMC.VAN_DER_CORPUT` | 1 number | `rm_qmc_van_der_corput` |
| `QMC.UNIT_FROM_U64` | 1 number | `rm_qmc_unit_from_u64` |
| `QMC.OWEN_VAN_DER_CORPUT` | 2 numbers | `rm_qmc_owen_van_der_corput` |
| `QMC.NTH_PRIME` | 1 number | `rm_qmc_nth_prime` |
| `QMC.MIX64` | 1 number | `rm_qmc_mix64` |
| `QMC.DIMENSION_SEED` | 2 numbers | `rm_qmc_dimension_seed` |
| `QMC.OWEN_SCRAMBLE_U64` | 2 numbers | `rm_qmc_owen_scramble_u64` |
| `QMC.HALTON_POINT` | 2 numbers | `rm_qmc_halton_point` |
| `QMC.SCRAMBLED_RADICAL_INVERSE` | 3 numbers | `rm_qmc_scrambled_radical_inverse` |
| `QMC.SCRAMBLED_HALTON_POINT` | 3 numbers | `rm_qmc_scrambled_halton_point` |
| `QMC.LEAPED_HALTON_POINT` | 3 numbers | `rm_qmc_leaped_halton_point` |
| `QMC.OWEN_SOBOL_POINT` | 3 numbers | `rm_qmc_owen_sobol_point` |
| `QMC.KOROBOV_GENERATOR` | 3 numbers | `rm_qmc_korobov_generator` |
| `QMC.LATTICE_POINT` | 2 numbers, a range, 1 number | `rm_qmc_lattice_point` |
| `QMC.SHIFTED_LATTICE_POINT` | 2 numbers, 2 ranges, 1 number | `rm_qmc_shifted_lattice_point` |
| `QMC.SOBOL_POINT` | 2 numbers | `rm_qmc_sobol_point` |
| `QMC.SOBOL_POINT_U64` | 2 numbers | `rm_qmc_sobol_point_u64` |
| `QMC.SOBOL_POINT_U64_WITH` | 3 numbers | `rm_qmc_sobol_point_u64_with` |
| `QMC.SOBOL_POINT_WITH` | 3 numbers | `rm_qmc_sobol_point_with` |
| `QMC.SOBOL_POINTS_WITH` | 4 numbers | `rm_qmc_sobol_points_with` |
| `QMC.L2_STAR_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_l2_star_discrepancy_squared` |
| `QMC.CENTERED_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_centered_discrepancy_squared` |
| `QMC.WRAP_AROUND_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_wrap_around_discrepancy_squared` |
| `QMC.MIXTURE_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_mixture_discrepancy_squared` |
| `QMC.SYMMETRIC_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_symmetric_discrepancy_squared` |
| `QMC.UNANCHORED_DISCREPANCY_SQUARED` | a range of points, dimension | `rm_qmc_unanchored_discrepancy_squared` |
| `QMC.WEIGHTED_L2_STAR_DISCREPANCY_SQUARED` | a range of points, dimension, a range of weights | `rm_qmc_weighted_l2_star_discrepancy_squared` |
| `QMC.WEIGHTED_CENTERED_DISCREPANCY_SQUARED` | a range of points, dimension, a range of weights | `rm_qmc_weighted_centered_discrepancy_squared` |
| `QMC.STAR_DISCREPANCY_1D` | a range, 1 number | `rm_qmc_star_discrepancy_1d` |
| `QMC.STAR_DISCREPANCY_2D` | a range, 1 number | `rm_qmc_star_discrepancy_2d` |
| `QMC.CBC_GENERATOR` | 1 number, a range, 2 numbers | `rm_qmc_cbc_generator` |
| `QMC.LATTICE_CRITERION` | 1 number, 2 ranges | `rm_qmc_lattice_criterion` |
| `QMC.EMBEDDED_LATTICE_POINT` | 2 numbers, a range, 1 number | `rm_qmc_embedded_lattice_point` |
| `QMC.RADICAL_INVERSE_EXACT` | 2 numbers | `rm_qmc_radical_inverse_exact` |
| `QMC.EMBEDDED_LATTICE_POINT_U64` | 2 numbers, a range, 1 number | `rm_qmc_embedded_lattice_point_u64` |
| `QMC.PERMUTED_RADICAL_INVERSE` | 3 numbers | `rm_qmc_permuted_radical_inverse` |
| `QMC.PERMUTED_HALTON_POINT` | 3 numbers | `rm_qmc_permuted_halton_point` |
| `QMC.DIGITAL_SHIFT_SOBOL_POINT` | 3 numbers | `rm_qmc_digital_shift_sobol_point` |
| `QMC.LMS_SOBOL_POINT_U64` | 3 numbers | `rm_qmc_lms_sobol_point_u64` |
| `QMC.LMS_SOBOL_POINT` | 3 numbers | `rm_qmc_lms_sobol_point` |
| `QMC.INTERLACED_SOBOL_POINT_U64` | 3 numbers | `rm_qmc_interlaced_sobol_point_u64` |
| `QMC.INTERLACED_SOBOL_POINT` | 3 numbers | `rm_qmc_interlaced_sobol_point` |

Enum numbers: the add-in registers each UDF with the Excel function number 149 (`xlfRegister`) and
frees results with `xlFree` (0x4000); the status codes are the C ABI codes `RM_QMC_OK` 0,
`RM_QMC_INVALID_INPUT` 1, `RM_QMC_LENGTH_MISMATCH` 2, `RM_QMC_NULL_POINTER` 3, `RM_QMC_PANIC` 4 and
`RM_QMC_UNKNOWN_ERROR` 5 (see `docs/c-api.md`).

## Errors

- `#NUM!`: the C library rejects the input (invalid input), or an integer argument is above 2^53 or not whole.
- `#VALUE!`: a range is empty or holds a cell that is not a number, or the C library reports another failure.

## Build

Run `tools/gate.sh`. The XLL steps build the C library for the Rust `x86_64-pc-windows-gnu` target and
compile `excel-xll/src/xll.c` with mingw-w64. The output is `target/xll/ricemath_qmc.xll`.
The build has no signing step and no certificate placeholder.

## Install and unblock

These steps are for the owner.

1. Copy `ricemath_qmc.xll` to a trusted folder.
2. The add-in is never signed (D55). Right-click the downloaded file, choose Properties, tick Unblock and press OK.
3. In Excel choose File > Options > Add-ins > Excel Add-ins > Go > Browse, select the file and add it.

Windows SmartScreen or Excel may warn about an unsigned add-in. This is expected.

## The declarations

The Excel declarations in `excel-xll/src/xll_abi.h` are own text written from the public reference.
No Microsoft SDK file is in the tree or fetched. Size checks in the build pin the layout of the types.

## Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror` and the other flags of `XLL_FLAGS` in `tools/gate.sh`.
- `clang-tidy` and `cppcheck` check the XLL source and the harness.
- The wine harness `target/xll/harness.exe` loads the XLL, checks every registration, the bit results, the
  errors, the replay of the fixture rows and this document.
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine loads no Mono or Gecko.
- The exception syntax is the structured exception handling of Windows (SEH); the gate links `-static-libgcc`, so the XLL needs no libgcc DLL.

## Example

The harness prints three results of different modules and one `#NUM!` case with 12 significant digits.
It fails and prints the first different line when this block differs.

<!-- expected output of the XLL harness example -->
```text
PLACEHOLDER
```
