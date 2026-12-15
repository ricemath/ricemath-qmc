with Ricemath_Qmc.Generic_Radical;
with Ricemath_Qmc.Hash;

package body Ricemath_Qmc.Generic_Owen
  with SPARK_Mode => Off  --  float result on a generic float type
is
   package R is new Ricemath_Qmc.Generic_Radical (Real);
   use type Interfaces.Unsigned_64;

   function Owen_Scramble_U64 (X, Seed : U64) return U64 is
      Y      : U64 := X;
      Prefix : U64;
      Flip   : U64;
   begin
      for J in 0 .. 63 loop
         Prefix := (if J = 0 then 0 else Interfaces.Shift_Right (X, 64 - J));
         Flip :=
           Interfaces.Shift_Right
             (Hash.Mix64
                (Seed xor Hash.Mix64 (Prefix or Interfaces.Shift_Left (1, J))),
              63);
         Y := Y xor Interfaces.Shift_Left (Flip, 63 - J);
      end loop;
      return Y;
   end Owen_Scramble_U64;

   function Owen_Van_Der_Corput (N, Seed : U64) return Real
   is (R.Unit_From_U64 (Owen_Scramble_U64 (R.Reverse_Bits (N), Seed)));

end Ricemath_Qmc.Generic_Owen;
