package body Ricemath_Qmc.Hash
  with SPARK_Mode => On
is
   use type U64;

   function Mix64 (X : U64) return U64 is
      Z : U64 := X + 16#9E37_79B9_7F4A_7C15#;
   begin
      Z := (Z xor Interfaces.Shift_Right (Z, 30)) * 16#BF58_476D_1CE4_E5B9#;
      Z := (Z xor Interfaces.Shift_Right (Z, 27)) * 16#94D0_49BB_1331_11EB#;
      return Z xor Interfaces.Shift_Right (Z, 31);
   end Mix64;

   function Dimension_Seed (Seed : U64; J : U64) return U64
   is (Mix64 (Seed xor Mix64 (J + 1)));

end Ricemath_Qmc.Hash;
