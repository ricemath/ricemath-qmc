# Ada package ricemath_qmc

**Languages:** [Rust](https://github.com/ricemath/ricemath-qmc/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qmc/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qmc/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qmc/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qmc/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qmc/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qmc/blob/main/docs/pages/under-construction.md#vb)

## What the library does

The library makes quasi-Monte Carlo point sets. These points fill the unit cube more evenly than random points.
You get Halton, Sobol and lattice points, Owen scrambling and permuted Halton points.
You also get functions that measure how even a point set is (the discrepancy).
The Ada package gives the same numbers as the Rust library. An error is a value, not an exception.

## Install

With Alire:

```sh
alr with ricemath_qmc
```

From a clone of the repository:

```sh
cd ada
gprbuild -P ricemath_qmc.gpr
```

Then add `with "ricemath_qmc";` to your project file. Use Ada 2022 and GNAT.

## How to call a function

Each package is a generic with one float type `Real`. Make one instance for `Float` or `Long_Float`:

```ada
package Halton is new Ricemath_Qmc.Generic_Halton (Long_Float);
```

All quantities are dimensionless. Coordinates are in [0, 1). A function returns a record with the field `OK`.
If `OK` is false, the field `Err` holds the error. Use `Ricemath_Qmc.Message (Err)` for its text.
The largest dimension is `Ricemath_Qmc.Max_Dimension` (1000).

## Example

The program below is `ada/examples/doc_example.adb`. A test keeps this text equal to the file.

<!-- example-spec -->
```ada
package Doc_Example is
   --  The program of docs/ada.md. Run returns the text that the program prints.

   function Run return String;
end Doc_Example;
```

<!-- example-code -->
```ada
with Ada.Characters.Latin_1;
with Interfaces;
with Ricemath_Qmc;
with Ricemath_Qmc.Generic_Halton;
with Ricemath_Qmc.Generic_Lattice;

package body Doc_Example is
   package Halton is new Ricemath_Qmc.Generic_Halton (Long_Float);
   package Lattice is new Ricemath_Qmc.Generic_Lattice (Long_Float);

   function Run return String is
      NL : constant String := (1 => Ada.Characters.Latin_1.LF);
      Text : String (1 .. 4096);
      Last : Natural := 0;

      procedure Put_Line (S : String) is
      begin
         Text (Last + 1 .. Last + S'Length + 1) := S & NL;
         Last := Last + S'Length + 1;
      end Put_Line;

      H : constant Halton.Point := Halton.Halton_Point (5, 2);
      G : constant Lattice.U64_Array := [1, 5];
      L : constant Lattice.Point := Lattice.Lattice_Point (3, 8, G, 2);
      Bad : constant Halton.Point := Halton.Halton_Point (5, 0);
   begin
      if H.OK then
         Put_Line ("halton 5: " & Long_Float'Image (H.Values (1)) & " " & Long_Float'Image (H.Values (2)));
      end if;
      if L.OK then
         Put_Line ("lattice 3 of 8: " & Long_Float'Image (L.Values (1)) & " " & Long_Float'Image (L.Values (2)));
      end if;
      if not Bad.OK then
         Put_Line ("error: " & Ricemath_Qmc.Message (Bad.Err));
      end if;
      return Text (1 .. Last);
   end Run;
end Doc_Example;
```

It prints:

<!-- example-output -->
```text
halton 5:  6.25000000000000E-01  7.77777777777778E-01
lattice 3 of 8:  3.75000000000000E-01  8.75000000000000E-01
error: invalid input out: the length (the dimension) must be 1 to the maximum dimension

```

The last line shows an error case: dimension 0 is not allowed.

## Functions

Not in this language: batch_kernel, centered_discrepancy_squared_batch, halton_points, hammersley_point, l2_star_discrepancy_squared_batch, mixture_discrepancy_squared_batch, wrap_around_discrepancy_squared_batch

The section title is the name of the function in the Rust library. The call shows the Ada name.
The example in each section shows the form of the call. The program above is the checked example.

### centered_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with the centered measure. Use it when the corners of the unit cube must not count more than the middle.

**Call:** in package `Ricemath_Qmc.Generic_Discrepancy` (a generic with one float type `Real`):

```ada
(Points : Real_Array; Dim : Natural) return Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Same shape with t1 = (13/12)**Dim, c1 = 2, u = |x - 1/2|, f(x) = 1 + u/2 - u*u/2, g(a, b) = 1 + |a-1/2|/2 + |b-1/2|/2 - |a-b|/2.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Discrepancy (Long_Float);
R : constant := P.Centered_Squared (Points => Points, Dim => 2);
```

### l2_star_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with the star measure. Use it to compare two sets of points. A smaller number is better.

**Call:** in package `Ricemath_Qmc.Generic_Discrepancy` (a generic with one float type `Real`):

```ada
(Points : Real_Array; Dim : Natural) return Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. (t1 - c1*s1/n) + s2/(n*n), t1 = (1/3)**Dim, c1 = 2**(1-Dim), f(x) = 1 - x*x, g(a, b) = 1 - max (a, b). Unit: none (square of a dimensionless discrepancy). Errors: as in the package comment.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Discrepancy (Long_Float);
R : constant := P.L2_Star_Squared (Points => Points, Dim => 2);
```

### mixture_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is, with a mix of the centered and the wrap-around views. Use it when you want one number that is fair to both.

**Call:** in package `Ricemath_Qmc.Generic_Discrepancy_Periodic` (a generic with one float type `Real`):

```ada
(Points : Real_Array; Dim : Natural) return Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. (t1 - 2*s1/n) + s2/(n*n), t1 = (19/12)**Dim by repeated products, s1 = sum_i prod_k (5/3 - u/4 - u*u/4), u = |x - 1/2|, s2 = sum over ordered pairs prod_k (15/8 - |a-1/2|/4 - |b-1/2|/4 - d*3/4 + d*d/2). Unit: none. Errors: as in the package comment.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Discrepancy_Periodic (Long_Float);
R : constant := P.Mixture_Squared (Points => Points, Dim => 2);
```

### wrap_around_discrepancy_squared

**In plain words:** Tells you how uneven a set of points is when the edges of the cube join, like a map that wraps around. Use it for sets that repeat, such as lattice rules.

**Call:** in package `Ricemath_Qmc.Generic_Discrepancy_Periodic` (a generic with one float type `Real`):

```ada
(Points : Real_Array; Dim : Natural) return Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. (t1 - 0) + s2/(n*n), t1 = -(4/3)**Dim by repeated products, s2 = sum over ordered pairs (i, j) of prod_k (3/2 - d*(1 - d)), d = |x_ik - x_jk|. Unit: none (a square, not a root). Errors: as in the package comment.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Discrepancy_Periodic (Long_Float);
R : constant := P.Wrap_Around_Squared (Points => Points, Dim => 2);
```

### halton_point

**In plain words:** Fills one point of a Halton sequence. Use it when you need the next point in a space with many settings.

**Call:** in package `Ricemath_Qmc.Generic_Halton` (a generic with one float type `Real`):

```ada
(N : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Coordinate j is the radical inverse of N in base Nth_Prime (j), truncated to Real. Unit: none, in [0, 1). Error: "out" when Dim is 0 or above Max_Dimension. Index 0 is the origin.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Halton (Long_Float);
R : constant := P.Halton_Point (N => 5, Dim => 2);
```

### nth_prime

**In plain words:** Tells you which prime number is at a given place in the list of primes. Use it to see which base a Halton number uses.

**Call:** in package `Ricemath_Qmc.Generic_Halton` (a generic with one float type `Real`):

```ada
(J : Natural) return Prime;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. The prime of zero-based index J (0 gives 2, 999 gives 7919): the base of Halton coordinate J. Unit: none (integer). Error: "j" when J >= Max_Dimension.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Halton (Long_Float);
R : constant := P.Nth_Prime (J => 0);
```

### dimension_seed

**In plain words:** Makes a separate key for each dimension from one main key. Use it so that each number of a point gets its own scramble.

**Call:** in package `Ricemath_Qmc.Hash` (a generic with one float type `Real`):

```ada
(Seed : U64; J : U64) return U64;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Mix64 (Seed xor Mix64 (J + 1)), the sum modulo 2**64. J is the zero-based coordinate index. Errors: none.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Hash (Long_Float);
R : constant := P.Dimension_Seed (Seed => 7, J => 0);
```

### mix64

**In plain words:** Turns a whole number into a very different whole number. Use it to make a good key from a simple key such as 1, 2 or 3.

**Call:** in package `Ricemath_Qmc.Hash` (a generic with one float type `Real`):

```ada
(X : U64) return U64;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. The output step of SplitMix64, all sums and products modulo 2**64: z = X + 16#9E3779B97F4A7C15#; z = (z xor z >> 30) * 16#BF58476D1CE4E5B9#; z = (z xor z >> 27) * 16#94D049BB133111EB#; result z xor z >> 31. A bijection of U64. Errors: none.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Hash (Long_Float);
R : constant := P.Mix64 (X => 5);
```

### korobov_generator

**In plain words:** Makes a generating vector from one whole number. Use it when you want a lattice rule and you have no vector of your own.

**Call:** in package `Ricemath_Qmc.Generic_Lattice` (a generic with one float type `Real`):

```ada
(A, N_Points : U64; Length : Natural) return Integers;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Entry j is A**j mod N_Points, entry 1 is 1 mod N_Points. Unit: none (integer residues). Length 0 is allowed. Error: "n_points" when 0.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Lattice (Long_Float);
R : constant := P.Korobov_Generator (A => 3, N_Points => 8, Length => 2);
```

### lattice_point

**In plain words:** Gives one point of a lattice rule. Use it when you have a list of whole numbers that fits your problem and a fixed count of points.

**Call:** in package `Ricemath_Qmc.Generic_Lattice` (a generic with one float type `Real`):

```ada
(N, N_Points : U64; Generator : U64_Array; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Coordinate j is ((N mod P) * (g_j mod P) mod P) / P, P = N_Points, truncated to Real (never rounded up). Unit: none, in [0, 1). Any N is allowed: the period is P. Errors: as in the package comment.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Lattice (Long_Float);
R : constant := P.Lattice_Point (N => 5, N_Points => 8, Generator => Generator, Dim => 2);
```

### shifted_lattice_point

**In plain words:** Gives one point of a lattice rule that you moved by a fixed shift. Use it when you want many different but equally good copies of a lattice rule.

**Call:** in package `Ricemath_Qmc.Generic_Lattice` (a generic with one float type `Real`):

```ada
(N, N_Points : U64;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. 

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Lattice (Long_Float);
R : constant := P.Shifted_Lattice_Point (N => 5, N_Points => 8);
```

### owen_scramble_u64

**In plain words:** Scrambles a fixed-point number with Owen scrambling. Use it when you want a scrambled base 2 number in whole-number form.

**Call:** in package `Ricemath_Qmc.Generic_Owen` (a generic with one float type `Real`):

```ada
(X, Seed : U64) return U64;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Y = X; for each bit J from the top (J = 0 .. 63): the prefix is the J leading bits of X, key = prefix or 2**J, flip = Mix64 (Seed xor Mix64 (key)) >> 63, Y = Y xor flip << (63 - J). Unit: 2**-64 (fixed point). A bijection of U64. Errors: none.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Owen (Long_Float);
R : constant := P.Owen_Scramble_U64 (X => 5, Seed => 7);
```

### owen_van_der_corput

**In plain words:** Gives the point of index `n` of the base 2 sequence, scrambled by the Owen method. Use it in one dimension when you want many even copies that differ.

**Call:** in package `Ricemath_Qmc.Generic_Owen` (a generic with one float type `Real`):

```ada
(N, Seed : U64) return Real;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Unit_From_U64 (Owen_Scramble_U64 (Reverse_Bits (N), Seed)). Unit: none, in [0, 1). Errors: none.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Owen (Long_Float);
R : constant := P.Owen_Van_Der_Corput (N => 5, Seed => 7);
```

### owen_sobol_point

**In plain words:** Fills one Sobol point with Owen scrambling. Use it when you want many different but equally good Sobol sets, for example to measure the error of an estimate.

**Call:** in package `Ricemath_Qmc.Generic_Owen_Sobol` (a generic with one float type `Real`):

```ada
(N, Seed : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Coordinate j of the Sobol point N, scrambled with Owen_Scramble_U64 and the seed Dimension_Seed (Seed, j), cut to Real. Unit: none, in [0, 1). Error: "out" when Dim is 0 or above Max_Dimension.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Owen_Sobol (Long_Float);
R : constant := P.Owen_Sobol_Point (N => 5, Seed => 7, Dim => 2);
```

### leaped_halton_point

**In plain words:** Fills one Halton point, but it skips ahead by a fixed step. Use it when you want to share one sequence between several workers.

**Call:** in package `Ricemath_Qmc.Generic_Permuted` (a generic with one float type `Real`):

```ada
(N : U64; Leap : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. The Halton point of index N * Leap, formed in 128 bits. Unit: none, in [0, 1). Errors, in this order: "out" when Dim is 0 or above Max_Dimension; "leap" when Leap is 0; "n" when a coordinate denominator would exceed Base * 2**64.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Permuted (Long_Float);
R : constant := P.Leaped_Halton_Point (N => 5, Leap => Leap, Dim => 2);
```

### scrambled_halton_point

**In plain words:** Fills one Halton point with scrambled digits. Use it when you want many different but equally good Halton sets, for example to measure the error of an estimate.

**Call:** in package `Ricemath_Qmc.Generic_Permuted` (a generic with one float type `Real`):

```ada
(N : U64; Seed : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Coordinate j is Scrambled_Radical_Inverse (N, prime j, Dimension_Seed (Seed, j)). Unit: none, in [0, 1). Error: "out" when Dim is 0 or above Max_Dimension.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Permuted (Long_Float);
R : constant := P.Scrambled_Halton_Point (N => 5, Seed => 7, Dim => 2);
```

### scrambled_radical_inverse

**In plain words:** Gives a mirrored-digit number whose digits you scrambled with a seed. Use it when you need one scrambled number in a prime base.

**Call:** in package `Ricemath_Qmc.Generic_Permuted` (a generic with one float type `Real`):

```ada
(N : U64; Base : U32; Seed : U64) return Scalar;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. J is the least integer with Base**J >= 2**64. For digit position I (0 is the lowest digit of N, weight 1/Base), D the digit (0 above the last digit), H = Mix64 (Seed xor Mix64 (I)), A = 1 + H mod (Base - 1), C = (H >> 32) mod Base: the permuted digit is (A * D + C) mod Base. The result is the truncation of Num / Base**J. Unit: none, in [0, 1). Error: "base" unless Base is one of the first 1000 primes.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Permuted (Long_Float);
R : constant := P.Scrambled_Radical_Inverse (N => 5, Base => 3, Seed => 7);
```

### radical_inverse

**In plain words:** Gives the mirrored-digit number of an index in any base that you pick. Use it when you need one number of a quasi-random sequence in one base.

**Call:** in package `Ricemath_Qmc.Generic_Radical` (a generic with one float type `Real`):

```ada
(N : U64; Base : U32) return Scalar;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Radical_Inverse_Exact truncated to Real. Unit: none, in [0, 1). Error: "base" when Base < 2.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Radical (Long_Float);
R : constant := P.Radical_Inverse (N => 5, Base => 3);
```

### radical_inverse_exact

**In plain words:** Gives the same mirrored-digit number as `radical_inverse`, but as an exact fraction. Use it when a rounding error is not allowed.

**Call:** in package `Ricemath_Qmc.Generic_Radical` (a generic with one float type `Real`):

```ada
(N : U64; Base : U32) return Fraction;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. With the base-b digits N = d_0 + d_1 b + ..., the fraction is d_0/b + d_1/b**2 + ... = Num / Den, Den = b**k, Num < Den; (0, 1) for N = 0. Unit: none, in [0, 1). Error: "base" when Base < 2.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Radical (Long_Float);
R : constant := P.Radical_Inverse_Exact (N => 5, Base => 3);
```

### unit_from_u64

**In plain words:** Turns a fixed-point whole number into a float below 1. Use it when you have the whole-number form of a point and need a float.

**Call:** in package `Ricemath_Qmc.Generic_Radical` (a generic with one float type `Real`):

```ada
(X : U64) return Real;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. X / 2**64 truncated to Real. Unit: 2**-64, result in [0, 1). Errors: none.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Radical (Long_Float);
R : constant := P.Unit_From_U64 (X => 5);
```

### van_der_corput

**In plain words:** Gives the point of index `n` of the simplest quasi-random sequence, in one dimension. Use it to place sample points on a line from 0 to 1.

**Call:** in package `Ricemath_Qmc.Generic_Radical` (a generic with one float type `Real`):

```ada
(N : U64) return Real;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Reverse_Bits (N) / 2**64, truncated to Real. Unit: none, in [0, 1). Errors: none.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Radical (Long_Float);
R : constant := P.Van_Der_Corput (N => 5);
```

### sobol_point

**In plain words:** Fills one Sobol point as floats. Use it when you need quasi-random points in a space with up to 1000 settings.

**Call:** in package `Ricemath_Qmc.Generic_Sobol` (a generic with one float type `Real`):

```ada
(N : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Sobol_Point_U64 cut down to Real. Unit: none, in [0, 1). Error: "out" as above.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Sobol (Long_Float);
R : constant := P.Sobol_Point (N => 5, Dim => 2);
```

### sobol_point_u64

**In plain words:** Fills one Sobol point as fixed-point whole numbers. Use it when you want bits and no rounding.

**Call:** in package `Ricemath_Qmc.Generic_Sobol` (a generic with one float type `Real`):

```ada
(N : U64; Dim : Natural) return Fixed_Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Coordinate j is the xor of the direction numbers of the set bits of N. Unit: 2**-64 (fixed point), in [0, 1). Error: "out" when Dim is 0 or above Max_Dimension.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Sobol (Long_Float);
R : constant := P.Sobol_Point_U64 (N => 5, Dim => 2);
```

### sobol_point_u64_with

**In plain words:** Fills one Sobol point as fixed-point whole numbers, with a table that you made before. Use it when you want bits and speed.

**Call:** in package `Ricemath_Qmc.Generic_Sobol` (a generic with one float type `Real`):

```ada
(Table : Sobol_Table; N : U64; Dim : Natural) return Fixed_Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. The same point as Sobol_Point_U64 for the first Dim coordinates, from the table. Unit: 2**-64. Error: "out" when Dim is 0 or above Table.Dim.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Sobol (Long_Float);
R : constant := P.Sobol_Point_U64_With (Table => Table, N => 5, Dim => 2);
```

### sobol_point_with

**In plain words:** Fills one Sobol point as floats, with a table that you made before. Use it when you make many points and want to save time.

**Call:** in package `Ricemath_Qmc.Generic_Sobol` (a generic with one float type `Real`):

```ada
(Table : Sobol_Table; N : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. The same point as Sobol_Point, from the table. Unit: none. Error: "out" as above.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Sobol (Long_Float);
R : constant := P.Sobol_Point_With (Table => Table, N => 5, Dim => 2);
```

### sobol_points_with

**In plain words:** Fills a block of Sobol points in a row, with a table that you made before. Use it when you need many points at one time.

**Call:** in package `Ricemath_Qmc.Generic_Sobol` (a generic with one float type `Real`):

```ada
(Table : Sobol_Table; Start : U64; Count : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. The points Start .. Start + Count - 1 in rows of Table.Dim values, one flat array. Unit: none. Errors, in order: "count" when Count * Table.Dim does not fit in Natural; "start" when the last index does not fit in U64. The Rust LengthMismatch error cannot occur: the result has the right length.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Sobol (Long_Float);
R : constant := P.Sobol_Points_With (Table => Table, Start => Start, Count => Count);
```

### SobolTable::new

**In plain words:** Makes a table of direction numbers that you keep and reuse. Use it when you make many Sobol points and want to save time.

**Call:** in package `Ricemath_Qmc.Generic_Sobol` (a generic with one float type `Real`):

```ada
(Capacity, Dim : Natural) return Table_Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. The Gray-code basis of the first Dim coordinates. Error: "dim" when Dim is 0, above Max_Dimension or above Capacity.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Sobol (Long_Float);
R : constant := P.New_Table (Capacity => 8, Dim => 2);
```

### weighted_l2_star_discrepancy_squared

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Discrepancy` (a generic with one float type `Real`):

```ada
(Points : Real_Array; Dim : Natural; Weights : Real_Array) return Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Product weights g_k. t1 = prod (1 + g/3). Errors: the points checks, then Length_Mismatch "weights" (length Dim), then Invalid_Input "weights" (finite and nonnegative).

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Discrepancy (Long_Float);
R : constant := P.Weighted_L2_Star_Squared (Points => Points, Dim => 2, Weights => Weights);
```

### weighted_centered_discrepancy_squared

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Discrepancy` (a generic with one float type `Real`):

```ada
(Points : Real_Array; Dim : Natural; Weights : Real_Array) return Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. As Weighted_L2_Star_Squared with t1 = prod (1 + g/12).

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Discrepancy (Long_Float);
R : constant := P.Weighted_Centered_Squared (Points => Points, Dim => 2, Weights => Weights);
```

### symmetric_discrepancy_squared

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Discrepancy` (a generic with one float type `Real`):

```ada
(Points : Real_Array; Dim : Natural) return Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. ((4/3)**Dim - (2/n)*s1) + (2**Dim/(n*n))*s2, f(x) = 1 + 2x - 2x*x, g(a, b) = 1 - |a-b|. Errors: as in the package comment.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Discrepancy (Long_Float);
R : constant := P.Symmetric_Squared (Points => Points, Dim => 2);
```

### unanchored_discrepancy_squared

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Discrepancy` (a generic with one float type `Real`):

```ada
(Points : Real_Array; Dim : Natural) return Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. ((1/12)**Dim - (2/n)*s1) + s2/(n*n), f(x) = x(1-x)/2, g(a, b) = min (a, b) - a*b. Errors: as in the package comment.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Discrepancy (Long_Float);
R : constant := P.Unanchored_Squared (Points => Points, Dim => 2);
```

### star_discrepancy_1d

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Discrepancy` (a generic with one float type `Real`):

```ada
(Points : Real_Array; Work : in out Real_Array) return Result;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. 1/(2n) + max |x_i - (2i-1)/(2n)| over the sorted points. Errors: the points checks with Dim = 1, then Length_Mismatch "work" when Work'Length < Points'Length. Work is unchanged on error. Star_Discrepancy_2d is left to a continuation row.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Discrepancy (Long_Float);
R : constant := P.Star_1D (Points => Points, Work => Work);
```

### digital_shift_sobol_point

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Owen_Sobol` (a generic with one float type `Real`):

```ada
(N, Seed : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Coordinate j is x_j xor Mix64 (Dimension_Seed (Seed, j)), cut to Real. Unit: none, in [0, 1). Error: "out" as above.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Owen_Sobol (Long_Float);
R : constant := P.Digital_Shift_Sobol_Point (N => 5, Seed => 7, Dim => 2);
```

### lms_sobol_point

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Owen_Sobol` (a generic with one float type `Real`):

```ada
(N, Seed : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Lms_Sobol_Point_U64 cut to Real. Unit: none, in [0, 1). Error: "out" as above.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Owen_Sobol (Long_Float);
R : constant := P.Lms_Sobol_Point (N => 5, Seed => 7, Dim => 2);
```

### lms_sobol_point_u64

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Owen_Sobol` (a generic with one float type `Real`):

```ada
(N, Seed : U64; Dim : Natural) return Fixed_Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Coordinate j is the linear matrix scramble of x_j with the seed s = Dimension_Seed (Seed, j), xor Mix64 (s). Unit: 2**-64 (fixed point). Error: "out" as above.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Owen_Sobol (Long_Float);
R : constant := P.Lms_Sobol_Point_U64 (N => 5, Seed => 7, Dim => 2);
```

### interlaced_sobol_point

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Sobol` (a generic with one float type `Real`):

```ada
(N : U64; Alpha : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Interlaced_Sobol_Point_U64 cut down to Real. Unit: none, in [0, 1). Errors: as above.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Sobol (Long_Float);
R : constant := P.Interlaced_Sobol_Point (N => 5, Alpha => Alpha, Dim => 2);
```

### interlaced_sobol_point_u64

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Sobol` (a generic with one float type `Real`):

```ada
(N : U64; Alpha : U64; Dim : Natural) return Fixed_Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Output coordinate j interlaces the bits of the Sobol coordinates j * Alpha .. j * Alpha + Alpha - 1 from the top and keeps 64 bits. Unit: 2**-64. Errors, in order: "alpha" when Alpha is not 1 to 4; "out" when Dim is 0 or Dim * Alpha is above Max_Dimension.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Sobol (Long_Float);
R : constant := P.Interlaced_Sobol_Point_U64 (N => 5, Alpha => Alpha, Dim => 2);
```

### permuted_halton_point

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Permuted` (a generic with one float type `Real`):

```ada
(N : U64; Seed : U64; Dim : Natural) return Point;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. Coordinate j is Permuted_Radical_Inverse (N, prime j, Dimension_Seed (Seed, j)). Unit: none, in [0, 1). Error: "out" when Dim is 0 or above 54.

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Permuted (Long_Float);
R : constant := P.Permuted_Halton_Point (N => 5, Seed => 7, Dim => 2);
```

### permuted_radical_inverse

**In plain words:** See the call and the notes below.

**Call:** in package `Ricemath_Qmc.Generic_Permuted` (a generic with one float type `Real`):

```ada
(N : U64; Base : U32; Seed : U64) return Scalar;
```

**Inputs:** the parameter types are in the call above. All quantities are dimensionless. Points are `Real_Array` values with coordinates in [0, 1); `U64` is `Interfaces.Unsigned_64`.

**Result:** a record with the discriminant `OK`. When `OK` is true, read the value field. For each position I < J (J as above) start with the identity permutation, S = Mix64 (Seed xor Mix64 (I)); for T = Base - 1 down to 1 swap entries T and floor (Mix64 (S xor T) * (T + 1) / 2**64). The result is the truncation of the permuted digits as a fraction. Unit: none, in [0, 1). Error: "base" unless Base is one of the first 54 primes (2 to 251).

**Errors:** when `OK` is false, the field `Err` holds an `Error` value, and `Message (Err)` gives the text. The error names and limits are in the note above.

**Example:**

```ada
package P is new Ricemath_Qmc.Generic_Permuted (Long_Float);
R : constant := P.Permuted_Radical_Inverse (N => 5, Base => 3, Seed => 7);
```

### Helpers

Helper functions that the library also exports:

- `Reverse_Bits` in `Ricemath_Qmc.Generic_Radical` reverses the 64 bits of a number.
- `Digits_Reversed` and `Truncate_Ratio` in the same package build the exact fraction of a radical inverse.
- `Epsilon`, `From_F64`, `From_U64`, `To_F64`, `Absolute`, `Is_NaN`, `Is_Finite` and `Times_Pow2_Neg` in `Ricemath_Qmc.Generic_Float_Helpers` do float work for the other packages.

## Release notes

Version 0.1.1: the first Ada release. It has every public function of the Rust library, except the batch functions.

## Licence

MIT or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qmc/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
