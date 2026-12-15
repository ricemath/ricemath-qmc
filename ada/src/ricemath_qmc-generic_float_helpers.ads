with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Float_Helpers with
    SPARK_Mode => Off  --  float arithmetic on a generic float type
is
   --  The helpers of the Rust Float trait. The crate uses no math function,
   --  so none of them needs Generic_Elementary_Functions.

   function Epsilon return Real;
   --  Distance from 1 to the next larger value.

   function From_F64 (Value : Long_Float) return Real
   is (Real (Value));

   function From_U64 (Value : Interfaces.Unsigned_64) return Real
   is (Real (Value));

   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));

   function Absolute (Value : Real) return Real
   is (abs Value);

   function Is_NaN (Value : Real) return Boolean
   is (Value /= Value);

   function Is_Finite (Value : Real) return Boolean
   is (Value = Value and then abs Value <= Real'Last);

   function Times_Pow2_Neg (Value : Real; K : Natural) return Real;
   --  Value * 2**(-K) by multiplications with exact powers of two.

end Ricemath_Qmc.Generic_Float_Helpers;
