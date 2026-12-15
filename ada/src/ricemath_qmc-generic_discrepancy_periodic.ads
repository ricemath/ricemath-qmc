generic
   type Real is digits <>;
package Ricemath_Qmc.Generic_Discrepancy_Periodic with
    SPARK_Mode => Off  --  float arithmetic on a generic float type
is
   --  Squares of the wrap-around and mixture discrepancies (port of
   --  src/discrepancy_periodic.rs). Point i has Dim coordinates, from
   --  Points'First + i * Dim. Errors, in the order of Rust: Dim >= 1
   --  ("dim"), then a length that is at least Dim and a multiple of it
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

   function Wrap_Around_Squared
     (Points : Real_Array; Dim : Natural) return Result;
   --  (t1 - 0) + s2/(n*n), t1 = -(4/3)**Dim by repeated products,
   --  s2 = sum over ordered pairs (i, j) of prod_k (3/2 - d*(1 - d)),
   --  d = |x_ik - x_jk|. Unit: none (a square, not a root). Errors: as in
   --  the package comment.

   function Mixture_Squared
     (Points : Real_Array; Dim : Natural) return Result;
   --  (t1 - 2*s1/n) + s2/(n*n), t1 = (19/12)**Dim by repeated products,
   --  s1 = sum_i prod_k (5/3 - u/4 - u*u/4), u = |x - 1/2|,
   --  s2 = sum over ordered pairs prod_k (15/8 - |a-1/2|/4 - |b-1/2|/4
   --  - d*3/4 + d*d/2). Unit: none. Errors: as in the package comment.

end Ricemath_Qmc.Generic_Discrepancy_Periodic;
