# C library

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> d52e36ee00c0f0ba36cfdec48bbeb2f7622c17ec

Some jobs need many sample points that cover a space evenly. Random points leave gaps and make clumps. This library makes points that spread out more evenly than random points. These points are called quasi-random points. Use them to estimate an average, to test a design with many settings, or to place sample points in a simulation. For example, a builder wants to test a roof design. The builder picks 1000 combinations of span, slope and load. The points cover the range of combinations without big gaps. A person who writes software uses the library, for example an engineer, a scientist or a data analyst. The library gives the same points on every computer. It needs no other library.

This page is for C. The library is a C layer over the Rust crate. Each result has the bits of the Rust result on every platform. The library has no shared state and allocates no memory. The header `ricemath_qmc.h` also works in C++: it has an `extern "C"` block.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout.
- Compiler: a C99 compiler and Rust with `cargo`. The commands below are for Linux.
- Import line: `#include "ricemath_qmc.h"` (the folder is `capi/include`).


Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-qmc-capi
```

On Linux, compile a C99 program against the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_qmc_capi.a -ldl -lpthread -lm
./a.out
```

Or use the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_qmc_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

For firmware, with the Rust target installed, build a `no_std` static library:

```sh
cargo rustc --release -p ricemath-qmc-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The result is `target/thumbv7em-none-eabihf/release/libricemath_qmc_capi.a`.
Link it with the firmware toolchain. It supplies the Rust panic handler; link
only one Rust static library into the firmware image.

Include `ricemath_qmc.h`. The header is generated by
`python3 -I tools/gen_capi.py`; the gate checks that it matches the generator.
No additional library dependency is needed by the Rust core.

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-qmc/releases).
A tag `v*` or `c-v*` makes the workflow `.github/workflows/c-release.yml` attach them.
Each archive holds the header, the shared library, the static library and the licence files.

The archive name is `ricemath-qmc-capi-<version>-<target>.tar.gz`. On Windows it is `ricemath-qmc-capi-<version>-<target>.zip`.
These are the 5 supported targets:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`

Each release has a file `SHA256SUMS.txt`. Download it with the archives. Then verify them:

```sh
sha256sum -c SHA256SUMS.txt
```

## Quick start

This program gets a result. It writes the result through a pointer and checks the status code:

```c
#include <stdio.h>
#include "ricemath_qmc.h"

int main(void) {
  double value;
  int32_t code = rm_qmc_van_der_corput(5, &value, NULL);
  if (code != 0) return 1;
  printf("%.17g\n", value);
  return 0;
}
```

```text
0.625
```

This program shows an error. A base below 2 is not valid:

```c
#include <stdio.h>
#include "ricemath_qmc.h"

int main(void) {
  double value;
  rm_qmc_error_detail detail;
  int32_t code = rm_qmc_radical_inverse(5, 1, &value, &detail);
  printf("code=%d kind=%s field=%s reason=%s\n", (int)code, rm_qmc_error_kind_name(code), detail.field, detail.reason);
  return 0;
}
```

```text
code=513 kind=invalid_input field=base reason=must be at least 2
```

## Functions

The name is `rm_qmc_<function>` for `double` and `rm_qmc_<function>_f32` for `float`. Every function that writes a result returns an `int32_t` status code and takes a last argument `detail` (it may be null).
Each example below is a whole program. It links with the static or shared library, as in Install.


- [`radical_inverse`](#radical_inverse)
- [`radical_inverse_exact`](#radical_inverse_exact)
- [`van_der_corput`](#van_der_corput)
- [`unit_from_u64`](#unit_from_u64)
- [`nth_prime`](#nth_prime)
- [`halton_point`](#halton_point)
- [`halton_points`](#halton_points)
- [`hammersley_point`](#hammersley_point)
- [`leaped_halton_point`](#leaped_halton_point)
- [`sobol_point_u64`](#sobol_point_u64)
- [`sobol_point`](#sobol_point)
- [`SobolTable::new`](#soboltablenew)
- [`sobol_point_u64_with`](#sobol_point_u64_with)
- [`sobol_point_with`](#sobol_point_with)
- [`sobol_points_with`](#sobol_points_with)
- [`interlaced_sobol_point_u64`](#interlaced_sobol_point_u64)
- [`interlaced_sobol_point`](#interlaced_sobol_point)
- [`lattice_point`](#lattice_point)
- [`korobov_generator`](#korobov_generator)
- [`shifted_lattice_point`](#shifted_lattice_point)
- [`embedded_lattice_point`](#embedded_lattice_point)
- [`embedded_lattice_point_u64`](#embedded_lattice_point_u64)
- [`cbc_generator`](#cbc_generator)
- [`lattice_criterion`](#lattice_criterion)
- [`mix64`](#mix64)
- [`dimension_seed`](#dimension_seed)
- [`scrambled_radical_inverse`](#scrambled_radical_inverse)
- [`scrambled_halton_point`](#scrambled_halton_point)
- [`permuted_radical_inverse`](#permuted_radical_inverse)
- [`permuted_halton_point`](#permuted_halton_point)
- [`owen_scramble_u64`](#owen_scramble_u64)
- [`owen_van_der_corput`](#owen_van_der_corput)
- [`owen_sobol_point`](#owen_sobol_point)
- [`digital_shift_sobol_point`](#digital_shift_sobol_point)
- [`lms_sobol_point_u64`](#lms_sobol_point_u64)
- [`lms_sobol_point`](#lms_sobol_point)
- [`l2_star_discrepancy_squared`](#l2_star_discrepancy_squared)
- [`centered_discrepancy_squared`](#centered_discrepancy_squared)
- [`wrap_around_discrepancy_squared`](#wrap_around_discrepancy_squared)
- [`mixture_discrepancy_squared`](#mixture_discrepancy_squared)
- [`symmetric_discrepancy_squared`](#symmetric_discrepancy_squared)
- [`unanchored_discrepancy_squared`](#unanchored_discrepancy_squared)
- [`weighted_l2_star_discrepancy_squared`](#weighted_l2_star_discrepancy_squared)
- [`weighted_centered_discrepancy_squared`](#weighted_centered_discrepancy_squared)
- [`star_discrepancy_1d`](#star_discrepancy_1d)
- [`star_discrepancy_2d`](#star_discrepancy_2d)

### `radical_inverse`

- **In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

- **Call:** `int32_t rm_qmc_radical_inverse(uint64_t n, uint32_t base, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_radical_inverse_f32(uint64_t n, uint32_t base, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index. | a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1) |
  | `base` | `uint32_t` | none | the base of the digits. | a whole number from 2 to 4294967295 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 gives 0. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `base` is below 2. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out;
    int32_t code = rm_qmc_radical_inverse(5, 3, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.77777777777777768
  ```

- **Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### `radical_inverse_exact`

- **In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

- **Call:** `int32_t rm_qmc_radical_inverse_exact(uint64_t n, uint32_t base, rm_qmc_fraction *out, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index. | a whole number from 0 to 18446744073709551615 |
  | `base` | `uint32_t` | none | the base of the digits. | a whole number from 2 to 4294967295 |
  | `out` | `rm_qmc_fraction *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms. The C struct `rm_qmc_fraction` has the fields `num_lo`, `num_hi`, `den_lo` and `den_hi` (all `uint64_t`): the low and high halves of the numerator and the denominator. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `base` is below 2. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    rm_qmc_fraction out;
    int32_t code = rm_qmc_radical_inverse_exact(5, 3, &out, NULL);
    if (code != 0) return 1;
    printf("%llu/%llu\n", (unsigned long long)out.num_lo, (unsigned long long)out.den_lo);
    return 0;
  }
  ```

  ```text
  7/9
  ```

- **Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### `van_der_corput`

- **In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

- **Call:** `int32_t rm_qmc_van_der_corput(uint64_t n, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_van_der_corput_f32(uint64_t n, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index. | a whole number from 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: It never fails. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out;
    int32_t code = rm_qmc_van_der_corput(5, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.625
  ```

- **Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### `unit_from_u64`

- **In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

- **Call:** `int32_t rm_qmc_unit_from_u64(uint64_t x, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_unit_from_u64_f32(uint64_t x, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `x` | `uint64_t` | none | a fixed-point number. | a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: It never fails. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out;
    int32_t code = rm_qmc_unit_from_u64(9223372036854775808ULL, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.5
  ```

- **Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

### `nth_prime`

- **In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

- **Call:** `int32_t rm_qmc_nth_prime(size_t j, uint32_t *out, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `j` | `size_t` | none (place) | place in the list. | counted from 0, a whole number from 0 to 999 |
  | `out` | `uint32_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A prime number. Place 0 gives 2 and place 999 gives 7919. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `j` is 1000 or more. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    uint32_t out;
    int32_t code = rm_qmc_nth_prime(5, &out, NULL);
    if (code != 0) return 1;
    printf("%u\n", (unsigned)out);
    return 0;
  }
  ```

  ```text
  13
  ```

- **Method:** It reads the number from a fixed table of the first 1000 primes.

### `halton_point`

- **In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

- **Call:** `int32_t rm_qmc_halton_point(uint64_t n, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_halton_point_f32(uint64_t n, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | a whole number from 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of `out` is 0 or above 1000. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[3];
    int32_t code = rm_qmc_halton_point(5, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.625 0.77777777777777768 0.039999999999999994
  ```

- **Method:** It takes the radical inverse of the index in the prime base of each place.

### `halton_points`

- **In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

- **Call:** `int32_t rm_qmc_halton_points(uint64_t start, size_t dim, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_halton_points_f32(uint64_t start, size_t dim, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `start` | `uint64_t` | none (index) | index of the first point. | a whole number. The index of the last point must not pass 18446744073709551615 |
  | `dim` | `size_t` | none (count) | the count of numbers in one point. | from 1 to 1000 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[6];
    int32_t code = rm_qmc_halton_points(0, 2, out, 6, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 6; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0 0 0.5 0.33333333333333331 0.25 0.66666666666666663
  ```

- **Method:** It calls the single-point rule for each row.

### `hammersley_point`

- **In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

- **Call:** `int32_t rm_qmc_hammersley_point(uint64_t i, uint64_t n_points, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_hammersley_point_f32(uint64_t i, uint64_t n_points, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `i` | `uint64_t` | none (index) | index of the point. | a whole number below `n_points` |
  | `n_points` | `uint64_t` | none (count) | the total count of points in the set. | a whole number from 1 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The first number is `i` divided by `n_points`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of `out` is 0 or above 1000, or `n_points` is 0, or `i` is not below `n_points`. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[2];
    int32_t code = rm_qmc_hammersley_point(2, 8, out, 2, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 2; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.25 0.25
  ```

- **Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### `leaped_halton_point`

- **In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

- **Call:** `int32_t rm_qmc_leaped_halton_point(uint64_t n, uint64_t leap, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_leaped_halton_point_f32(uint64_t n, uint64_t leap, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | a whole number. The product of `n` and `leap` must not pass 18446744073709551615 |
  | `leap` | `uint64_t` | none | the step. | a whole number from 1 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[3];
    int32_t code = rm_qmc_leaped_halton_point(1, 3, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.75 0.1111111111111111 0.59999999999999998
  ```

- **Method:** It multiplies the index by the step and takes the Halton point at that index.

### `sobol_point_u64`

- **In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

- **Call:** `int32_t rm_qmc_sobol_point_u64(uint64_t n, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | a whole number from 0 to 18446744073709551615 |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of `out` is 0 or above 1000. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    uint64_t out[2];
    int32_t code = rm_qmc_sobol_point_u64(3, out, 2, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 2; k++) printf("%s%llu", k ? " " : "", (unsigned long long)out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  13835058055282163712 4611686018427387904
  ```

- **Method:** It combines the direction numbers of the set bits of the Gray code of the index with the exclusive-or operation.

### `sobol_point`

- **In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

- **Call:** `int32_t rm_qmc_sobol_point(uint64_t n, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_sobol_point_f32(uint64_t n, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | a whole number from 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of `out` is 0 or above 1000. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[2];
    int32_t code = rm_qmc_sobol_point(3, out, 2, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 2; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.75 0.25
  ```

- **Method:** It makes the fixed-point point and cuts it to the float type.

### `SobolTable::new`

- **In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

- **Call:** `int32_t rm_qmc_sobol_table_init(size_t dim, rm_qmc_sobol_table *out, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `dim` | `size_t` | none (count) | the count of active dimensions. | a whole number from 1 to 1000. It must not be above the capacity `D` that you pick when you write the code |
  | `out` | `rm_qmc_sobol_table *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The function fills the table that `out` points to. It returns a status code: 0 for success. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0, or above 1000, or above the capacity `D`. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    rm_qmc_sobol_table table;
    int32_t code = rm_qmc_sobol_table_init(3, &table, NULL);
    printf("code=%d\n", (int)code);
    return code;
  }
  ```

  ```text
  code=0
  ```

- **Method:** It computes the direction numbers once and stores them in an array.

### `sobol_point_u64_with`

- **In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

- **Call:** `int32_t rm_qmc_sobol_point_u64_with(const rm_qmc_sobol_table *table, uint64_t n, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `table` | `const rm_qmc_sobol_table *` | none | a table from `SobolTable::new`. Not null. The caller owns it; the function only reads it. | initialized, not null |
  | `n` | `uint64_t` | none (index) | index of the point. | a whole number from 0 to 18446744073709551615 |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `out` is empty or longer than the active dimension of the table. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    rm_qmc_sobol_table table;
    rm_qmc_sobol_table_init(3, &table, NULL);
    uint64_t out[3];
    int32_t code = rm_qmc_sobol_point_u64_with(&table, 5, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%llu", k ? " " : "", (unsigned long long)out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  11529215046068469760 2305843009213693952 6917529027641081856
  ```

- **Method:** It combines the stored direction numbers with the exclusive-or operation.

### `sobol_point_with`

- **In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

- **Call:** `int32_t rm_qmc_sobol_point_with(const rm_qmc_sobol_table *table, uint64_t n, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_sobol_point_with_f32(const rm_qmc_sobol_table *table, uint64_t n, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `table` | `const rm_qmc_sobol_table *` | none | a table from `SobolTable::new`. Not null. The caller owns it; the function only reads it. | initialized, not null |
  | `n` | `uint64_t` | none (index) | index of the point. | a whole number from 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** One float (`f32` or `f64`) for each place of `out`, each from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `out` is empty or longer than the active dimension of the table. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    rm_qmc_sobol_table table;
    rm_qmc_sobol_table_init(3, &table, NULL);
    double out[3];
    int32_t code = rm_qmc_sobol_point_with(&table, 5, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.625 0.125 0.375
  ```

- **Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### `sobol_points_with`

- **In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

- **Call:** `int32_t rm_qmc_sobol_points_with(const rm_qmc_sobol_table *table, uint64_t start, size_t count, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_sobol_points_with_f32(const rm_qmc_sobol_table *table, uint64_t start, size_t count, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `table` | `const rm_qmc_sobol_table *` | none | a table from `SobolTable::new`. Not null. The caller owns it; the function only reads it. | initialized, not null |
  | `start` | `uint64_t` | none (index) | index of the first point. | a whole number. The index of the last point must not pass 18446744073709551615 |
  | `count` | `size_t` | none (count) | how many points to make. | a whole number |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    rm_qmc_sobol_table table;
    rm_qmc_sobol_table_init(3, &table, NULL);
    double out[6];
    int32_t code = rm_qmc_sobol_points_with(&table, 0, 2, out, 6, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 6; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0 0 0 0.5 0.5 0.5
  ```

- **Method:** It makes each point from the stored numbers and cuts it to the float type.

### `interlaced_sobol_point_u64`

- **In plain words:** Fills one higher-order Sobol point as whole numbers. Use it for smooth functions, where a higher order gives a faster fall of the error.

- **Call:** `int32_t rm_qmc_interlaced_sobol_point_u64(uint64_t n, uint32_t alpha, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | 0 to 18446744073709551615 |
  | `alpha` | `uint32_t` | none | order of the interlacing. | 1 to 4 |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds one whole number for each dimension. The number `x` stands for `x` divided by 2 to the power 64. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `alpha` is not from 1 to 4, or the length of the output is 0 or above 1000 divided by `alpha`. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    uint64_t out[3];
    int32_t code = rm_qmc_interlaced_sobol_point_u64(5, 2, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%llu", k ? " " : "", (unsigned long long)out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  10088063165309911040 4323455642275676160 14699749183737298944
  ```

- **Method:** It takes `alpha` Sobol coordinates and interlaces their digits into one coordinate.

### `interlaced_sobol_point`

- **In plain words:** Fills one higher-order Sobol point. Use it for smooth functions, where a higher order gives a faster fall of the error.

- **Call:** `int32_t rm_qmc_interlaced_sobol_point(uint64_t n, uint32_t alpha, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_interlaced_sobol_point_f32(uint64_t n, uint32_t alpha, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | 0 to 18446744073709551615 |
  | `alpha` | `uint32_t` | none | order of the interlacing. | 1 to 4 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `alpha` is not from 1 to 4, or the length of the output is 0 or above 1000 divided by `alpha`. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[3];
    int32_t code = rm_qmc_interlaced_sobol_point(5, 2, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.546875 0.234375 0.796875
  ```

- **Method:** It makes the whole-number point of `interlaced_sobol_point_u64` and converts it to floats by truncation.

### `lattice_point`

- **In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

- **Call:** `int32_t rm_qmc_lattice_point(uint64_t n, uint64_t n_points, const uint64_t *generator, size_t generator_len, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_lattice_point_f32(uint64_t n, uint64_t n_points, const uint64_t *generator, size_t generator_len, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | any whole number from 0 to 18446744073709551615. The points repeat after `n_points` points |
  | `n_points` | `uint64_t` | none (count) | the count of points in the rule. | a whole number from 1 to 18446744073709551615 |
  | `generator` | `const uint64_t *` | none | the generating vector. Not null. The caller owns it; the function only reads it. | a list of whole numbers. Its length must equal the length of `out` |
  | `generator_len` | `size_t` | none (count) | count of elements of `generator`. | the real size of that array |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** One number for each dimension, each from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `n_points` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const uint64_t g[2] = {1, 55};
    double out[2];
    int32_t code = rm_qmc_lattice_point(3, 89, g, 2, out, 2, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 2; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.033707865168539325 0.8539325842696629
  ```

- **Method:** Each number is the index times the generator number, reduced to the remainder of a division by `n_points`, divided by `n_points`.

### `korobov_generator`

- **In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

- **Call:** `int32_t rm_qmc_korobov_generator(uint64_t a, uint64_t n_points, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `a` | `uint64_t` | none | the base number. | a whole number from 0 to 18446744073709551615 |
  | `n_points` | `uint64_t` | none (count) | the count of points in the rule. | a whole number from 1 to 18446744073709551615 |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `n_points`. Each number is from 0 up to, but not including, `n_points`. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `n_points` is 0. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    uint64_t out[3];
    int32_t code = rm_qmc_korobov_generator(76, 89, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%llu", k ? " " : "", (unsigned long long)out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  1 76 80
  ```

- **Method:** It multiplies by `a` at each step and keeps the remainder of the division by `n_points`.

### `shifted_lattice_point`

- **In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

- **Call:** `int32_t rm_qmc_shifted_lattice_point(uint64_t n, uint64_t n_points, const uint64_t *generator, size_t generator_len, const double *shift, size_t shift_len, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_shifted_lattice_point_f32(uint64_t n, uint64_t n_points, const uint64_t *generator, size_t generator_len, const float *shift, size_t shift_len, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | any whole number from 0 to 18446744073709551615 |
  | `n_points` | `uint64_t` | none (count) | the count of points in the rule. | a whole number from 1 to 18446744073709551615 |
  | `generator` | `const uint64_t *` | none | the generating vector. Not null. The caller owns it; the function only reads it. | a list of whole numbers. Its length must equal the length of `out` |
  | `generator_len` | `size_t` | none (count) | count of elements of `generator`. | the real size of that array |
  | `shift` | `const double *` | none (0 to 1) | the shifts. Not null. The caller owns it; the function only reads it. | a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out` |
  | `shift_len` | `size_t` | none (count) | count of elements of `shift`. | the real size of that array |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `n_points` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const uint64_t g[2] = {1, 55};
    const double s[2] = {0.25, 0.5};
    double out[2];
    int32_t code = rm_qmc_shifted_lattice_point(3, 89, g, 2, s, 2, out, 2, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 2; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.2837078651685393 0.3539325842696629
  ```

- **Method:** It takes the lattice point, adds the shift and drops the whole part.

### `embedded_lattice_point`

- **In plain words:** Fills one point of a lattice rule that you can extend: the first 2 to the power `m` points are a lattice for each `m` up to `m_max`. Use it when you do not know the count of points before you start.

- **Call:** `int32_t rm_qmc_embedded_lattice_point(uint64_t i, uint32_t m_max, const uint64_t *generator, size_t generator_len, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_embedded_lattice_point_f32(uint64_t i, uint32_t m_max, const uint64_t *generator, size_t generator_len, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `i` | `uint64_t` | none (index) | index of the point. | 0 to 18446744073709551615 |
  | `m_max` | `uint32_t` | none | base-2 logarithm of the largest count of points. | the function gives an error if it is too large |
  | `generator` | `const uint64_t *` | none | the generating vector: one whole number for each dimension. Not null. The caller owns it; the function only reads it. | each 0 to 18446744073709551615 |
  | `generator_len` | `size_t` | none (count) | count of elements of `generator`. | the real size of that array |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The generating vector is empty or not valid, or `m_max` is too large. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const uint64_t g[2] = {1, 5};
    double out[2];
    int32_t code = rm_qmc_embedded_lattice_point(3, 4, g, 2, out, 2, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 2; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.75 0.75
  ```

- **Method:** It reverses the bits of the index to get the place in the lattice and multiplies by the generating vector.

### `embedded_lattice_point_u64`

- **In plain words:** Gives the same point as `embedded_lattice_point`, but as whole numerators. Use it when a rounding error is not allowed.

- **Call:** `int32_t rm_qmc_embedded_lattice_point_u64(uint64_t i, uint32_t m_max, const uint64_t *generator, size_t generator_len, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `i` | `uint64_t` | none (index) | index of the point. | 0 to 18446744073709551615 |
  | `m_max` | `uint32_t` | none | base-2 logarithm of the largest count of points. | the function gives an error if it is too large |
  | `generator` | `const uint64_t *` | none | the generating vector: one whole number for each dimension. Not null. The caller owns it; the function only reads it. | each 0 to 18446744073709551615 |
  | `generator_len` | `size_t` | none (count) | count of elements of `generator`. | the real size of that array |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds one numerator for each dimension. The denominator is 2 to the power `m_max`. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The same as for `embedded_lattice_point`. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const uint64_t g[2] = {1, 5};
    uint64_t out[2];
    int32_t code = rm_qmc_embedded_lattice_point_u64(3, 4, g, 2, out, 2, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 2; k++) printf("%s%llu", k ? " " : "", (unsigned long long)out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  12 12
  ```

- **Method:** It does the same whole-number steps as `embedded_lattice_point` and stops before the division.

### `cbc_generator`

- **In plain words:** Builds a generating vector for a lattice rule, one number at a time, so that the error criterion stays small. Use it when you want a lattice rule that fits your weights.

- **Call:** `int32_t rm_qmc_cbc_generator(uint64_t n_points, const double *weights, size_t weights_len, uint64_t *out, size_t out_len, double *work, size_t work_len, double *criterion, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_cbc_generator_f32(uint64_t n_points, const float *weights, size_t weights_len, uint64_t *out, size_t out_len, float *work, size_t work_len, float *criterion, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n_points` | `uint64_t` | none (count) | count of points of the set. | 2 or more for the lattice functions |
  | `weights` | `const double *` | none | one weight for each dimension. Not null. The caller owns it; the function only reads it. | each 0 or more |
  | `weights_len` | `size_t` | none (count) | count of elements of `weights`. | the real size of that array |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `work` | `double *` | none | scratch space that the function overwrites. Not null. The caller owns it; the function writes to it. | `work_len` elements |
  | `work_len` | `size_t` | none (count) | size of the scratch list. | the length of `points` (star discrepancy) or `n_points` (CBC), exactly |
  | `criterion` | `double *` | none | receives the criterion of the generator. Not null. The caller owns it; the function writes to it. | one writable value |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The generating vector, one whole number for each dimension, and the criterion of the finished lattice. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `n_points` is below 2, a weight is not valid, or the length of the scratch list is not `n_points`. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double w[2] = {1.0, 1.0};
    uint64_t gen[2];
    double work[89];
    double criterion;
    int32_t code = rm_qmc_cbc_generator(89, w, 2, gen, 2, work, 89, &criterion, NULL);
    if (code != 0) return 1;
    printf("%llu %llu %.17g\n", (unsigned long long)gen[0], (unsigned long long)gen[1], criterion);
    return 0;
  }
  ```

  ```text
  1 34 0.0016571132675990974
  ```

- **Method:** It runs the component-by-component (CBC) search: for each dimension it picks the number with the smallest criterion.

### `lattice_criterion`

- **In plain words:** Tells you how good a lattice rule is for a set of weights. A smaller number is better. Use it to compare generating vectors.

- **Call:** `int32_t rm_qmc_lattice_criterion(uint64_t n_points, const uint64_t *generator, size_t generator_len, const double *weights, size_t weights_len, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_lattice_criterion_f32(uint64_t n_points, const uint64_t *generator, size_t generator_len, const float *weights, size_t weights_len, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n_points` | `uint64_t` | none (count) | count of points of the set. | 2 or more for the lattice functions |
  | `generator` | `const uint64_t *` | none | the generating vector: one whole number for each dimension. Not null. The caller owns it; the function only reads it. | each 0 to 18446744073709551615 |
  | `generator_len` | `size_t` | none (count) | count of elements of `generator`. | the real size of that array |
  | `weights` | `const double *` | none | one weight for each dimension. Not null. The caller owns it; the function only reads it. | each 0 or more |
  | `weights_len` | `size_t` | none (count) | count of elements of `weights`. | the real size of that array |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float that is 0 or more. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `n_points` is below 2, a weight is not valid, or the generating vector is not valid. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const uint64_t g[2] = {1, 55};
    const double w[2] = {1.0, 1.0};
    double out;
    int32_t code = rm_qmc_lattice_criterion(89, g, 2, w, 2, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.0016571132675990974
  ```

- **Method:** It sums a closed-form weighted error over all points of the lattice.

### `mix64`

- **In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

- **Call:** `int32_t rm_qmc_mix64(uint64_t x, uint64_t *out, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `x` | `uint64_t` | none | any whole number from 0 to 18446744073709551615. | 0 to 18446744073709551615 |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A whole number from 0 to 18446744073709551615. The same input always gives the same result. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: It never fails. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    uint64_t out;
    int32_t code = rm_qmc_mix64(1, &out, NULL);
    if (code != 0) return 1;
    printf("%llu\n", (unsigned long long)out);
    return 0;
  }
  ```

  ```text
  10451216379200822465
  ```

- **Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### `dimension_seed`

- **In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

- **Call:** `int32_t rm_qmc_dimension_seed(uint64_t seed, size_t j, uint64_t *out, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `seed` | `uint64_t` | none (key) | the main key. | any whole number from 0 to 18446744073709551615 |
  | `j` | `size_t` | none (place) | the place of the dimension. | counted from 0. Any whole number that fits the type `usize` |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A whole number from 0 to 18446744073709551615. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: It never fails. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    uint64_t out;
    int32_t code = rm_qmc_dimension_seed(42, 3, &out, NULL);
    if (code != 0) return 1;
    printf("%llu\n", (unsigned long long)out);
    return 0;
  }
  ```

  ```text
  10247000711120590919
  ```

- **Method:** It mixes the main key with the mixed place number.

### `scrambled_radical_inverse`

- **In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

- **Call:** `int32_t rm_qmc_scrambled_radical_inverse(uint64_t n, uint32_t base, uint64_t seed, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_scrambled_radical_inverse_f32(uint64_t n, uint32_t base, uint64_t seed, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index. | a whole number from 0 to 18446744073709551615 |
  | `base` | `uint32_t` | none | a prime number from 2 to 7919. It must be one of the first 1000 primes. | 2 to 4294967295 |
  | `seed` | `uint64_t` | none (key) | the key. | any whole number from 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. Index 0 does not always give 0. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `base` is not one of the first 1000 primes. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out;
    int32_t code = rm_qmc_scrambled_radical_inverse(5, 3, 42, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.82615694441671284
  ```

- **Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### `scrambled_halton_point`

- **In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

- **Call:** `int32_t rm_qmc_scrambled_halton_point(uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_scrambled_halton_point_f32(uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | a whole number from 0 to 18446744073709551615 |
  | `seed` | `uint64_t` | none (key) | the key. | any whole number from 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of `out` is 0 or above 1000. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[3];
    int32_t code = rm_qmc_scrambled_halton_point(5, 42, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.67254595852117938 0.84665418975837314 0.55335602454756128
  ```

- **Method:** It scrambles each number with its own key from `dimension_seed`.

### `permuted_radical_inverse`

- **In plain words:** Gives the mirrored-digit number of an index, with the digits permuted by a seed. Use it to get a different but equally even sequence for each seed.

- **Call:** `int32_t rm_qmc_permuted_radical_inverse(uint64_t n, uint32_t base, uint64_t seed, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_permuted_radical_inverse_f32(uint64_t n, uint32_t base, uint64_t seed, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | 0 to 18446744073709551615 |
  | `base` | `uint32_t` | none | base of the digits. | 2 to 4294967295 |
  | `seed` | `uint64_t` | none (key) | key of the scramble. | 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `base` is below 2, or is not one of the first 54 primes. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out;
    int32_t code = rm_qmc_permuted_radical_inverse(5, 3, 42, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.42035491686673421
  ```

- **Method:** It permutes the digits with a table made from the seed, and then makes the radical inverse.

### `permuted_halton_point`

- **In plain words:** Fills one Halton point with permuted digits. Use it when plain Halton points show a pattern in many dimensions.

- **Call:** `int32_t rm_qmc_permuted_halton_point(uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_permuted_halton_point_f32(uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | 0 to 18446744073709551615 |
  | `seed` | `uint64_t` | none (key) | key of the scramble. | 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of the output is 0 or above 54. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[3];
    int32_t code = rm_qmc_permuted_halton_point(5, 42, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.94053763245664812 0.14313704987179057 0.84717821431559182
  ```

- **Method:** It takes the permuted radical inverse in the prime base of each place.

### `owen_scramble_u64`

- **In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

- **Call:** `int32_t rm_qmc_owen_scramble_u64(uint64_t x, uint64_t seed, uint64_t *out, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `x` | `uint64_t` | none | a fixed-point number. | any whole number from 0 to 18446744073709551615 |
  | `seed` | `uint64_t` | none (key) | the key. | any whole number from 0 to 18446744073709551615 |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: It never fails. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    uint64_t out;
    int32_t code = rm_qmc_owen_scramble_u64(5, 42, &out, NULL);
    if (code != 0) return 1;
    printf("%llu\n", (unsigned long long)out);
    return 0;
  }
  ```

  ```text
  4291600078519012591
  ```

- **Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### `owen_van_der_corput`

- **In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

- **Call:** `int32_t rm_qmc_owen_van_der_corput(uint64_t n, uint64_t seed, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_owen_van_der_corput_f32(uint64_t n, uint64_t seed, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index. | a whole number from 0 to 18446744073709551615 |
  | `seed` | `uint64_t` | none (key) | the key. | any whole number from 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float (`f32` or `f64`) from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: It never fails. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out;
    int32_t code = rm_qmc_owen_van_der_corput(5, 42, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.64776911619995703
  ```

- **Method:** It mirrors the bits of the index, scrambles them with `owen_scramble_u64` and cuts the result.

### `owen_sobol_point`

- **In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

- **Call:** `int32_t rm_qmc_owen_sobol_point(uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_owen_sobol_point_f32(uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | a whole number from 0 to 18446744073709551615 |
  | `seed` | `uint64_t` | none (key) | the key. | any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** One float (`f32` or `f64`) for each dimension, each from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of `out` is 0 or above 1000. The list stays as it was. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[3];
    int32_t code = rm_qmc_owen_sobol_point(5, 42, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.26113691968398051 0.4799621676976476 0.93500552600199804
  ```

- **Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimension_seed`.

### `digital_shift_sobol_point`

- **In plain words:** Fills one Sobol point and then shifts its bits with a key made from the seed. Use it to get many different but even Sobol sets.

- **Call:** `int32_t rm_qmc_digital_shift_sobol_point(uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_digital_shift_sobol_point_f32(uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | 0 to 18446744073709551615 |
  | `seed` | `uint64_t` | none (key) | key of the scramble. | 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of the output is 0 or above 1000. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[3];
    int32_t code = rm_qmc_digital_shift_sobol_point(5, 42, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.52956411881005983 0.94848711797023344 0.69561978879734232
  ```

- **Method:** It combines each Sobol coordinate with a 64-bit word made from the seed, with exclusive or.

### `lms_sobol_point_u64`

- **In plain words:** Fills one scrambled Sobol point as whole numbers. Use it when you want your own conversion to floats.

- **Call:** `int32_t rm_qmc_lms_sobol_point_u64(uint64_t n, uint64_t seed, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | 0 to 18446744073709551615 |
  | `seed` | `uint64_t` | none (key) | key of the scramble. | 0 to 18446744073709551615 |
  | `out` | `uint64_t *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds one whole number for each dimension. The number `x` stands for `x` divided by 2 to the power 64. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of the output is 0 or above 1000. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    uint64_t out[3];
    int32_t code = rm_qmc_lms_sobol_point_u64(5, 42, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%llu", k ? " " : "", (unsigned long long)out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  13384033559307240174 16235933655682346099 10214552960507066015
  ```

- **Method:** It mixes the bits of each Sobol coordinate with a lower-triangular matrix made from the seed, then adds a digital shift.

### `lms_sobol_point`

- **In plain words:** Fills one scrambled Sobol point with the linear matrix scramble. Use it to get many even Sobol sets from seeds.

- **Call:** `int32_t rm_qmc_lms_sobol_point(uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_lms_sobol_point_f32(uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `n` | `uint64_t` | none (index) | index of the point. | 0 to 18446744073709551615 |
  | `seed` | `uint64_t` | none (key) | key of the scramble. | 0 to 18446744073709551615 |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `out_len` | `size_t` | none (count) | count of numbers to write: the dimension. | 1 to 1000, less for some functions (see Errors) |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of the output is 0 or above 1000. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    double out[3];
    int32_t code = rm_qmc_lms_sobol_point(5, 42, out, 3, NULL);
    if (code != 0) return 1;
    for (int k = 0; k < 3; k++) printf("%s%.17g", k ? " " : "", out[k]);
    printf("\n");
    return 0;
  }
  ```

  ```text
  0.72554991308099037 0.88015172709106582 0.55373202553750001
  ```

- **Method:** It makes the whole-number point of `lms_sobol_point_u64` and converts it to floats by truncation.

### `l2_star_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

- **Call:** `int32_t rm_qmc_l2_star_discrepancy_squared(const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_l2_star_discrepancy_squared_f32(const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `dim` | `size_t` | none (count) | the count of numbers in one point. | a whole number of 1 or more |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.25, 0.25, 0.75, 0.75};
    double out;
    int32_t code = rm_qmc_l2_star_discrepancy_squared(p, 4, 2, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.031032986111111105
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `centered_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

- **Call:** `int32_t rm_qmc_centered_discrepancy_squared(const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_centered_discrepancy_squared_f32(const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `dim` | `size_t` | none (count) | the count of numbers in one point. | a whole number of 1 or more |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.25, 0.25, 0.75, 0.75};
    double out;
    int32_t code = rm_qmc_centered_discrepancy_squared(p, 4, 2, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.062282986111110938
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `wrap_around_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

- **Call:** `int32_t rm_qmc_wrap_around_discrepancy_squared(const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_wrap_around_discrepancy_squared_f32(const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `dim` | `size_t` | none (count) | the count of numbers in one point. | a whole number of 1 or more |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.25, 0.25, 0.75, 0.75};
    double out;
    int32_t code = rm_qmc_wrap_around_discrepancy_squared(p, 4, 2, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.12847222222222232
  ```

- **Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### `mixture_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

- **Call:** `int32_t rm_qmc_mixture_discrepancy_squared(const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_mixture_discrepancy_squared_f32(const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `dim` | `size_t` | none (count) | the count of numbers in one point. | a whole number of 1 or more |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.25, 0.25, 0.75, 0.75};
    double out;
    int32_t code = rm_qmc_mixture_discrepancy_squared(p, 4, 2, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.11626519097222188
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `symmetric_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the symmetric measure. Use it when a point and its mirror image in the cube must count the same.

- **Call:** `int32_t rm_qmc_symmetric_discrepancy_squared(const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_symmetric_discrepancy_squared_f32(const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `dim` | `size_t` | none (count) | count of numbers in one point. | 1 or more |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is outside 0 to 1. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.25, 0.25, 0.75, 0.75};
    double out;
    int32_t code = rm_qmc_symmetric_discrepancy_squared(p, 4, 2, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.49652777777777768
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `unanchored_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the unanchored measure. Use it when boxes that touch no corner must count too.

- **Call:** `int32_t rm_qmc_unanchored_discrepancy_squared(const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_unanchored_discrepancy_squared_f32(const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `dim` | `size_t` | none (count) | count of numbers in one point. | 1 or more |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is outside 0 to 1. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.25, 0.25, 0.75, 0.75};
    double out;
    int32_t code = rm_qmc_unanchored_discrepancy_squared(p, 4, 2, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.0088975694444444441
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points.

### `weighted_l2_star_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the L2 star measure and one weight for each dimension. Use it when some dimensions matter more.

- **Call:** `int32_t rm_qmc_weighted_l2_star_discrepancy_squared(const double *points, size_t points_len, size_t dim, const double *weights, size_t weights_len, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_weighted_l2_star_discrepancy_squared_f32(const float *points, size_t points_len, size_t dim, const float *weights, size_t weights_len, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `dim` | `size_t` | none (count) | count of numbers in one point. | 1 or more |
  | `weights` | `const double *` | none | one weight for each dimension. Not null. The caller owns it; the function only reads it. | each 0 or more |
  | `weights_len` | `size_t` | none (count) | count of elements of `weights`. | the real size of that array |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is outside 0 to 1. Or the length of `weights` is not `dim`, or a weight is not valid. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.25, 0.25, 0.75, 0.75};
    const double w[2] = {1.0, 1.0};
    double out;
    int32_t code = rm_qmc_weighted_l2_star_discrepancy_squared(p, 4, 2, w, 2, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.072699652777777679
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points, with the weights.

### `weighted_centered_discrepancy_squared`

- **In plain words:** Tells you how uneven a set of points is, with the centered measure and one weight for each dimension. Use it when some dimensions matter more.

- **Call:** `int32_t rm_qmc_weighted_centered_discrepancy_squared(const double *points, size_t points_len, size_t dim, const double *weights, size_t weights_len, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_weighted_centered_discrepancy_squared_f32(const float *points, size_t points_len, size_t dim, const float *weights, size_t weights_len, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `dim` | `size_t` | none (count) | count of numbers in one point. | 1 or more |
  | `weights` | `const double *` | none | one weight for each dimension. Not null. The caller owns it; the function only reads it. | each 0 or more |
  | `weights_len` | `size_t` | none (count) | count of elements of `weights`. | the real size of that array |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float that is 0 or more. It is the square of the discrepancy. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is outside 0 to 1. Or the length of `weights` is not `dim`, or a weight is not valid. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.25, 0.25, 0.75, 0.75};
    const double w[2] = {1.0, 1.0};
    double out;
    int32_t code = rm_qmc_weighted_centered_discrepancy_squared(p, 4, 2, w, 2, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.062282986111110938
  ```

- **Method:** It sums closed-form terms over all points and all pairs of points, with the weights.

### `star_discrepancy_1d`

- **In plain words:** Tells you the star discrepancy of points on a line. It is not squared. Use it when you need the largest gap between the count of points and the ideal count.

- **Call:** `int32_t rm_qmc_star_discrepancy_1d(const double *points, size_t points_len, double *work, size_t work_len, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_star_discrepancy_1d_f32(const float *points, size_t points_len, float *work, size_t work_len, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `work` | `double *` | none | scratch space that the function overwrites. Not null. The caller owns it; the function writes to it. | `work_len` elements |
  | `work_len` | `size_t` | none (count) | size of the scratch list. | the length of `points` (star discrepancy) or `n_points` (CBC), exactly |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float from 0 to 1. It is the discrepancy itself, not the square. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of the scratch list is not the length of `points`, the list of points is empty, or a number is outside 0 to 1. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.125, 0.375, 0.625, 0.875};
    double work[4];
    double out;
    int32_t code = rm_qmc_star_discrepancy_1d(p, 4, work, 4, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.125
  ```

- **Method:** It sorts the points in the scratch list and takes the largest gap to the ideal steps.

### `star_discrepancy_2d`

- **In plain words:** Tells you the star discrepancy of points on a plane. It is not squared. Use it when you need the largest gap between the count of points and the ideal count.

- **Call:** `int32_t rm_qmc_star_discrepancy_2d(const double *points, size_t points_len, double *work, size_t work_len, double *out, rm_qmc_error_detail *detail);`
- **Single precision:** `int32_t rm_qmc_star_discrepancy_2d_f32(const float *points, size_t points_len, float *work, size_t work_len, float *out, rm_qmc_error_detail *detail);` It uses `float` in place of `double`, and the same method.
- **Inputs:**

  | Name | C type | Unit | Meaning, null and owner | Limits |
  |---|---|---|---|---|
  | `points` | `const double *` | none (0 to 1) | the points, one after another. Not null. The caller owns it; the function only reads it. | each number from 0 to 1; the length is a positive multiple of `dim` |
  | `points_len` | `size_t` | none (count) | count of elements of `points`. | the real size of that array |
  | `work` | `double *` | none | scratch space that the function overwrites. Not null. The caller owns it; the function writes to it. | `work_len` elements |
  | `work_len` | `size_t` | none (count) | size of the scratch list. | the length of `points` (star discrepancy) or `n_points` (CBC), exactly |
  | `out` | `double *` | none | receives the result. Not null. The caller owns it; the function writes to it. | writable |
  | `detail` | `rm_qmc_error_detail *` | none | receives the error detail. May be null. | null or one writable struct |

- **Result:** A float from 0 to 1. It is the discrepancy itself, not the square. The function writes it through `out` and returns the status code. It writes `out` only when the code is 0.
- **Errors:** the code is not 0 when: The length of the scratch list is not the length of `points`, the list of points is empty, the length is odd, or a number is outside 0 to 1. A pointer that is null gives `RM_QMC_NULL_POINTER`; a length that does not match gives `RM_QMC_LENGTH_MISMATCH`. Read the kind with `rm_qmc_error_kind(code)` and the input with `detail->field` and `detail->reason`. Correct that argument.
- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_qmc.h"

  int main(void) {
    const double p[4] = {0.25, 0.25, 0.75, 0.75};
    double work[4];
    double out;
    int32_t code = rm_qmc_star_discrepancy_2d(p, 4, work, 4, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
  }
  ```

  ```text
  0.4375
  ```

- **Method:** It sorts the points and checks each box that has a point on its upper corner.

## Errors

| Kind | Macro | Name |
|---|---|---|
| 0 | `RM_QMC_OK` | `ok` |
| 1 | `RM_QMC_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_QMC_LENGTH_MISMATCH` | `length_mismatch` |
| 3 | `RM_QMC_NULL_POINTER` | `null_pointer` |
| 4 | `RM_QMC_PANIC` | `panic` |
| 5 | `RM_QMC_UNKNOWN_ERROR` | `unknown_error` |

Success is 0. An error is `kind + 256 * (position + 1)`, where `position`
is the zero-based C argument position, including slice lengths. When no
argument is identified, the code is the kind alone. Use `rm_qmc_error_kind`
or `rm_qmc_error_kind_name` with the full code. Unknown kinds have name
`unknown`. Only decode `code / 256 - 1` as a position when `code >= 256`.
For example, 770 = 2 + 256 * (2 + 1) means a length mismatch of argument 2,
`generator`, in `rm_qmc_lattice_point`; `generator_len` is argument 3.

### Error details

The final argument of each result-writing function is a caller-owned
`rm_qmc_error_detail *detail`. `NULL` is allowed and skips detail writing.
A non-null pointer must be aligned and writable for one struct, must not
overlap another argument, and must belong to just one call in progress.
The library stores no error state. It clears every member to zero on success;
on failure, `code` equals the returned status.

The struct size is 208 bytes. Its fields are:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

Only read numeric data when its bit is present in `set`:

| Bit | Macro | Valid field |
|---|---|---|
| 1 | `RM_QMC_DETAIL_EXPECTED` | `expected` |
| 2 | `RM_QMC_DETAIL_FOUND` | `found` |
| 4 | `RM_QMC_DETAIL_INDEX` | `index` |
| 8 | `RM_QMC_DETAIL_EXPECTED_VALUE` | `expected_value` |
| 16 | `RM_QMC_DETAIL_FOUND_VALUE` | `found_value` |

A length mismatch fills `expected` and `found`, setting both bits. No current
QMC error fills `index` or the two doubles; their bits remain clear.
`field` preserves the core name, while the status code identifies the C
argument (for example, a core output dimension name can map to `out_len`).
`reason` carries the core invalid-input text, `the pointer is null` for a
null pointer, or `the library had an internal error` for a caught panic.
A length mismatch has an empty reason; use its numeric fields.
Both strings are UTF-8 and null terminated; long text is truncated at a UTF-8
boundary to 31 or 127 bytes. Empty text begins with a null byte.

## Number types

The name is `rm_qmc_<function>` for f64 (`double`), with `_f32` appended
for f32 (`float`). Integer functions have one export. Rust arguments retain
their order; each slice becomes a pointer and an element count (`size_t`).
Caller-owned work buffers retain their Rust argument positions. CBC appends
its scalar `criterion` output after `work, work_len`. Other functions append
`out`, or `out, out_len` for a point or array, then `detail`.
Every such export returns an `int32_t` code, including wrappers for infallible
Rust functions. The three code/version helpers return values directly.

`RM_QMC_MAX_DIMENSION` is 1000. Point coordinates are dimensionless and in
`[0, 1)`, truncated from exact fractions. Fixed-point `uint64_t` coordinates
represent the integer divided by `2^64`, except embedded lattice numerators,
whose denominator is `2^m_max`. Functions ending in `_squared` return
the square; star discrepancy returns the discrepancy itself. Discrepancies
accept coordinates in `[0, 1]`, and have no dimension or point-count cap.

`rm_qmc_fraction` is 32 bytes: four `uint64_t` members `num_lo`, `num_hi`,
`den_lo`, `den_hi`, at offsets 0, 8, 16, 24. The numerator is
`num_lo + 2^64 * num_hi`; the denominator is `den_lo + 2^64 * den_hi`.
The halves avoid requiring a C extension for `u128`.

`rm_qmc_sobol_table` is caller-owned opaque storage: 4097 `uint64_t` words,
32776 bytes, alignment 8, with capacity `RM_QMC_SOBOL_TABLE_CAPACITY` (64).
Only `rm_qmc_sobol_table_init` may write it. Initialize with a dimension
from 1 to 64 and check code 0 before use; do not inspect or change `storage`.
For dimensions above 64, use `rm_qmc_sobol_point` (up to 1000).
The cached single-point functions accept a nonempty coordinate prefix;
`rm_qmc_sobol_points_with` requires exactly `count * table dimension` outputs.
Sobol uses the crate's own direction numbers and natural index order;
high-dimensional quality is not tuned.

### Pointers, memory and threads

Check the code before using a result. Result outputs are written only on code
0; argument validation occurs before output mutation. The detail struct is
written on both success and failure. Scalar output pointers need space for
one value; point and batch buffers need `out_len` elements. Batch layouts
are row-major, with adjacent coordinates of each point stored together.

All input and output pointers other than `detail` must be non-null, even at
length zero. A zero-length slice can use an aligned dummy object pointer.
Null arguments return `RM_QMC_NULL_POINTER` with their argument position.
Non-null pointers must be aligned, live for the call, and have sufficient
readable or writable storage. Each slice must lie within one allocation and
span no more than `isize::MAX` bytes. Output memory must be exclusive and
must not overlap inputs; detail memory must not overlap any other argument.
Invalid non-null pointers or forged Sobol tables violate the caller contract;
the library cannot validate them.

With `std`, Rust unwinding panics are caught and reported as `RM_QMC_PANIC`.
An aborting panic cannot be caught. The `no_std` firmware panic handler loops;
it does not return a status. The core methods return errors for bad input.

Calls may run concurrently on any thread with separate output buffers and
one detail struct per call in progress. Many threads may read a successfully
initialized Sobol table concurrently; initialization requires exclusive access.
`rm_qmc_error_kind_name` and `rm_qmc_version` return static null-terminated
strings: never free or modify them. `rm_qmc_version` reports the core version.

## Accuracy

The result bits of this binding are the same as the result bits of the Rust core. A point function cuts an exact fraction and does not round.
The [validation report](https://github.com/ricemath/ricemath-qmc/blob/main/docs/validation-report.json) compares the Rust core with exact reference values: whole-number fractions for points, and mpmath at 50 digits for discrepancies. Where the method is the same, it also compares with scipy.
For each function, the report gives the count of test rows and the largest error.
Point and whole-number rows agree bit for bit, so their largest error is 0.
These values hold for the test inputs only. They are not an error limit for other inputs.

Not in this language: `batch_kernel`, `l2_star_discrepancy_squared_batch`, `centered_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`.

The discrepancy batch functions and `batch_kernel` are in the Rust library only.

## Release notes

Newest first. The [full list of changes](https://github.com/ricemath/ricemath-qmc/blob/main/CHANGELOG.md) is in CHANGELOG.md.

- **Unreleased:** the C library is in this repository. It is in no package registry. Build it from a checkout, as in Install.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-qmc/issues).

## Technical notes

`capi/` is a thin C layer over the Rust crate, with no formula of its own.
Each result has the bits of the corresponding Rust result on every platform.
The library has no shared mutable state and allocates no memory. It is
`no_std` without the default feature `std`. Only the C boundary uses `unsafe`;
the core Rust crate forbids unsafe code. Publishing is disabled.

The table lists every export, in header order by module.

| Module | Export | Arguments in order | Output |
|---|---|---|---|
| codes | `rm_qmc_error_kind` | `int32_t code` | Kind (`code & 255`) returned directly |
| codes | `rm_qmc_error_kind_name` | `int32_t code` | Static kind-name string returned directly |
| codes | `rm_qmc_version` | `void` | Static core-version string returned directly |
| radical | `rm_qmc_radical_inverse` | `uint64_t n, uint32_t base, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| radical | `rm_qmc_radical_inverse_f32` | `uint64_t n, uint32_t base, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| radical | `rm_qmc_van_der_corput` | `uint64_t n, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| radical | `rm_qmc_van_der_corput_f32` | `uint64_t n, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| radical | `rm_qmc_unit_from_u64` | `uint64_t x, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| radical | `rm_qmc_unit_from_u64_f32` | `uint64_t x, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| radical | `rm_qmc_radical_inverse_exact` | `uint64_t n, uint32_t base, rm_qmc_fraction *out, rm_qmc_error_detail *detail` | `out`: rm_qmc_fraction value |
| halton | `rm_qmc_nth_prime` | `size_t j, uint32_t *out, rm_qmc_error_detail *detail` | `out`: uint32_t value |
| halton | `rm_qmc_halton_point` | `uint64_t n, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| halton | `rm_qmc_halton_point_f32` | `uint64_t n, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| hash | `rm_qmc_mix64` | `uint64_t x, uint64_t *out, rm_qmc_error_detail *detail` | `out`: uint64_t value |
| hash | `rm_qmc_dimension_seed` | `uint64_t seed, size_t j, uint64_t *out, rm_qmc_error_detail *detail` | `out`: uint64_t value |
| owen | `rm_qmc_owen_van_der_corput` | `uint64_t n, uint64_t seed, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| owen | `rm_qmc_owen_van_der_corput_f32` | `uint64_t n, uint64_t seed, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| owen | `rm_qmc_owen_scramble_u64` | `uint64_t x, uint64_t seed, uint64_t *out, rm_qmc_error_detail *detail` | `out`: uint64_t value |
| permuted | `rm_qmc_scrambled_radical_inverse` | `uint64_t n, uint32_t base, uint64_t seed, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| permuted | `rm_qmc_scrambled_radical_inverse_f32` | `uint64_t n, uint32_t base, uint64_t seed, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| permuted | `rm_qmc_scrambled_halton_point` | `uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| permuted | `rm_qmc_scrambled_halton_point_f32` | `uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| permuted | `rm_qmc_leaped_halton_point` | `uint64_t n, uint64_t leap, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| permuted | `rm_qmc_leaped_halton_point_f32` | `uint64_t n, uint64_t leap, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| permuted | `rm_qmc_permuted_radical_inverse` | `uint64_t n, uint32_t base, uint64_t seed, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| permuted | `rm_qmc_permuted_radical_inverse_f32` | `uint64_t n, uint32_t base, uint64_t seed, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| permuted | `rm_qmc_permuted_halton_point` | `uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| permuted | `rm_qmc_permuted_halton_point_f32` | `uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| owen_sobol | `rm_qmc_owen_sobol_point` | `uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| owen_sobol | `rm_qmc_owen_sobol_point_f32` | `uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| owen_sobol | `rm_qmc_digital_shift_sobol_point` | `uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| owen_sobol | `rm_qmc_digital_shift_sobol_point_f32` | `uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| owen_sobol | `rm_qmc_lms_sobol_point_u64` | `uint64_t n, uint64_t seed, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: uint64_t array |
| owen_sobol | `rm_qmc_lms_sobol_point` | `uint64_t n, uint64_t seed, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| owen_sobol | `rm_qmc_lms_sobol_point_f32` | `uint64_t n, uint64_t seed, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| batch | `rm_qmc_hammersley_point` | `uint64_t i, uint64_t n_points, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| batch | `rm_qmc_hammersley_point_f32` | `uint64_t i, uint64_t n_points, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| batch | `rm_qmc_halton_points` | `uint64_t start, size_t dim, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| batch | `rm_qmc_halton_points_f32` | `uint64_t start, size_t dim, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| lattice | `rm_qmc_korobov_generator` | `uint64_t a, uint64_t n_points, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: uint64_t array |
| lattice | `rm_qmc_lattice_point` | `uint64_t n, uint64_t n_points, const uint64_t *generator, size_t generator_len, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| lattice | `rm_qmc_lattice_point_f32` | `uint64_t n, uint64_t n_points, const uint64_t *generator, size_t generator_len, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| lattice | `rm_qmc_shifted_lattice_point` | `uint64_t n, uint64_t n_points, const uint64_t *generator, size_t generator_len, const double *shift, size_t shift_len, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| lattice | `rm_qmc_shifted_lattice_point_f32` | `uint64_t n, uint64_t n_points, const uint64_t *generator, size_t generator_len, const float *shift, size_t shift_len, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| lattice | `rm_qmc_cbc_generator` | `uint64_t n_points, const double *weights, size_t weights_len, uint64_t *out, size_t out_len, double *work, size_t work_len, double *criterion, rm_qmc_error_detail *detail` | `out`: generator; `work`: scratch; `criterion`: scalar |
| lattice | `rm_qmc_cbc_generator_f32` | `uint64_t n_points, const float *weights, size_t weights_len, uint64_t *out, size_t out_len, float *work, size_t work_len, float *criterion, rm_qmc_error_detail *detail` | `out`: generator; `work`: scratch; `criterion`: scalar |
| lattice | `rm_qmc_lattice_criterion` | `uint64_t n_points, const uint64_t *generator, size_t generator_len, const double *weights, size_t weights_len, double *out, rm_qmc_error_detail *detail` | `out`: scalar |
| lattice | `rm_qmc_lattice_criterion_f32` | `uint64_t n_points, const uint64_t *generator, size_t generator_len, const float *weights, size_t weights_len, float *out, rm_qmc_error_detail *detail` | `out`: scalar |
| lattice | `rm_qmc_embedded_lattice_point` | `uint64_t i, uint32_t m_max, const uint64_t *generator, size_t generator_len, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: point coordinates |
| lattice | `rm_qmc_embedded_lattice_point_f32` | `uint64_t i, uint32_t m_max, const uint64_t *generator, size_t generator_len, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: point coordinates |
| lattice | `rm_qmc_embedded_lattice_point_u64` | `uint64_t i, uint32_t m_max, const uint64_t *generator, size_t generator_len, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: uint64_t array of numerators with denominator `2^m_max` |
| sobol | `rm_qmc_sobol_point` | `uint64_t n, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| sobol | `rm_qmc_sobol_point_f32` | `uint64_t n, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| sobol | `rm_qmc_sobol_point_u64` | `uint64_t n, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: uint64_t array |
| sobol | `rm_qmc_interlaced_sobol_point_u64` | `uint64_t n, uint32_t alpha, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: uint64_t array |
| sobol | `rm_qmc_interlaced_sobol_point` | `uint64_t n, uint32_t alpha, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| sobol | `rm_qmc_interlaced_sobol_point_f32` | `uint64_t n, uint32_t alpha, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| sobol table | `rm_qmc_sobol_table_init` | `size_t dim, rm_qmc_sobol_table *out, rm_qmc_error_detail *detail` | `out`: rm_qmc_sobol_table value |
| sobol table | `rm_qmc_sobol_point_u64_with` | `const rm_qmc_sobol_table *table, uint64_t n, uint64_t *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: uint64_t array |
| sobol table | `rm_qmc_sobol_point_with` | `const rm_qmc_sobol_table *table, uint64_t n, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| sobol table | `rm_qmc_sobol_point_with_f32` | `const rm_qmc_sobol_table *table, uint64_t n, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| sobol table | `rm_qmc_sobol_points_with` | `const rm_qmc_sobol_table *table, uint64_t start, size_t count, double *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: double array |
| sobol table | `rm_qmc_sobol_points_with_f32` | `const rm_qmc_sobol_table *table, uint64_t start, size_t count, float *out, size_t out_len, rm_qmc_error_detail *detail` | `out`: float array |
| discrepancy | `rm_qmc_l2_star_discrepancy_squared` | `const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| discrepancy | `rm_qmc_l2_star_discrepancy_squared_f32` | `const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| discrepancy | `rm_qmc_centered_discrepancy_squared` | `const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| discrepancy | `rm_qmc_centered_discrepancy_squared_f32` | `const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| discrepancy | `rm_qmc_wrap_around_discrepancy_squared` | `const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| discrepancy | `rm_qmc_wrap_around_discrepancy_squared_f32` | `const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| discrepancy | `rm_qmc_mixture_discrepancy_squared` | `const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail` | `out`: double value |
| discrepancy | `rm_qmc_mixture_discrepancy_squared_f32` | `const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail` | `out`: float value |
| discrepancy | `rm_qmc_symmetric_discrepancy_squared` | `const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_symmetric_discrepancy_squared_f32` | `const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_unanchored_discrepancy_squared` | `const double *points, size_t points_len, size_t dim, double *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_unanchored_discrepancy_squared_f32` | `const float *points, size_t points_len, size_t dim, float *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_weighted_l2_star_discrepancy_squared` | `const double *points, size_t points_len, size_t dim, const double *weights, size_t weights_len, double *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_weighted_l2_star_discrepancy_squared_f32` | `const float *points, size_t points_len, size_t dim, const float *weights, size_t weights_len, float *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_weighted_centered_discrepancy_squared` | `const double *points, size_t points_len, size_t dim, const double *weights, size_t weights_len, double *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_weighted_centered_discrepancy_squared_f32` | `const float *points, size_t points_len, size_t dim, const float *weights, size_t weights_len, float *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_star_discrepancy_1d` | `const double *points, size_t points_len, double *work, size_t work_len, double *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_star_discrepancy_1d_f32` | `const float *points, size_t points_len, float *work, size_t work_len, float *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_star_discrepancy_2d` | `const double *points, size_t points_len, double *work, size_t work_len, double *out, rm_qmc_error_detail *detail` | `out`: scalar |
| discrepancy | `rm_qmc_star_discrepancy_2d_f32` | `const float *points, size_t points_len, float *work, size_t work_len, float *out, rm_qmc_error_detail *detail` | `out`: scalar |

Permuted Halton supports at most 54 coordinates; its radical inverse accepts the first
54 prime bases. Digital shift and LMS use the core hash rules. Interlacing accepts
alpha 1 through 4 and at most floor(1000 / alpha) coordinates.


### Example

[capi/examples/example.c](https://github.com/ricemath/ricemath-qmc/blob/main/capi/examples/example.c) is a C99 program using
only the C standard library and this header. Build and run from the root:

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c target/release/libricemath_qmc_capi.a -ldl -lpthread -lm -o target/capi/example
target/capi/example
```

The gate compiles the example against both static and shared libraries and
compares each run with this captured output:

<!-- expected output of capi/examples/example.c -->
```text
van_der_corput(1) = 0.5
van_der_corput(2) = 0.25
van_der_corput(3) = 0.75
radical_inverse_exact(5, 3) = 7/9
halton_point(5) = 0.625 0.77777777777777768 0.039999999999999994
halton_point_f32(5) = 0.625 0.777777731 0.0399999991
sobol_point(0) = 0 0 0
sobol_point(1) = 0.5 0.5 0.5
sobol_point(2) = 0.25 0.75 0.25
sobol_point(3) = 0.75 0.25 0.75
l2_star_discrepancy_squared = 0.047687671802662035
lattice_point(3, 89) = 0.033707865168539325 0.8539325842696629
radical_inverse(5, 1): code=513 kind=1 position=1 name=invalid_input
field=base
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
