with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Owen with
    SPARK_Mode => Off  --  float result on a generic float type
is
   --  Port of src/owen.rs: nested uniform scrambling in base 2.

   subtype U64 is Interfaces.Unsigned_64;

   function Owen_Scramble_U64 (X, Seed : U64) return U64;
   --  Y = X; for each bit J from the top (J = 0 .. 63): the prefix is the J
   --  leading bits of X, key = prefix or 2**J, flip = Mix64 (Seed xor
   --  Mix64 (key)) >> 63, Y = Y xor flip << (63 - J). Unit: 2**-64 (fixed
   --  point). A bijection of U64. Errors: none.

   function Owen_Van_Der_Corput (N, Seed : U64) return Real;
   --  Unit_From_U64 (Owen_Scramble_U64 (Reverse_Bits (N), Seed)). Unit:
   --  none, in [0, 1). Errors: none.

end Ricemath_Qmc.Generic_Owen;
