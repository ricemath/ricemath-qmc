# Java: ricemath-qmc

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qmc/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qmc/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-qmc/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-qmc/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qmc/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qmc/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qmc/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qmc/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qmc/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qmc/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qmc/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qmc/blob/main/vb/README.md)

This library makes quasi-random points that spread out evenly in a space.
Use them to estimate integrals, test a model, or compare designs.
It also measures how evenly points cover the space.
Coordinates have no physical units. They range from zero up to, but not including, one.
Discrepancies are dimensionless. Methods named `Squared` return the square.
Sobol uses this library's own direction numbers; their quality in high dimension is not tuned.

## Install

Use Java 22 or later and a 64-bit runtime. No Java dependency or JNI is needed.
The jar includes the native library:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-qmc</artifactId>
  <version>0.1.2</version>
</dependency>
```

For Gradle:

```groovy
repositories { mavenCentral() }
dependencies { implementation 'com.ricemath:ricemath-qmc:0.1.2' }
```

If the registry does not have this version, build it from the source:

From a clone of this repository, build the C library:

```sh
cargo build --release -p ricemath-qmc-capi
```

Compile the Java files and make a jar:

```sh
mkdir -p build/classes
javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')
jar --create --file build/ricemath-qmc.jar -C build/classes .
```

Put `build/ricemath-qmc.jar` on the class path. Set the system property
`ricemath.qmc.lib` to the full path of the C library file from `target/release/`,
and run Java with `--enable-native-access=ALL-UNNAMED`:

```sh
java --enable-native-access=ALL-UNNAMED -Dricemath.qmc.lib=/absolute/path/to/library -cp build/ricemath-qmc.jar:. Example
```

Bundled platforms are Linux (glibc) x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. Windows aarch64 is not bundled.
Run Java with `--enable-native-access=ALL-UNNAMED`.

The loader tries `ricemath.qmc.lib`, then `RICEMATH_QMC_LIB`, then
`native/<os>-<arch>/<file>` in the jar, then `java.library.path` and the system loader.
Here `os` is `linux`, `macos`, or `windows`; `arch` is `x86_64` or `aarch64`.
An unavailable choice falls through to the next one. If all choices fail, the error
names the platform and `ricemath.qmc.lib`, which can point to a separately built library.
A bundled native file is extracted into a private temporary directory for this JVM.
At normal shutdown the loader unloads the library, removes the file, and removes the directory.

For a source build, compile with `javac --release 22` and set
`-Dricemath.qmc.lib=/absolute/path/to/library`. The native file is
`libricemath_qmc_capi.so` on Linux, `libricemath_qmc_capi.dylib` on macOS,
or `ricemath_qmc_capi.dll` on Windows.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.qmc.Qmc;
import java.util.Arrays;

public class Example {
    public static void main(String[] args) {
        double[] point = new double[3];
        Qmc.haltonPoint(5, point);
        System.out.println(Arrays.toString(point));
        System.out.println(Qmc.vanDerCorput(6));
    }
}
```

It prints:

```text
[0.625, 0.7777777777777777, 0.039999999999999994]
0.375
```

## Errors

A failed native call throws `QmcException`, an unchecked exception.
The application can catch it and continue:

```java
try {
    Qmc.radicalInverse(5, 1);
} catch (com.ricemath.qmc.QmcException error) {
    System.out.println(error.kind());
    System.out.println(error.field());
    System.out.println(error.reason());
}
```

It prints:

```text
INVALID_INPUT
base
must be at least 2
```

`kind()` is `INVALID_INPUT`, `LENGTH_MISMATCH`, `NULL_POINTER`, `PANIC`, or
`UNKNOWN_ERROR`. `argument()` is the zero-based C argument, or -1 when unknown.
`field()` and `reason()` identify the input and explain the error. The C `code` field is decoded into `kind()` and `argument()`. A length error can have an empty `reason()`; read `expected()` and `found()` for the two lengths.
`set()` gives the presence bits for `expected()` (1), `found()` (2), `index()` (4),
`expectedValue()` (8), and `foundValue()` (16). Integer detail values retain unsigned bits.
Java null arrays cause `NullPointerException` before calling C.
Array outputs stay unchanged on native failure. No method returns a status number.

## Number forms not in this package

The C ratio and integer forms below have no Java wrapper.

| C function | Reason |
| --- | --- |
| `rm_qmc_centered_discrepancy_squared_i64` | the forms of this language come with its own task |
| `rm_qmc_centered_discrepancy_squared_ratio` | the forms of this language come with its own task |
| `rm_qmc_l2_star_discrepancy_squared_i64` | the forms of this language come with its own task |
| `rm_qmc_l2_star_discrepancy_squared_ratio` | the forms of this language come with its own task |
| `rm_qmc_lattice_criterion_i64` | the forms of this language come with its own task |
| `rm_qmc_lattice_criterion_ratio` | the forms of this language come with its own task |
| `rm_qmc_mixture_discrepancy_squared_i64` | the forms of this language come with its own task |
| `rm_qmc_mixture_discrepancy_squared_ratio` | the forms of this language come with its own task |
| `rm_qmc_symmetric_discrepancy_squared_i64` | the forms of this language come with its own task |
| `rm_qmc_symmetric_discrepancy_squared_ratio` | the forms of this language come with its own task |
| `rm_qmc_unanchored_discrepancy_squared_i64` | the forms of this language come with its own task |
| `rm_qmc_unanchored_discrepancy_squared_ratio` | the forms of this language come with its own task |
| `rm_qmc_weighted_centered_discrepancy_squared_i64` | the forms of this language come with its own task |
| `rm_qmc_weighted_centered_discrepancy_squared_ratio` | the forms of this language come with its own task |
| `rm_qmc_weighted_l2_star_discrepancy_squared_i64` | the forms of this language come with its own task |
| `rm_qmc_weighted_l2_star_discrepancy_squared_ratio` | the forms of this language come with its own task |
| `rm_qmc_wrap_around_discrepancy_squared_i64` | the forms of this language come with its own task |
| `rm_qmc_wrap_around_discrepancy_squared_ratio` | the forms of this language come with its own task |

## Types and memory

C `uint64_t` values are Java `long` values with the same bits.
Use `Long.parseUnsignedLong` and `Long.toUnsignedString` for decimal text.
For example, `-1L` denotes unsigned 18446744073709551615.
C `uint32_t` uses `int` bits; use `Integer.parseUnsignedInt` for large bases.
Counts and dimensions use nonnegative `long` values.
All array lengths are passed automatically.
Use `double[]` for f64 or the same method with `float[]` for f32.
Scalar methods with no floating input use the suffix `F32`, since Java cannot
overload a method by return type alone.
`Fraction` holds `numLo`, `numHi`, `denLo`, and `denHi`, the unsigned halves of two 128-bit integers.
`SobolTable` copies its 4097-word storage both on construction and access.
Every call uses a confined arena and frees its native arrays before returning.
Only the loaded library lives for the lifetime of the JVM.
Calls can run on several threads; use separate output and work arrays for each call.
A Sobol table can be shared across threads.

## Functions

For every `work` argument, pass a writable scratch array. `starDiscrepancy1d` needs at least `points.length` elements; `starDiscrepancy2d` uses the work-array size stated in its section below. `cbcGenerator` needs at least `nPoints`.

All methods are static members of `Qmc`. The signatures below show return types and argument types.
All functions in the C header have Java methods. There are no omitted exports.
The header has no C callbacks, so this API needs no callback interface.
The following calls show the Java types; allocate output and work arrays before calling.

### radicalInverse

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Call:**

```java
double radicalInverse(long n, int base)
float radicalInverseF32(long n, int base)
```

**Inputs:**

- `n`: index, a whole number from 0 to 18446744073709551615 (2 to the power 64, minus 1).
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A float (`float` or `double`) from 0 up to, but not including, 1. Index 0 gives 0.

**It fails when:** `base` is below 2.

**Method:** It builds the exact fraction from the digits of the index and then cuts it to the float type.

### radicalInverseExact

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Call:**

```java
Fraction radicalInverseExact(long n, int base)
```

**Inputs:**

- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: the base of the digits, a whole number from 2 to 4294967295.

**Result:** A pair of whole numbers: numerator and denominator. The fraction is from 0 up to, but not including, 1. Index 0 gives `(0, 1)`. The pair is not always in lowest terms.

**It fails when:** `base` is below 2.

**Method:** It reads the digits of the index and sums each digit over a power of the base, with whole numbers only.

### vanDerCorput

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Call:**

```java
double vanDerCorput(long n)
float vanDerCorputF32(long n)
```

**Inputs:**

- `n`: index, a whole number from 0 to 18446744073709551615.

**Result:** A float (`float` or `double`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index across the point and cuts the result to the float type.

### unitFromU64

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Call:**

```java
double unitFromU64(long x)
float unitFromU64F32(long x)
```

**Inputs:**

- `x`: a fixed-point number, a whole number from 0 to 18446744073709551615. It stands for `x` divided by 2 to the power 64.

**Result:** A float (`float` or `double`) from 0 up to, but not including, 1. For example, 2 to the power 63 gives 0.5.

**It fails when:** It never fails.

**Method:** It divides by 2 to the power 64 as an exact fraction and cuts the result, so it never reaches 1.

### nthPrime

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Call:**

```java
int nthPrime(long j)
```

**Inputs:**

- `j`: place in the list, counted from 0, a whole number from 0 to 999.

**Result:** A prime number. Place 0 gives 2 and place 999 gives 7919.

**It fails when:** `j` is 1000 or more.

**Method:** It reads the number from a fixed table of the first 1000 primes.

### haltonPoint

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Call:**

```java
void haltonPoint(long n, double[] out)
void haltonPoint(long n, float[] out)
```

**Inputs:**

- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The list holds one number for each dimension, each from 0 up to, but not including, 1. Number `j` uses the prime at place `j` as its base. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It takes the radical inverse of the index in the prime base of each place.

### haltonPoints

**In plain words:** Fills many Halton points at one time. Use it when you need a block of points in a row.

**Call:**

```java
void haltonPoints(long start, long dim, double[] out)
void haltonPoints(long start, long dim, float[] out)
```

**Inputs:**

- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `dim`: the count of numbers in one point, from 1 to 1000.
- `out`: the list that receives the points, one point after another. Its length must be a multiple of `dim`. It can be empty.

**Result:** The list holds the points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `dim` is 0 or above 1000, or the length of `out` is not a multiple of `dim`, or the last index passes 18446744073709551615. The list stays as it was.

**Method:** It calls the single-point rule for each row.

### hammersleyPoint

**In plain words:** Fills one point of a Hammersley set, when you know the total count of points in advance. Use it when the count of points is fixed.

**Call:**

```java
void hammersleyPoint(long i, long nPoints, double[] out)
void hammersleyPoint(long i, long nPoints, float[] out)
```

**Inputs:**

- `i`: index of the point, a whole number below `nPoints`.
- `nPoints`: the total count of points in the set, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The first number is `i` divided by `nPoints`. The other numbers are radical inverses in the bases 2, 3, 5 and on. Each is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `nPoints` is 0, or `i` is not below `nPoints`. The list stays as it was.

**Method:** It sets the first number to the fraction `i / n_points` and takes radical inverses for the rest.

### leapedHaltonPoint

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Call:**

```java
void leapedHaltonPoint(long n, long leap, double[] out)
void leapedHaltonPoint(long n, long leap, float[] out)
```

**Inputs:**

- `n`: index of the point, a whole number. The product of `n` and `leap` must not pass 18446744073709551615.
- `leap`: the step, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** The Halton point at index `n` times `leap`. Each number is from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000, or `leap` is 0, or `n` times `leap` is too large. The list stays as it was.

**Method:** It multiplies the index by the step and takes the Halton point at that index.

### sobolPointU64

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Call:**

```java
void sobolPointU64(long n, long[] out)
```

**Inputs:**

- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One whole number for each dimension. Each stands for `x` divided by 2 to the power 64. Point 0 is all zeros.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It combines the direction numbers of the set bits of the index, in natural order, with the exclusive-or operation.

### sobolPoint

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Call:**

```java
void sobolPoint(long n, double[] out)
void sobolPoint(long n, float[] out)
```

**Inputs:**

- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`float` or `double`) for each dimension, each from 0 up to, but not including, 1. The direction numbers belong to this library, so the points differ from other libraries. They are not tuned for high dimensions.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It makes the fixed-point point and cuts it to the float type.

### SobolTable::new

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Call:**

```java
SobolTable sobolTableInit(long dim)
```

**Inputs:**
- `dim`: the count of active dimensions, a whole number from 1 to 1000. It must not be above the capacity `D` that you pick when you write the code.

**Result:** A table that holds the direction numbers for `dim` dimensions. You own the table. It needs no extra memory from the system.

**It fails when:** `dim` is 0, or above 1000, or above the capacity `D`.

**Method:** It computes the direction numbers once and stores them in an array.

### sobolPointU64With

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Call:**

```java
void sobolPointU64With(SobolTable table, long n, long[] out)
```

**Inputs:**

- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table. A shorter list gets the first numbers of the point.

**Result:** One whole number for each place of `out`. Each stands for `x` divided by 2 to the power 64.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** It combines the stored direction numbers with the exclusive-or operation.

### sobolPointWith

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Call:**

```java
void sobolPointWith(SobolTable table, long n, double[] out)
void sobolPointWith(SobolTable table, long n, float[] out)
```

**Inputs:**

- `table`: a table from `SobolTable::new`.
- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is from 1 to the active dimension of the table.

**Result:** One float (`float` or `double`) for each place of `out`, each from 0 up to, but not including, 1.

**It fails when:** `out` is empty or longer than the active dimension of the table. The list stays as it was.

**Method:** It builds the fixed-point point from the stored numbers and cuts it to the float type.

### sobolPointsWith

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Call:**

```java
void sobolPointsWith(SobolTable table, long start, long count, double[] out)
void sobolPointsWith(SobolTable table, long start, long count, float[] out)
```

**Inputs:**

- `table`: a table from `SobolTable::new`.
- `start`: index of the first point, a whole number. The index of the last point must not pass 18446744073709551615.
- `count`: how many points to make, a whole number.
- `out`: the list that receives the points, one point after another. Its length must be `count` times the active dimension of the table.

**Result:** The points of index `start`, `start + 1` and on. Each number is from 0 up to, but not including, 1.

**It fails when:** `count` times the dimension is too large, or the length of `out` is wrong, or the last index passes 18446744073709551615. The list stays as it was.

**Method:** It makes each point from the stored numbers and cuts it to the float type.

### latticePoint

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Call:**

```java
void latticePoint(long n, long nPoints, long[] generator, double[] out)
void latticePoint(long n, long nPoints, long[] generator, float[] out)
```

**Inputs:**

- `n`: index of the point, any whole number from 0 to 18446744073709551615. The points repeat after `nPoints` points.
- `nPoints`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1.

**It fails when:** `nPoints` is 0, or `out` is empty, or `generator` and `out` differ in length. The list stays as it was.

**Method:** Each number is the index times the generator number, reduced to the remainder of a division by `nPoints`, divided by `nPoints`.

### korobovGenerator

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Call:**

```java
void korobovGenerator(long a, long nPoints, long[] out)
```

**Inputs:**

- `a`: the base number, a whole number from 0 to 18446744073709551615.
- `nPoints`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `out`: the list that receives the vector. Its length is the dimension.

**Result:** The list holds 1, `a`, `a` squared and on, each as the remainder of a division by `nPoints`. Each number is from 0 up to, but not including, `nPoints`.

**It fails when:** `nPoints` is 0. The list stays as it was.

**Method:** It multiplies by `a` at each step and keeps the remainder of the division by `nPoints`.

### shiftedLatticePoint

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Call:**

```java
void shiftedLatticePoint(long n, long nPoints, long[] generator, double[] shift, double[] out)
void shiftedLatticePoint(long n, long nPoints, long[] generator, float[] shift, float[] out)
```

**Inputs:**

- `n`: index of the point, any whole number from 0 to 18446744073709551615.
- `nPoints`: the count of points in the rule, a whole number from 1 to 18446744073709551615.
- `generator`: the generating vector, a list of whole numbers. Its length must equal the length of `out`.
- `shift`: the shifts, a list of floats. Each is from 0 up to, but not including, 1. Its length must equal the length of `out`.
- `out`: the list that receives the point. It must not be empty.

**Result:** One number for each dimension, each from 0 up to, but not including, 1. A shift of 0 gives the plain lattice point.

**It fails when:** `nPoints` is 0, or `out` is empty, or a shift is not a finite number from 0 up to, but not including, 1, or `generator` or `shift` differs in length from `out`. The list stays as it was.

**Method:** It takes the lattice point, adds the shift and drops the whole part.

### mix64

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Call:**

```java
long mix64(long x)
```

**Inputs:**

- `x`: any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. The same input always gives the same result.

**It fails when:** It never fails.

**Method:** It mixes the bits with fixed shifts, exclusive-or steps and multiplications. It is not safe for secrets.

### dimensionSeed

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Call:**

```java
long dimensionSeed(long seed, long j)
```

**Inputs:**

- `seed`: the main key, any whole number from 0 to 18446744073709551615.
- `j`: the place of the dimension, counted from 0. Any whole number that fits the type `usize`.

**Result:** A whole number from 0 to 18446744073709551615.

**It fails when:** It never fails.

**Method:** It mixes the main key with the mixed place number.

### scrambledRadicalInverse

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Call:**

```java
double scrambledRadicalInverse(long n, int base, long seed)
float scrambledRadicalInverseF32(long n, int base, long seed)
```

**Inputs:**

- `n`: index, a whole number from 0 to 18446744073709551615.
- `base`: a prime number from 2 to 7919. It must be one of the first 1000 primes.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`float` or `double`) from 0 up to, but not including, 1. Index 0 does not always give 0.

**It fails when:** `base` is not one of the first 1000 primes.

**Method:** It changes each digit with a rule that the seed sets and then builds the radical inverse.

### scrambledHaltonPoint

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Call:**

```java
void scrambledHaltonPoint(long n, long seed, double[] out)
void scrambledHaltonPoint(long n, long seed, float[] out)
```

**Inputs:**

- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`float` or `double`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It scrambles each number with its own key from `dimensionSeed`.

### owenScrambleU64

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Call:**

```java
long owenScrambleU64(long x, long seed)
```

**Inputs:**

- `x`: a fixed-point number, any whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A whole number from 0 to 18446744073709551615. Two different inputs give two different results for the same seed.

**It fails when:** It never fails.

**Method:** It flips each bit by a rule that depends on the key and on the bits above it. It is not safe for secrets.

### owenVanDerCorput

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Call:**

```java
double owenVanDerCorput(long n, long seed)
float owenVanDerCorputF32(long n, long seed)
```

**Inputs:**

- `n`: index, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615.

**Result:** A float (`float` or `double`) from 0 up to, but not including, 1.

**It fails when:** It never fails.

**Method:** It mirrors the bits of the index, scrambles them with `owenScrambleU64` and cuts the result.

### owenSobolPoint

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Call:**

```java
void owenSobolPoint(long n, long seed, double[] out)
void owenSobolPoint(long n, long seed, float[] out)
```

**Inputs:**

- `n`: index of the point, a whole number from 0 to 18446744073709551615.
- `seed`: the key, any whole number from 0 to 18446744073709551615. Keep it the same for all points of one set.
- `out`: the list that receives the point. Its length is the dimension, from 1 to 1000.

**Result:** One float (`float` or `double`) for each dimension, each from 0 up to, but not including, 1.

**It fails when:** The length of `out` is 0 or above 1000. The list stays as it was.

**Method:** It makes the fixed-point Sobol point and scrambles each number with its own key from `dimensionSeed`.

### l2StarDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Call:**

```java
double l2StarDiscrepancySquared(double[] points, long dim)
float l2StarDiscrepancySquared(float[] points, long dim)
```

**Inputs:**

- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### centeredDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Call:**

```java
double centeredDiscrepancySquared(double[] points, long dim)
float centeredDiscrepancySquared(float[] points, long dim)
```

**Inputs:**

- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### wrapAroundDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Call:**

```java
double wrapAroundDiscrepancySquared(double[] points, long dim)
float wrapAroundDiscrepancySquared(float[] points, long dim)
```

**Inputs:**

- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums a closed-form term over all pairs of points, with distances that wrap around.

### mixtureDiscrepancySquared

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Call:**

```java
double mixtureDiscrepancySquared(double[] points, long dim)
float mixtureDiscrepancySquared(float[] points, long dim)
```

**Inputs:**

- `points`: a list of floats, one point after another. Each number is from 0 to 1. The length must be a positive multiple of `dim`.
- `dim`: the count of numbers in one point, a whole number of 1 or more.

**Result:** A float that is 0 or more. It is the square of the discrepancy.

**It fails when:** `dim` is 0, or the length of `points` is not a positive multiple of `dim`, or a number is not a number or is outside 0 to 1.

**Method:** It sums closed-form terms over all points and all pairs of points.

### permutedRadicalInverse

**Call:**

```java
double permutedRadicalInverse(long n, int base, long seed)
float permutedRadicalInverseF32(long n, int base, long seed)
```

**In plain words:** Gives the mirrored-digit number of an index in a prime base, with the digits shuffled by a seed. Use it to break the patterns of a plain radical inverse.

**Inputs:**

- `n` (`long`, index): Position of the point in the sequence. The first point has index 0. Limits: 0 to 2^64 − 1.
- `base` (`int`, digit base): The base in which the digits of the index are written. Limits: One of the first 54 primes (2 to 251).
- `seed` (`long`, none): Key of the scramble. The same seed gives the same result. Limits: 0 to 2^64 − 1.

**Result:** A `double` (or `float`) from 0 up to, but not including, 1.

**Errors:** `QmcException` (`INVALID_INPUT`): `base` is not one of the first 54 primes. Use a prime from 2 to 251.

**Method:** It applies a Fisher–Yates permutation to every digit of the index, also to the zero digits above the last digit.

### permutedHaltonPoint

**Call:**

```java
void permutedHaltonPoint(long n, long seed, double[] out)
void permutedHaltonPoint(long n, long seed, float[] out)
```

**In plain words:** Gives one Halton point with the digits shuffled by a seed. Use it when plain Halton points show patterns.

**Inputs:**

- `n` (`long`, index): Position of the point in the sequence. The first point has index 0. Limits: 0 to 2^64 − 1.
- `seed` (`long`, none): Key of the scramble. The same seed gives the same result. Limits: 0 to 2^64 − 1.
- `out` (`double[]` or `float[]`, count of numbers): Caller-owned output array. Its length sets the count of numbers. Limits: 1 to 1000.

**Result:** Fills `out`, each from 0 up to, but not including, 1.

**Errors:** `QmcException` (`INVALID_INPUT`): `out` is below 1 or above 1000. Use `out` from 1 to 1000.

**Method:** It applies a Fisher–Yates permutation to every digit, with its own permutation for each prime base.

### interlacedSobolPoint

**Call:**

```java
void interlacedSobolPoint(long n, int alpha, double[] out)
void interlacedSobolPoint(long n, int alpha, float[] out)
```

**In plain words:** Gives one Sobol point with interlaced digits. Use it for smooth functions. The interlacing factor `alpha` sets the order.

**Inputs:**

- `n` (`long`, index): Position of the point in the sequence. The first point has index 0. Limits: 0 to 2^64 − 1.
- `alpha` (`int`, none): Interlacing factor. Limits: 1 to 4.
- `out` (`double[]` or `float[]`, count of numbers): Caller-owned output array. Its length sets the count of numbers. Limits: 1 to 1000.

**Result:** Fills `out`, each from 0 up to, but not including, 1.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `alpha` is below 1 or above 4. Use `alpha` from 1 to 4.
- `QmcException` (`INVALID_INPUT`): `out` is below 1 or above 1000. Use `out` from 1 to 1000.

**Method:** It interlaces the digits of `alpha` Sobol coordinates into one coordinate (a higher-order digital net).

### interlacedSobolPointU64

**Call:**

```java
void interlacedSobolPointU64(long n, int alpha, long[] out)
```

**In plain words:** Gives the same point as `interlaced_sobol_point`, as fixed-point whole numbers. Use it when you need all the bits.

**Inputs:**

- `n` (`long`, index): Position of the point in the sequence. The first point has index 0. Limits: 0 to 2^64 − 1.
- `alpha` (`int`, none): Interlacing factor. Limits: 1 to 4.
- `out` (`long[]`, count of numbers): Caller-owned output array. Its length sets the count of numbers. Limits: 1 to 1000.

**Result:** Fills `out` with fixed-point whole numbers. The whole number `x` stands for `x` divided by 2^64.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `alpha` is below 1 or above 4. Use `alpha` from 1 to 4.
- `QmcException` (`INVALID_INPUT`): `out` is below 1 or above 1000. Use `out` from 1 to 1000.

**Method:** It makes the same point as `interlacedSobolPoint` and gives the 64-bit fixed-point whole numbers.

### digitalShiftSobolPoint

**Call:**

```java
void digitalShiftSobolPoint(long n, long seed, double[] out)
void digitalShiftSobolPoint(long n, long seed, float[] out)
```

**In plain words:** Gives one Sobol point that you moved by a random digital shift from a seed. Use it to get many different but equally good Sobol sets.

**Inputs:**

- `n` (`long`, index): Position of the point in the sequence. The first point has index 0. Limits: 0 to 2^64 − 1.
- `seed` (`long`, none): Key of the scramble. The same seed gives the same result. Limits: 0 to 2^64 − 1.
- `out` (`double[]` or `float[]`, count of numbers): Caller-owned output array. Its length sets the count of numbers. Limits: 1 to 1000.

**Result:** Fills `out`, each from 0 up to, but not including, 1.

**Errors:** `QmcException` (`INVALID_INPUT`): `out` is below 1 or above 1000. Use `out` from 1 to 1000.

**Method:** It adds a random digital shift, made from the seed, to the bits of each Sobol coordinate.

### lmsSobolPoint

**Call:**

```java
void lmsSobolPoint(long n, long seed, double[] out)
void lmsSobolPoint(long n, long seed, float[] out)
```

**In plain words:** Gives one Sobol point with a linear matrix scramble and a digital shift, from a seed. Use it to get many different Sobol sets for error estimates.

**Inputs:**

- `n` (`long`, index): Position of the point in the sequence. The first point has index 0. Limits: 0 to 2^64 − 1.
- `seed` (`long`, none): Key of the scramble. The same seed gives the same result. Limits: 0 to 2^64 − 1.
- `out` (`double[]` or `float[]`, count of numbers): Caller-owned output array. Its length sets the count of numbers. Limits: 1 to 1000.

**Result:** Fills `out`, each from 0 up to, but not including, 1.

**Errors:** `QmcException` (`INVALID_INPUT`): `out` is below 1 or above 1000. Use `out` from 1 to 1000.

**Method:** It scrambles the Sobol bits with a random linear matrix and then adds a digital shift. Both come from the seed.

### lmsSobolPointU64

**Call:**

```java
void lmsSobolPointU64(long n, long seed, long[] out)
```

**In plain words:** Gives the same point as `lms_sobol_point`, as fixed-point whole numbers. Use it when you need all the bits.

**Inputs:**

- `n` (`long`, index): Position of the point in the sequence. The first point has index 0. Limits: 0 to 2^64 − 1.
- `seed` (`long`, none): Key of the scramble. The same seed gives the same result. Limits: 0 to 2^64 − 1.
- `out` (`long[]`, count of numbers): Caller-owned output array. Its length sets the count of numbers. Limits: 1 to 1000.

**Result:** Fills `out` with fixed-point whole numbers. The whole number `x` stands for `x` divided by 2^64.

**Errors:** `QmcException` (`INVALID_INPUT`): `out` is below 1 or above 1000. Use `out` from 1 to 1000.

**Method:** It makes the same point as `lmsSobolPoint` and gives the 64-bit fixed-point whole numbers.

### embeddedLatticePoint

**Call:**

```java
void embeddedLatticePoint(long i, int mMax, long[] generator, double[] out)
void embeddedLatticePoint(long i, int mMax, long[] generator, float[] out)
```

**In plain words:** Gives one point of a lattice rule that you can extend: the count of points doubles each time. Use it when you do not know the final count of points.

**Inputs:**

- `i` (`long`, index): Index of the point. Limits: 0 to 2^64 − 1.
- `mMax` (`int`, power of 2): The point set has 2^m_max points. Limits: 1 to 63.
- `generator` (`long[]`, none): The generating vector: one whole number for each dimension. Limits: Its length is the same as `out`.
- `out` (`double[]` or `float[]`, count of numbers): Caller-owned output array. Its length sets the count of numbers. Limits: At least 1.

**Result:** Fills `out`, each from 0 up to, but not including, 1.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `mMax` is below 1 or above 63. Use `mMax` from 1 to 63.
- `QmcException` (`LENGTH_MISMATCH`): `generator` and `out` have different lengths. Give one generator value for each dimension.

**Method:** It makes a rank-1 lattice point in base 2 that stays valid when the count of points doubles.

### embeddedLatticePointU64

**Call:**

```java
void embeddedLatticePointU64(long i, int mMax, long[] generator, long[] out)
```

**In plain words:** Gives the same point as `embedded_lattice_point`, as whole numbers. Use it when you need the exact numerators.

**Inputs:**

- `i` (`long`, index): Index of the point. Limits: 0 to 2^64 − 1.
- `mMax` (`int`, power of 2): The point set has 2^m_max points. Limits: 1 to 63.
- `generator` (`long[]`, none): The generating vector: one whole number for each dimension. Limits: Its length is the same as `out`.
- `out` (`long[]`, count of numbers): Caller-owned output array. Its length sets the count of numbers. Limits: At least 1.

**Result:** Fills `out` with fixed-point whole numbers. The whole number `x` stands for `x` divided by 2^64.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `mMax` is below 1 or above 63. Use `mMax` from 1 to 63.
- `QmcException` (`LENGTH_MISMATCH`): `generator` and `out` have different lengths. Give one generator value for each dimension.

**Method:** It makes the same base-2 lattice point and gives the exact numerators. They have the denominator 2^m_max.

### cbcGenerator

**Call:**

```java
double cbcGenerator(long nPoints, double[] weights, long[] out, double[] work)
float cbcGenerator(long nPoints, float[] weights, long[] out, float[] work)
```

**In plain words:**Builds a generating vector for a lattice rule, one number at a time, and gives its criterion. Use it when you need a good lattice rule for a fixed count of points.

**Inputs:**

- `nPoints` (`long`, count of points): The count of points in the lattice rule. Limits: 2 to 2^20.
- `weights` (`double[]` or `float[]`, none): One weight for each coordinate. Limits: One value for each dimension. Each value is finite and 0 or more.
- `out` (`long[]`, count of numbers): Caller-owned output array. Its length sets the count of numbers. Limits: At least 1.
- `work` (`double[]` or `float[]`, count of numbers): Caller-owned work array. Its length sets the count of numbers. Limits: At least `nPoints`.

**Result:** Fills `out` with the generating vector and returns its criterion as a `double` (or `float`).

**Errors:**

- `QmcException` (`INVALID_INPUT`): `nPoints` is below 2 or above 2^20. Use `nPoints` from 2 to 2^20.
- `QmcException` (`LENGTH_MISMATCH`): `weights` has not `out` values, or `work` is too small. Give one weight for each dimension and a larger `work`.
- `QmcException` (`INVALID_INPUT`): A weight is negative or not finite. Use finite weights of 0 or more.

**Method:** It builds the vector component by component and keeps the number that gives the smallest criterion.

### latticeCriterion

**Call:**

```java
double latticeCriterion(long nPoints, long[] generator, double[] weights)
float latticeCriterion(long nPoints, long[] generator, float[] weights)
```

**In plain words:** Gives the weighted squared L2 criterion of a lattice rule that you supply. A smaller number means a better rule.

**Inputs:**

- `nPoints` (`long`, count of points): The count of points in the lattice rule. Limits: 2 to 2^20.
- `generator` (`long[]`, none): The generating vector: one whole number for each dimension. Limits: Its length is the same as `weights`.
- `weights` (`double[]` or `float[]`, none): One weight for each coordinate. Limits: One value for each dimension. Each value is finite and 0 or more.

**Result:** A `double` (or `float`): the criterion. It is 0 or more. A smaller number means a better rule.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `nPoints` is below 2 or above 2^20. Use `nPoints` from 2 to 2^20.
- `QmcException` (`LENGTH_MISMATCH`): `generator` and `weights` have different lengths. Give one value of each for each dimension.
- `QmcException` (`INVALID_INPUT`): A weight is negative or not finite. Use finite weights of 0 or more.

**Method:** It sums a weighted squared L2 criterion over the points of the lattice rule.

### symmetricDiscrepancySquared

**Call:**

```java
double symmetricDiscrepancySquared(double[] points, long dim)
float symmetricDiscrepancySquared(float[] points, long dim)
```

**In plain words:** Gives the squared symmetric L2 discrepancy of a point set. Use it to compare how even two point sets are.

**Inputs:**

- `points` (`double[]` or `float[]`, unit interval): Flat list of coordinates. The coordinates of one point are next to each other. Limits: Not empty. The length is a multiple of `dim`. Each value is from 0 to 1.
- `dim` (`long`, count of numbers): Dimension: how many numbers each point has. Limits: 1 or more.

**Result:** A `double` (or `float`): the squared discrepancy. It is 0 or more. A smaller number means a more even set.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `dim` is below 1. Use `dim` of 1 or more.
- `QmcException` (`INVALID_INPUT`): `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. Pass a flat list with `dim` numbers for each point, each from 0 to 1.

**Method:** It sums the closed-form symmetric L2 terms over all pairs of points.

### unanchoredDiscrepancySquared

**Call:**

```java
double unanchoredDiscrepancySquared(double[] points, long dim)
float unanchoredDiscrepancySquared(float[] points, long dim)
```

**In plain words:** Gives the squared unanchored L2 discrepancy of a point set. Use it to compare how even two point sets are, with no fixed corner as the start of the boxes.

**Inputs:**

- `points` (`double[]` or `float[]`, unit interval): Flat list of coordinates. The coordinates of one point are next to each other. Limits: Not empty. The length is a multiple of `dim`. Each value is from 0 to 1.
- `dim` (`long`, count of numbers): Dimension: how many numbers each point has. Limits: 1 or more.

**Result:** A `double` (or `float`): the squared discrepancy. It is 0 or more. A smaller number means a more even set.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `dim` is below 1. Use `dim` of 1 or more.
- `QmcException` (`INVALID_INPUT`): `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. Pass a flat list with `dim` numbers for each point, each from 0 to 1.

**Method:** It sums the closed-form unanchored L2 terms over all pairs of points.

### weightedL2StarDiscrepancySquared

**Call:**

```java
double weightedL2StarDiscrepancySquared(double[] points, long dim, double[] weights)
float weightedL2StarDiscrepancySquared(float[] points, long dim, float[] weights)
```

**In plain words:** Gives the squared L2-star discrepancy of a point set when each coordinate has its own weight. Use it when some coordinates matter more than others.

**Inputs:**

- `points` (`double[]` or `float[]`, unit interval): Flat list of coordinates. The coordinates of one point are next to each other. Limits: Not empty. The length is a multiple of `dim`. Each value is from 0 to 1.
- `dim` (`long`, count of numbers): Dimension: how many numbers each point has. Limits: 1 or more.
- `weights` (`double[]` or `float[]`, none): One weight for each coordinate. Limits: One value for each dimension. Each value is finite and 0 or more.

**Result:** A `double` (or `float`): the squared discrepancy. It is 0 or more. A smaller number means a more even set.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `dim` is below 1. Use `dim` of 1 or more.
- `QmcException` (`INVALID_INPUT`): `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. Pass a flat list with `dim` numbers for each point, each from 0 to 1.
- `QmcException` (`LENGTH_MISMATCH`): `weights` has not `dim` values. Give one weight for each dimension.
- `QmcException` (`INVALID_INPUT`): A weight is negative or not finite. Use finite weights of 0 or more.

**Method:** It sums the product-weighted L2-star terms over all pairs of points.

### weightedCenteredDiscrepancySquared

**Call:**

```java
double weightedCenteredDiscrepancySquared(double[] points, long dim, double[] weights)
float weightedCenteredDiscrepancySquared(float[] points, long dim, float[] weights)
```

**In plain words:** Gives the squared centered discrepancy of a point set when each coordinate has its own weight. Use it when some coordinates matter more than others.

**Inputs:**

- `points` (`double[]` or `float[]`, unit interval): Flat list of coordinates. The coordinates of one point are next to each other. Limits: Not empty. The length is a multiple of `dim`. Each value is from 0 to 1.
- `dim` (`long`, count of numbers): Dimension: how many numbers each point has. Limits: 1 or more.
- `weights` (`double[]` or `float[]`, none): One weight for each coordinate. Limits: One value for each dimension. Each value is finite and 0 or more.

**Result:** A `double` (or `float`): the squared discrepancy. It is 0 or more. A smaller number means a more even set.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `dim` is below 1. Use `dim` of 1 or more.
- `QmcException` (`INVALID_INPUT`): `points` is empty, its length is not a multiple of `dim`, or a coordinate is outside [0, 1] or is NaN. Pass a flat list with `dim` numbers for each point, each from 0 to 1.
- `QmcException` (`LENGTH_MISMATCH`): `weights` has not `dim` values. Give one weight for each dimension.
- `QmcException` (`INVALID_INPUT`): A weight is negative or not finite. Use finite weights of 0 or more.

**Method:** It sums the product-weighted centered terms over all pairs of points.

### starDiscrepancy1d

**Call:**

```java
double starDiscrepancy1d(double[] points, double[] work)
float starDiscrepancy1d(float[] points, float[] work)
```

**In plain words:** Gives the star discrepancy of points on a line. The result is exact. Use it when the points have one coordinate.

**Inputs:**

- `points` (`double[]` or `float[]`, unit interval): Flat list of coordinates. The coordinates of one point are next to each other. Limits: Not empty. Each value is from 0 to 1.
- `work` (`double[]` or `float[]`, count of numbers): Caller-owned work array. Its length sets the count of numbers. Limits: At least the length of `points`.

**Result:** A `double` (or `float`): the star discrepancy, from 0 to 1.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `points` is empty or a coordinate is outside [0, 1] or is NaN. Pass a list of numbers from 0 to 1.
- `QmcException` (`LENGTH_MISMATCH`): `work` is smaller than `points`. Use `work` of at least `points.length`.

**Method:** It finds the exact maximum over the grid of the point coordinates (supremum norm).

### starDiscrepancy2d

**Call:**

```java
double starDiscrepancy2d(double[] points, double[] work)
float starDiscrepancy2d(float[] points, float[] work)
```

**In plain words:** Gives the star discrepancy of points on a plane. The result is exact. Use it when each point has two coordinates.

**Inputs:**

- `points` (`double[]` or `float[]`, unit interval): Flat list of coordinates. The coordinates of one point are next to each other. Limits: Not empty. Each value is from 0 to 1.
- `work` (`double[]` or `float[]`, count of numbers): Caller-owned work array. Its length sets the count of numbers. Limits: At least the length of `points`.

**Result:** A `double` (or `float`): the star discrepancy, from 0 to 1.

**Errors:**

- `QmcException` (`INVALID_INPUT`): `points` is empty, its length is odd, or a coordinate is outside [0, 1] or is NaN. Pass x and y of each point next to each other, each from 0 to 1.
- `QmcException` (`LENGTH_MISMATCH`): `work` is smaller than `points`. Use `work` of at least `points.length`.

**Method:** It finds the exact maximum over the grid of the point coordinates (supremum norm).

Not in this language: `batch_kernel`, `l2_star_discrepancy_squared_batch`, `centered_discrepancy_squared_batch`, `wrap_around_discrepancy_squared_batch`, `mixture_discrepancy_squared_batch`. These Rust batch helpers have no export in the C header. Use the single-set methods in a Java loop.

### errorKind

`Qmc.errorKind(int code)` returns a `QmcException.Kind` for a C diagnostic code.
It is a decoder for existing diagnostics; ordinary calls throw exceptions.

### errorKindName

`Qmc.errorKindName(int code)` returns the stable C name, such as `invalid_input`.

### version

`Qmc.version()` takes no inputs and returns the native library version string.

## Release notes

Version 0.1.2 provides the Java 22 FFM API for all C exports, f32 and f64 arrays,
exact fractions, Sobol tables, and structured exceptions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
