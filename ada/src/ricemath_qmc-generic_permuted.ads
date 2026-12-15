with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Permuted with
    SPARK_Mode => Off  --  float result on a generic float type
is
   --  Port of src/permuted.rs: Halton points with affine or Fisher-Yates
   --  digit permutations, and leaped points. A scrambled coordinate permutes
   --  every digit of the index, including the zero digits above its last
   --  digit. A leaped point is the Halton point of index N * Leap.

   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;
   type Real_Array is array (Positive range <>) of Real;

   type Scalar
     (OK                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case OK is
         when True =>
            Value : Real;

         when False =>
            Err : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   type Point
     (OK                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural;
      Dim                        : Natural)
   is record
      case OK is
         when True =>
            Values : Real_Array (1 .. Dim);

         when False =>
            Err : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   function Scrambled_Radical_Inverse
     (N : U64; Base : U32; Seed : U64) return Scalar;
   --  J is the least integer with Base**J >= 2**64. For digit position I
   --  (0 is the lowest digit of N, weight 1/Base), D the digit (0 above the
   --  last digit), H = Mix64 (Seed xor Mix64 (I)), A = 1 + H mod (Base - 1),
   --  C = (H >> 32) mod Base: the permuted digit is (A * D + C) mod Base.
   --  The result is the truncation of Num / Base**J. Unit: none, in [0, 1).
   --  Error: "base" unless Base is one of the first 1000 primes.

   function Scrambled_Halton_Point
     (N : U64; Seed : U64; Dim : Natural) return Point;
   --  Coordinate j is Scrambled_Radical_Inverse (N, prime j, Dimension_Seed
   --  (Seed, j)). Unit: none, in [0, 1). Error: "out" when Dim is 0 or
   --  above Max_Dimension.

   function Leaped_Halton_Point
     (N : U64; Leap : U64; Dim : Natural) return Point;
   --  The Halton point of index N * Leap, formed in 128 bits. Unit: none, in
   --  [0, 1). Errors, in this order: "out" when Dim is 0 or above
   --  Max_Dimension; "leap" when Leap is 0; "n" when a coordinate
   --  denominator would exceed Base * 2**64.

   function Permuted_Radical_Inverse
     (N : U64; Base : U32; Seed : U64) return Scalar;
   --  For each position I < J (J as above) start with the identity
   --  permutation, S = Mix64 (Seed xor Mix64 (I)); for T = Base - 1 down to
   --  1 swap entries T and floor (Mix64 (S xor T) * (T + 1) / 2**64). The
   --  result is the truncation of the permuted digits as a fraction. Unit:
   --  none, in [0, 1). Error: "base" unless Base is one of the first 54
   --  primes (2 to 251).

   function Permuted_Halton_Point
     (N : U64; Seed : U64; Dim : Natural) return Point;
   --  Coordinate j is Permuted_Radical_Inverse (N, prime j, Dimension_Seed
   --  (Seed, j)). Unit: none, in [0, 1). Error: "out" when Dim is 0 or
   --  above 54.

end Ricemath_Qmc.Generic_Permuted;
