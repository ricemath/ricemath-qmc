with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Lattice with
    SPARK_Mode => Off  --  float arithmetic on a generic float type
is
   --  Rank-1 lattice rules (port of src/lattice.rs, without cbc_generator
   --  and the criterion, which a continuation row ports). Every product is
   --  formed in 128 bits. A function returns the whole point (Dim values) or
   --  an error value. Errors, in the order of Rust: n_points >= 1
   --  ("n_points"), Dim >= 1 ("out"), generator length = Dim ("generator"),
   --  then for the shifted rule shift length = Dim ("shift") and each shift
   --  finite and in [0, 1) ("shift").

   subtype U64 is Interfaces.Unsigned_64;

   type U64_Array is array (Positive range <>) of U64;
   type Real_Array is array (Positive range <>) of Real;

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

   type Integers
     (OK                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural;
      Len                        : Natural)
   is record
      case OK is
         when True =>
            Values : U64_Array (1 .. Len);

         when False =>
            Err : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   function Lattice_Point
     (N, N_Points : U64; Generator : U64_Array; Dim : Natural) return Point;
   --  Coordinate j is ((N mod P) * (g_j mod P) mod P) / P, P = N_Points,
   --  truncated to Real (never rounded up). Unit: none, in [0, 1). Any N is
   --  allowed: the period is P. Errors: as in the package comment.

   function Korobov_Generator
     (A, N_Points : U64; Length : Natural) return Integers;
   --  Entry j is A**j mod N_Points, entry 1 is 1 mod N_Points. Unit: none
   --  (integer residues). Length 0 is allowed. Error: "n_points" when 0.

   function Shifted_Lattice_Point
     (N, N_Points : U64;
      Generator   : U64_Array;
      Shift       : Real_Array;
      Dim         : Natural) return Point;
   --  With r_j as above, D_j = floor (shift_j * 2**64) and M = P * 2**64,
   --  coordinate j is ((r_j * 2**64 + D_j * P) mod M) / M, truncated to
   --  Real. Unit: none, in [0, 1). Errors: as in the package comment.

end Ricemath_Qmc.Generic_Lattice;
