with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Radical with
    SPARK_Mode => Off  --  float arithmetic on a generic float type
is
   --  Port of src/radical.rs: the radical inverse, the van der Corput
   --  sequence and the fixed-point conversion. Each result is an exact
   --  fraction of integers, truncated to Real (never rounded up).

   subtype U64 is Interfaces.Unsigned_64;
   subtype U32 is Interfaces.Unsigned_32;
   type U128 is mod 2**128;

   type Fraction
     (OK                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case OK is
         when True =>
            Num, Den : U128;

         when False =>
            Err : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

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

   function Truncate_Ratio (Num, Den : U128) return Real;
   --  The largest Real not above Num / Den (Num < Den), by long division.
   --  Unit: none, in [0, 1). Errors: none.

   function Reverse_Bits (X : U64) return U64;
   --  The 64 bits of X in reverse order. Errors: none.

   function Digits_Reversed (N : U64; Base : U32) return Fraction;
   --  Internal part of the Rust code: the exact fraction. Base >= 2 is
   --  checked by the caller.

   function Radical_Inverse_Exact (N : U64; Base : U32) return Fraction;
   --  With the base-b digits N = d_0 + d_1 b + ..., the fraction is
   --  d_0/b + d_1/b**2 + ... = Num / Den, Den = b**k, Num < Den; (0, 1)
   --  for N = 0. Unit: none, in [0, 1). Error: "base" when Base < 2.

   function Radical_Inverse (N : U64; Base : U32) return Scalar;
   --  Radical_Inverse_Exact truncated to Real. Unit: none, in [0, 1).
   --  Error: "base" when Base < 2.

   function Van_Der_Corput (N : U64) return Real;
   --  Reverse_Bits (N) / 2**64, truncated to Real. Unit: none, in [0, 1).
   --  Errors: none.

   function Unit_From_U64 (X : U64) return Real;
   --  X / 2**64 truncated to Real. Unit: 2**-64, result in [0, 1).
   --  Errors: none.

end Ricemath_Qmc.Generic_Radical;
