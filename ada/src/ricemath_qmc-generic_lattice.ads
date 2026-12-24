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
   subtype U32 is Interfaces.Unsigned_32;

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

   function Embedded_Lattice_Point
     (I : U64; M_Max : U32; Generator : U64_Array; Dim : Natural)
      return Point;
   --  Port of embedded_lattice_point. k is the reversal of the lowest M_Max
   --  bits of I; coordinate j is ((k * (g_j mod 2**M_Max)) mod 2**M_Max) /
   --  2**M_Max, truncated to Real. Unit: none, in [0, 1). Any I and any
   --  generator entry is allowed; the period in I is 2**M_Max. Errors, in
   --  order: "m_max" outside 1 .. 63; "out" when Dim is 0; "generator"
   --  (length mismatch) when Generator'Length /= Dim.

   function Embedded_Lattice_Point_U64
     (I : U64; M_Max : U32; Generator : U64_Array; Dim : Natural)
      return Integers;
   --  Port of embedded_lattice_point_u64: the exact numerators of the point
   --  above, in 0 .. 2**M_Max - 1 (denominator 2**M_Max). Same errors.

   function Lattice_Criterion
     (N_Points : U64; Generator : U64_Array; Weights : Real_Array)
      return Scalar;
   --  Port of lattice_criterion: e2 = -1 + sum over k of the product over j
   --  of (1 + w_j * q (k * (g_j mod n) mod n, n)), divided by n, with
   --  q (r, n) = (n**2 - 6 r (n - r)) / n**2. Products run in ascending
   --  dimension order and the sum in ascending point order. Unit: none (a
   --  squared L2 discrepancy, weights are dimensionless). Errors, in order:
   --  "n_points" outside 2 .. 2**20; "generator" when its length is 0 or
   --  above Max_Dimension; "weights" (length mismatch); "weights" when a
   --  weight is negative or not finite.

end Ricemath_Qmc.Generic_Lattice;
