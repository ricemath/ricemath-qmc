with Interfaces;

package Ricemath_Qmc.Hash
  with SPARK_Mode => On
is
   --  The 64-bit hash of scrambled point sets (port of src/hash.rs).
   --  Not a cryptographic hash. Integers only: no unit, no errors.

   subtype U64 is Interfaces.Unsigned_64;

   function Mix64 (X : U64) return U64;
   --  The output step of SplitMix64, all sums and products modulo 2**64:
   --  z = X + 16#9E3779B97F4A7C15#;
   --  z = (z xor z >> 30) * 16#BF58476D1CE4E5B9#;
   --  z = (z xor z >> 27) * 16#94D049BB133111EB#; result z xor z >> 31.
   --  A bijection of U64. Errors: none.

   function Dimension_Seed (Seed : U64; J : U64) return U64;
   --  Mix64 (Seed xor Mix64 (J + 1)), the sum modulo 2**64. J is the
   --  zero-based coordinate index. Errors: none.

end Ricemath_Qmc.Hash;
