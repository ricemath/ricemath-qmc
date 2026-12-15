with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Halton with
    SPARK_Mode => Off  --  float result on a generic float type
is
   --  Port of src/halton.rs: Halton points. The bases are the first
   --  Max_Dimension primes (2 to 7919), made by a sieve when the package
   --  is elaborated.

   subtype U64 is Interfaces.Unsigned_64;
   type Real_Array is array (Positive range <>) of Real;

   type Prime
     (OK                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case OK is
         when True =>
            Value : Positive;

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

   function Nth_Prime (J : Natural) return Prime;
   --  The prime of zero-based index J (0 gives 2, 999 gives 7919): the base
   --  of Halton coordinate J. Unit: none (integer). Error: "j" when
   --  J >= Max_Dimension.

   function Halton_Point (N : U64; Dim : Natural) return Point;
   --  Coordinate j is the radical inverse of N in base Nth_Prime (j),
   --  truncated to Real. Unit: none, in [0, 1). Error: "out" when Dim is 0
   --  or above Max_Dimension. Index 0 is the origin.

end Ricemath_Qmc.Generic_Halton;
