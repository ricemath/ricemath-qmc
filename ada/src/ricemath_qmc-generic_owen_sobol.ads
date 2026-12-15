with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Owen_Sobol with
    SPARK_Mode => Off  --  float result on a generic float type
is
   --  Port of src/owen_sobol.rs: Sobol points of base 2 with scrambling.
   --  The direction numbers are those of this crate, not those of Joe and
   --  Kuo. The table is made when the package is elaborated.

   subtype U64 is Interfaces.Unsigned_64;
   type Real_Array is array (Positive range <>) of Real;
   type U64_Array is array (Positive range <>) of U64;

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

   type Fixed_Point
     (OK                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural;
      Dim                        : Natural)
   is record
      case OK is
         when True =>
            Values : U64_Array (1 .. Dim);

         when False =>
            Err : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   function Owen_Sobol_Point (N, Seed : U64; Dim : Natural) return Point;
   --  Coordinate j of the Sobol point N, scrambled with Owen_Scramble_U64
   --  and the seed Dimension_Seed (Seed, j), cut to Real. Unit: none, in
   --  [0, 1). Error: "out" when Dim is 0 or above Max_Dimension.

   function Digital_Shift_Sobol_Point
     (N, Seed : U64; Dim : Natural) return Point;
   --  Coordinate j is x_j xor Mix64 (Dimension_Seed (Seed, j)), cut to
   --  Real. Unit: none, in [0, 1). Error: "out" as above.

   function Lms_Sobol_Point_U64
     (N, Seed : U64; Dim : Natural) return Fixed_Point;
   --  Coordinate j is the linear matrix scramble of x_j with the seed
   --  s = Dimension_Seed (Seed, j), xor Mix64 (s). Unit: 2**-64 (fixed
   --  point). Error: "out" as above.

   function Lms_Sobol_Point (N, Seed : U64; Dim : Natural) return Point;
   --  Lms_Sobol_Point_U64 cut to Real. Unit: none, in [0, 1). Error: "out"
   --  as above.

end Ricemath_Qmc.Generic_Owen_Sobol;
