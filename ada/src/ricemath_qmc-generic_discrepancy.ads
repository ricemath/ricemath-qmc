generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Discrepancy with
    SPARK_Mode => Off  --  float arithmetic on a generic float type
is
   --  Discrepancies of row-major point sets (port of src/discrepancy.rs).
   --  Point i has Dim coordinates, from Points'First + i * Dim. Each
   --  coordinate must lie in [0, 1]. Errors are values, in the order of Rust:
   --  Dim >= 1 ("dim"), then a length that is a non-zero multiple of Dim
   --  ("points"), then NaN or a coordinate outside [0, 1] ("points").

   type Real_Array is array (Positive range <>) of Real;

   type Result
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

   function L2_Star_Squared (Points : Real_Array; Dim : Natural) return Result;
   --  (t1 - c1*s1/n) + s2/(n*n), t1 = (1/3)**Dim, c1 = 2**(1-Dim),
   --  f(x) = 1 - x*x, g(a, b) = 1 - max (a, b). Unit: none (square of a
   --  dimensionless discrepancy). Errors: as in the package comment.

   function Centered_Squared
     (Points : Real_Array; Dim : Natural) return Result;
   --  Same shape with t1 = (13/12)**Dim, c1 = 2, u = |x - 1/2|,
   --  f(x) = 1 + u/2 - u*u/2, g(a, b) = 1 + |a-1/2|/2 + |b-1/2|/2 - |a-b|/2.

   function Weighted_L2_Star_Squared
     (Points : Real_Array; Dim : Natural; Weights : Real_Array) return Result;
   --  Product weights g_k. t1 = prod (1 + g/3). Errors: the points checks,
   --  then Length_Mismatch "weights" (length Dim), then Invalid_Input
   --  "weights" (finite and nonnegative).

   function Weighted_Centered_Squared
     (Points : Real_Array; Dim : Natural; Weights : Real_Array) return Result;
   --  As Weighted_L2_Star_Squared with t1 = prod (1 + g/12).

   function Symmetric_Squared
     (Points : Real_Array; Dim : Natural) return Result;
   --  ((4/3)**Dim - (2/n)*s1) + (2**Dim/(n*n))*s2, f(x) = 1 + 2x - 2x*x,
   --  g(a, b) = 1 - |a-b|. Errors: as in the package comment.

   function Unanchored_Squared
     (Points : Real_Array; Dim : Natural) return Result;
   --  ((1/12)**Dim - (2/n)*s1) + s2/(n*n), f(x) = x(1-x)/2,
   --  g(a, b) = min (a, b) - a*b. Errors: as in the package comment.

   function Star_1D
     (Points : Real_Array; Work : in out Real_Array) return Result;
   --  1/(2n) + max |x_i - (2i-1)/(2n)| over the sorted points. Errors: the
   --  points checks with Dim = 1, then Length_Mismatch "work" when
   --  Work'Length < Points'Length. Work is unchanged on error.
   --  Star_Discrepancy_2d is left to a continuation row.

end Ricemath_Qmc.Generic_Discrepancy;
